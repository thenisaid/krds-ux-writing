//! Native HTTP/API behavior, shared by the front door and platform adapters.
#![forbid(unsafe_code)]
use crate::js;
use domain_core::port::values::{JsonNode, parse_json};
use serde_json::{Value, json};
use std::path::{Component, Path, PathBuf};
use url::Url;

/// Real runtime output preserves chunked SSE while static assets remain arbitrary bytes.
#[cfg(not(target_arch = "wasm32"))]
pub enum HttpOutput {
    Answer(Answer),
    Static {
        status: u16,
        headers: Value,
        bytes: Vec<u8>,
    },
    Stream {
        answer: Answer,
        receiver: tokio::sync::mpsc::UnboundedReceiver<Result<Vec<u8>, std::convert::Infallible>>,
    },
}
/// Capability obtained only after route, Origin and rate-limit checks. It is
/// consumed when a transport finishes reading the accepted request body.
#[cfg(not(target_arch = "wasm32"))]
pub struct AuthorizedRequest {
    origin: String,
}
/// Optional observations of the real transport. Ordinary product execution
/// has no observer; qualification receives events from the same consumed path.
#[cfg(not(target_arch = "wasm32"))]
pub type RuntimeObserver = std::sync::Arc<dyn Fn(Value) + Send + Sync>;

#[cfg(not(target_arch = "wasm32"))]
fn observe_runtime(observer: &Option<RuntimeObserver>, event: Value) {
    if let Some(observer) = observer {
        observer(event);
    }
}

/// One real Tokio deadline per upstream request. Edge handlers retain one
/// absolute deadline across headers and body reads; native HTTP retains its
/// original inactivity deadline, renewed for each operation.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug)]
pub struct ApiDeadlineExpired;

#[cfg(not(target_arch = "wasm32"))]
pub struct ApiDeadline {
    timer: std::pin::Pin<Box<tokio::time::Sleep>>,
    budget: std::time::Duration,
    platform: Platform,
    observer: Option<RuntimeObserver>,
    waits: usize,
    timer_polls: usize,
    expired: bool,
    aborted_at_creation: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl ApiDeadline {
    pub fn new(platform: Platform, ollama: bool, observer: Option<RuntimeObserver>) -> Self {
        let budget = std::time::Duration::from_secs(if ollama { 120 } else { 30 });
        let timer = Box::pin(tokio::time::sleep(budget));
        let aborted_at_creation = timer.is_elapsed();
        observe_runtime(
            &observer,
            json!({"kind":"api-deadline-created","milliseconds":budget.as_millis(),
                "actual_tokio_sleep":true,"aborted_at_creation":aborted_at_creation}),
        );
        Self {
            timer,
            budget,
            platform,
            observer,
            waits: 0,
            timer_polls: 0,
            expired: false,
            aborted_at_creation,
        }
    }

    pub async fn wait<T>(
        &mut self,
        phase: &str,
        operation: impl std::future::Future<Output = T>,
    ) -> Result<T, ApiDeadlineExpired> {
        if self.platform == Platform::Native {
            self.timer
                .as_mut()
                .reset(tokio::time::Instant::now() + self.budget);
        }
        self.waits += 1;
        observe_runtime(
            &self.observer,
            json!({"kind":"api-deadline-wait","phase":phase,"wait":self.waits,
                "native_inactivity_reset":self.platform==Platform::Native}),
        );
        let mut operation = std::pin::pin!(operation);
        std::future::poll_fn(|context| {
            use std::{future::Future, task::Poll};
            // Retain Tokio timeout's ready-operation precedence, while also
            // registering the real deadline for an immediately ready mock.
            let result = operation.as_mut().poll(context);
            let elapsed = self.timer.as_mut().poll(context).is_ready();
            self.timer_polls += 1;
            observe_runtime(&self.observer,
                json!({"kind":"api-deadline-polled","phase":phase,"timer_poll":self.timer_polls,
                    "elapsed":elapsed,"operation_ready":result.is_ready()}));
            match result {
                Poll::Ready(value) => Poll::Ready(Ok(value)),
                Poll::Pending if elapsed => {
                    self.expired = true;
                    observe_runtime(&self.observer,
                        json!({"kind":"api-deadline-expired","phase":phase,"milliseconds":self.budget.as_millis()}));
                    Poll::Ready(Err(ApiDeadlineExpired))
                }
                Poll::Pending => Poll::Pending,
            }
        }).await
    }

    pub fn observation(&self) -> Value {
        json!({"source":"production ApiDeadline","actual_tokio_sleep":true,
            "milliseconds":self.budget.as_millis(),"aborted_at_creation":self.aborted_at_creation,
            "actual_waits":self.waits,"expired":self.expired,
            "actual_timer_polls":self.timer_polls,
            "absolute_edge_budget":self.platform!=Platform::Native})
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for ApiDeadline {
    fn drop(&mut self) {
        observe_runtime(
            &self.observer,
            json!({"kind":"api-deadline-released","actual_waits":self.waits,"expired":self.expired}),
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub struct Runtime {
    pub config: Config,
    limiter: std::sync::Mutex<RateLimiter>,
    client: reqwest::Client,
    kv_client: Option<reqwest::Client>,
    clock: std::sync::Arc<dyn Fn() -> f64 + Send + Sync>,
    observer: Option<RuntimeObserver>,
    next_transport_id: std::sync::atomic::AtomicU64,
}
#[cfg(not(target_arch = "wasm32"))]
impl Runtime {
    pub fn new(config: Config) -> Result<Self, String> {
        let client_builder = || {
            reqwest::Client::builder()
                .no_proxy()
                .redirect(if config.platform == Platform::Native {
                    reqwest::redirect::Policy::none()
                } else {
                    reqwest::redirect::Policy::limited(20)
                })
                .danger_accept_invalid_certs(
                    config.platform == Platform::Native && config.insecure_tls,
                )
        };
        // The Vercel build enables gzip for KV responses. Generation keeps its
        // existing transport behavior even when both share the same binary.
        let client = client_builder()
            .no_gzip()
            .build()
            .map_err(|e| e.to_string())?;
        let kv_client = (config.platform == Platform::Vercel)
            .then(|| client_builder().build())
            .transpose()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            config,
            limiter: std::sync::Mutex::new(RateLimiter::default()),
            client,
            kv_client,
            clock: std::sync::Arc::new(clock_ms),
            observer: None,
            next_transport_id: std::sync::atomic::AtomicU64::new(1),
        })
    }
    pub fn with_clock(
        config: Config,
        clock: std::sync::Arc<dyn Fn() -> f64 + Send + Sync>,
    ) -> Result<Self, String> {
        let mut runtime = Self::new(config)?;
        runtime.clock = clock;
        Ok(runtime)
    }
    pub fn with_observer(mut self, observer: RuntimeObserver) -> Self {
        self.observer = Some(observer);
        self
    }
    async fn kv_limit(&self, description: &Value) -> Option<bool> {
        let client = self.kv_client.as_ref()?;
        if self.config.platform != Platform::Vercel
            || self.config.kv_url.is_empty()
            || self.config.kv_token.is_empty()
        {
            return None;
        }
        let method = description["method"].as_str().unwrap_or("POST");
        let origin = description["headers"]["origin"].as_str().unwrap_or("");
        if method != "POST" || !self.config.accepts_origin(origin) {
            return None;
        }
        let ip = client_ip(Platform::Vercel, &description["headers"], "unknown");
        let request_id = self
            .next_transport_id
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let target = format!("{}/incr/rl:{ip}", self.config.kv_url);
        observe_runtime(
            &self.observer,
            json!({"kind":"kv-request-declared","route":"kv-incr","request_id":request_id,
                "url":target,"method":"POST","body":null,
                "header_fields":[["Authorization",format!("Bearer {}",self.config.kv_token)]]}),
        );
        let response = client
            .post(target)
            .header(
                "Authorization",
                transport_header(&format!("Bearer {}", self.config.kv_token), true).ok()?,
            )
            .send()
            .await;
        let response = match response {
            Ok(response) => response,
            Err(error) => {
                observe_runtime(
                    &self.observer,
                    json!({"kind":"kv-request-failed","route":"kv-incr","request_id":request_id,
                        "actual_transport_failure":true,"connect_error":error.is_connect(),
                        "timeout_error":error.is_timeout()}),
                );
                return None;
            }
        };
        let status = response.status().as_u16();
        observe_runtime(
            &self.observer,
            json!({"kind":"kv-response-received","route":"kv-incr","status":status,"request_id":request_id,
                "body_used":false,"exclusive_body_reader":false}),
        );
        // Moving the Response into bytes consumes its actual body through one
        // exclusive reader. Keep the event even when decoding subsequently fails.
        observe_runtime(
            &self.observer,
            json!({"kind":"kv-body-reader-acquired","route":"kv-incr","status":status,"request_id":request_id,
                "body_used":true,"exclusive_body_reader":true}),
        );
        let bytes = response.bytes().await;
        observe_runtime(
            &self.observer,
            json!({"kind":"kv-body-read-completed","route":"kv-incr","status":status,"request_id":request_id,
                "body_used":true,"exclusive_body_reader":true,"body_read_succeeded":bytes.is_ok(),
                "actual_response_bytes":bytes.as_ref().ok().map(|bytes|bytes.to_vec())}),
        );
        observe_runtime(
            &self.observer,
            json!({"kind":"kv-response-dropped","route":"kv-incr","status":status,"request_id":request_id,
                "actual_native_response_ownership_released":true,"actual_body_read":true}),
        );
        let bytes = bytes.ok()?;
        // Fetch Response.json decodes UTF-8, consuming one leading BOM.
        let (text, _) = encoding_rs::UTF_8.decode_with_bom_removal(&bytes);
        let result: Value = serde_json::from_str(&text).ok()?;
        let count = result["result"].as_f64()?;
        if count == 1.0 {
            let request_id = self
                .next_transport_id
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let target = format!("{}/expire/rl:{ip}/3600", self.config.kv_url);
            observe_runtime(
                &self.observer,
                json!({"kind":"kv-request-declared","route":"kv-expire","request_id":request_id,
                    "url":target,"method":"POST","body":null,
                    "header_fields":[["Authorization",format!("Bearer {}",self.config.kv_token)]]}),
            );
            let response = client
                .post(target)
                .header(
                    "Authorization",
                    transport_header(&format!("Bearer {}", self.config.kv_token), true).ok()?,
                )
                .send()
                .await;
            let response = match response {
                Ok(response) => response,
                Err(error) => {
                    observe_runtime(
                        &self.observer,
                        json!({"kind":"kv-request-failed","route":"kv-expire","request_id":request_id,
                            "actual_transport_failure":true,"connect_error":error.is_connect(),
                            "timeout_error":error.is_timeout()}),
                    );
                    return None;
                }
            };
            observe_runtime(
                &self.observer,
                json!({"kind":"kv-response-received","route":"kv-expire","status":response.status().as_u16(),"request_id":request_id,
                    "body_used":false,"exclusive_body_reader":false}),
            );
            // The original awaits expiry headers without reading its body.
            // Dropping this actual response retains that distinct lifecycle.
            drop(response);
            observe_runtime(
                &self.observer,
                json!({"kind":"kv-response-dropped","route":"kv-expire","request_id":request_id,
                    "actual_native_response_ownership_released":true,"actual_body_read":false}),
            );
        }
        Some(count <= 5.0)
    }
    pub async fn begin(&self, description: &Value) -> Result<AuthorizedRequest, HttpOutput> {
        let path = description["path"].as_str().unwrap_or("/");
        let method = description["method"].as_str().unwrap_or("GET");
        if path.bytes().any(|b| !b.is_ascii()) {
            return Err(HttpOutput::Answer(Answer {
                status: 400,
                headers: json!({}),
                body: String::new(),
            }));
        }
        let pathname = path.split(['?', '#']).next().unwrap_or("/");
        if method != "OPTIONS"
            && pathname != "/api/generate"
            && pathname != "/krds-ux-writing/api/generate"
        {
            return Err(self.static_answer(pathname, &description["headers"]).await);
        }
        let rate_override = self.kv_limit(description).await;
        let origin = {
            // No port path panics while holding this lock; recover any external poisoning without dropping limiter state.
            let mut limiter = self
                .limiter
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            prepare_head(
                &self.config,
                description,
                &mut limiter,
                (self.clock)(),
                rate_override,
            )
        };
        origin
            .map(|origin| AuthorizedRequest { origin })
            .map_err(HttpOutput::Answer)
    }
    pub fn finish(&self, description: Value, authorized: AuthorizedRequest) -> HttpOutput {
        match prepare_body(&self.config, &description, &authorized.origin) {
            Prepared::Answer(answer) => HttpOutput::Answer(answer),
            Prepared::Generate(generation) => {
                let answer = Answer {
                    status: 200,
                    headers: generation.headers.clone(),
                    body: String::new(),
                };
                let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
                let config = self.config.clone();
                let client = self.client.clone();
                let observer = self.observer.clone();
                tokio::spawn(async move {
                    stream_request(config, client, generation, sender, observer).await;
                });
                HttpOutput::Stream { answer, receiver }
            }
        }
    }
    pub async fn handle(&self, description: Value) -> HttpOutput {
        match self.begin(&description).await {
            Ok(authorized) => self.finish(description, authorized),
            Err(answer) => answer,
        }
    }
    async fn static_answer(&self, path: &str, headers: &Value) -> HttpOutput {
        let origin = if self.config.platform == Platform::Native {
            header(headers, "origin")
        } else {
            headers["origin"].as_str().unwrap_or("").into()
        };
        let mut response_headers = cors(&self.config, &origin, false);
        let normalized = normalize_path(&json!(path.replace('\\', "/")));
        let full = lexical_absolute(self.config.assets.join(format!(".{normalized}")));
        if !full.starts_with(lexical_absolute(&self.config.assets)) {
            return HttpOutput::Answer(Answer {
                status: 403,
                headers: response_headers,
                body: "Forbidden".into(),
            });
        }
        let public = public_path(&normalized) || normalized.starts_with("/wasm/");
        let bytes = if public {
            std::fs::read(&full).ok()
        } else {
            None
        };
        let Some(bytes) = bytes else {
            response_headers["Content-Type"] = json!("text/plain; charset=utf-8");
            return HttpOutput::Answer(Answer {
                status: 404,
                headers: response_headers,
                body: "Not Found".into(),
            });
        };
        let mime = match extension(&normalized) {
            ".html" => "text/html; charset=utf-8",
            ".css" => "text/css",
            ".js" => "application/javascript",
            ".json" => "application/json",
            ".png" => "image/png",
            ".jpg" => "image/jpeg",
            ".svg" => "image/svg+xml",
            ".ico" => "image/x-icon",
            ".md" => "text/markdown",
            ".woff2" => "font/woff2",
            ".wasm" => "application/wasm",
            _ => "application/octet-stream",
        };
        response_headers["Content-Type"] = json!(mime);
        HttpOutput::Static {
            status: 200,
            headers: response_headers,
            bytes,
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
async fn stream_request(
    config: Config,
    client: reqwest::Client,
    generation: Generation,
    sender: tokio::sync::mpsc::UnboundedSender<Result<Vec<u8>, std::convert::Infallible>>,
    observer: Option<RuntimeObserver>,
) {
    use futures_util::StreamExt;
    let send = |event: Value| {
        let _ = sender.send(Ok(sse(event).into_bytes()));
    };
    let (url, payload) = match generation_payload(&config, &generation) {
        Ok(p) => p,
        Err(e) => {
            send(sse_error(&e));
            return;
        }
    };
    let ollama = config.platform == Platform::Native && !config.ollama_url.is_empty();
    let mut request = client
        .post(url)
        .header("Content-Type", "application/json")
        .body(json_text(&payload));
    // The original creates AbortSignal.timeout after constructing the body,
    // then lets Fetch perform its header conversion and request operation.
    let mut deadline = ApiDeadline::new(config.platform, ollama, observer);
    if !ollama {
        let key =
            match transport_header(&config.resolved_key(), config.platform != Platform::Native) {
                Ok(key) => key,
                Err(_) => {
                    send(sse_error(upstream_failure(&config, "connect")));
                    return;
                }
            };
        request = request
            .header("x-api-key", key)
            .header("anthropic-version", "2023-06-01");
    }
    let response = match deadline.wait("headers", request.send()).await {
        Ok(Ok(response)) => response,
        Ok(Err(_)) => {
            send(sse_error(upstream_failure(&config, "connect")));
            return;
        }
        Err(_) => {
            send(sse_error(upstream_failure(&config, "timeout")));
            return;
        }
    };
    let failed = if config.platform == Platform::Native {
        response.status().as_u16() >= 400
    } else {
        !response.status().is_success()
    };
    if failed {
        send(sse_error(upstream_failure(&config, "status")));
        return;
    }
    // Fetch exposes a null body for these successful statuses. The original
    // body.getReader() throws in its outer try, before the stream read handler.
    // Native Node HTTP retains a readable response, even when it is empty.
    if config.platform != Platform::Native && matches!(response.status().as_u16(), 204 | 205) {
        send(sse_error(upstream_failure(&config, "connect")));
        return;
    }
    let mut stream = response.bytes_stream();
    let mut decoder = encoding_rs::UTF_8.new_decoder_with_bom_removal();
    let mut parser = StreamParser::new(config.platform, ollama);
    loop {
        let next = match deadline.wait("body-read", stream.next()).await {
            Ok(next) => next,
            Err(_) => {
                // AbortSignal aborts an already received Fetch body's reader,
                // so the original platform handler catches this as a stream
                // failure. Native Node request timeouts have their own message.
                let kind = if config.platform == Platform::Native {
                    "timeout"
                } else {
                    "stream"
                };
                for event in parser.failure(upstream_failure(&config, kind)) {
                    send(event);
                }
                return;
            }
        };
        match next {
            Some(Ok(bytes)) => {
                let mut text = String::with_capacity(bytes.len() * 3 + 8);
                let _ = decoder.decode_to_string(&bytes, &mut text, false);
                for event in parser.push(&text) {
                    send(event);
                }
                if parser.settled {
                    return;
                }
            }
            Some(Err(_)) => {
                for event in parser.failure(upstream_failure(&config, "stream")) {
                    send(event);
                }
                return;
            }
            None => {
                let mut text = String::with_capacity(8);
                let _ = decoder.decode_to_string(&[], &mut text, true);
                for event in parser.push(&text).into_iter().chain(parser.finish()) {
                    send(event);
                }
                return;
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn transport_header(value: &str, fetch: bool) -> Result<reqwest::header::HeaderValue, String> {
    // WebIDL ByteString and Node HTTP headers carry Latin-1 bytes, not UTF-8.
    // Reject characters above U+00FF instead of encoding a different header.
    let value = if fetch {
        value.trim_matches([' ', '\t', '\r', '\n'])
    } else {
        value
    };
    let bytes = value
        .chars()
        .map(|c| u8::try_from(u32::from(c)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    reqwest::header::HeaderValue::from_bytes(&bytes).map_err(|error| error.to_string())
}

/// Shared API facade for Vercel and Cloudflare characterization and native adapters.
pub struct ApiEngine;
impl ApiEngine {
    pub async fn scenario(platform: Platform, input: Value) -> Result<Value, String> {
        if !input.is_object() || js::is_undefined(&input) {
            return Err("TypeError: scenario input must be an object".into());
        }
        let settings = get(&input, "env");
        let mut config = Config::from_env(platform);
        let key = get(&settings, "ANTHROPIC_API_KEY");
        config.api_key = if js::is_undefined(&key) {
            "recording-only".into()
        } else {
            js_text(&key)
        };
        let base = get(&settings, "ANTHROPIC_BASE_URL");
        config.api_base = if js::is_undefined(&base) {
            "https://api.anthropic.com/v1".into()
        } else {
            js_text(&base)
        };
        config.endpoint = shared::build_api_endpoint(json!(config.api_base))?
            .as_str()
            .unwrap_or("")
            .into();
        config.ollama_url = String::new();
        config.kv_url = fallback_text(&get(&settings, "KV_REST_API_URL"), "");
        config.kv_token = fallback_text(&get(&settings, "KV_REST_API_TOKEN"), "");
        let default_requests = json!([input
            .get("request")
            .filter(|v| truthy(v))
            .cloned()
            .unwrap_or_else(|| json!({}))]);
        let requests = get(&input, "requests");
        let requests = if truthy(&requests) {
            &requests
        } else {
            &default_requests
        };
        let requests = requests
            .as_array()
            .ok_or_else(|| "TypeError: input.requests is not iterable".to_owned())?;
        let mut limiter = RateLimiter::default();
        let mut kv_index = 0usize;
        let mock = input.get("upstream").cloned().unwrap_or_else(|| json!({}));
        let mut responses = Vec::new();
        let mut effects = Vec::new();
        for request in requests {
            let raw_method = get(request, "method");
            let method = fallback_text(&raw_method, "POST");
            let raw_method_is_string = js::string_units(&raw_method).is_some();
            let omit_body = raw_method_is_string && matches!(method.as_str(), "GET" | "HEAD");
            let raw_headers = get(request, "headers");
            let raw_headers = if truthy(&raw_headers) {
                raw_headers
            } else {
                json!({"Origin":"http://localhost:8300"})
            };
            let headers = web_headers(&raw_headers)?;
            let mut request = request.clone();
            if !request.is_object() {
                return Err("TypeError: request must be an object".into());
            }
            // Request canonicalizes six standard methods after the facade's raw
            // GET/HEAD body omission. Cloudflare chooses its callback by the raw
            // method; Vercel's handler reads the constructed Request's method.
            let normalized_method = ["DELETE", "GET", "HEAD", "OPTIONS", "POST", "PUT"]
                .into_iter()
                .find(|candidate| method.eq_ignore_ascii_case(candidate))
                .unwrap_or(method.as_str());
            if matches!(normalized_method, "GET" | "HEAD") && !omit_body {
                return Err("TypeError: Request with GET/HEAD method cannot have body.".into());
            }
            let dispatch_method = match platform {
                Platform::Vercel => normalized_method,
                Platform::Cloudflare if raw_method_is_string && method == "OPTIONS" => "OPTIONS",
                Platform::Cloudflare => "POST",
                Platform::Native => method.as_str(),
            };
            request["headers"] = headers.clone();
            request["method"] = json!(dispatch_method);
            if omit_body {
                request["body"] = json!("");
            }
            let eligible = dispatch_method != "OPTIONS"
                && (platform != Platform::Vercel || dispatch_method == "POST")
                && config.accepts_origin(headers["origin"].as_str().unwrap_or(""));
            let mut rate_override = None;
            if platform == Platform::Vercel
                && eligible
                && !config.kv_url.is_empty()
                && !config.kv_token.is_empty()
            {
                let ip = client_ip(platform, &headers, "unknown");
                let kv_headers = json!({"Authorization":format!("Bearer {}",config.kv_token)});
                effects.push(json!({"url":format!("{}/incr/rl:{ip}",config.kv_url),"method":"POST","headers":kv_headers}));
                if !truthy(&get(&mock, "kvError")) {
                    let counts = mock.get("kvCounts").and_then(Value::as_array);
                    let count = counts
                        .and_then(|c| c.get(kv_index))
                        .cloned()
                        .unwrap_or_else(|| json!(1));
                    if counts.is_some_and(|c| kv_index < c.len()) {
                        kv_index += 1;
                    }
                    if let Some(count) = count.as_f64() {
                        if count == 1.0 {
                            effects.push(json!({"url":format!("{}/expire/rl:{ip}/3600",config.kv_url),"method":"POST","headers":kv_headers}));
                            if counts.is_some_and(|c| kv_index < c.len()) {
                                kv_index += 1;
                            }
                        }
                        rate_override = Some(count <= 5.0);
                    }
                }
            }
            let answer = match prepare(&config, &request, &mut limiter, clock_ms(), rate_override) {
                Prepared::Answer(answer) => answer,
                Prepared::Generate(generation) => {
                    let (answer, effect) = mock_response(&config, generation, &mock).await?;
                    if let Some(effect) = effect {
                        effects.push(effect);
                    }
                    answer
                }
            };
            let normalized_headers: std::collections::BTreeMap<_, _> = answer
                .headers
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
                .collect();
            responses.push(
                json!({"status":answer.status,"headers":normalized_headers,"body":answer.body}),
            );
        }
        Ok(json!({"responses":responses,"effects":effects}))
    }
}
fn web_headers(value: &Value) -> Result<Value, String> {
    let Some(headers) = value.as_object() else {
        return Err("TypeError: invalid headers".into());
    };
    let mut out = serde_json::Map::new();
    for (name, value) in headers {
        let name = byte_string(name.encode_utf16().collect())?;
        let value = byte_string(domain_core::port::values::string_units(value)?)?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
        {
            return Err(format!(
                "TypeError: Headers.append: \"{name}\" is an invalid header name."
            ));
        }
        let value = value.trim_matches([' ', '\t', '\r', '\n']);
        if value.chars().any(|c| matches!(c, '\r' | '\n' | '\0')) {
            return Err(format!(
                "TypeError: Headers.append: \"{value}\" is an invalid header value."
            ));
        }
        let name = name.to_ascii_lowercase();
        let joined = out
            .get(&name)
            .and_then(Value::as_str)
            .map(|existing| format!("{existing}, {value}"))
            .unwrap_or_else(|| value.into());
        out.insert(name, json!(joined));
    }
    Ok(Value::Object(out))
}
fn byte_string(units: Vec<u16>) -> Result<String, String> {
    if let Some((index, unit)) = units.iter().enumerate().find(|(_, unit)| **unit > 255) {
        return Err(format!(
            "TypeError: Cannot convert argument to a ByteString because the character at index {index} has a value of {unit} which is greater than 255."
        ));
    }
    Ok(units
        .into_iter()
        .map(|unit| char::from(unit as u8))
        .collect())
}

// Native public HTTP and platform adapters share this request construction.
pub fn generation_payload(
    config: &Config,
    generation: &Generation,
) -> Result<(String, Value), String> {
    let data: Value =
        serde_json::from_str(include_str!("generation-data.json")).map_err(|e| e.to_string())?;
    if config.platform == Platform::Native && !config.ollama_url.is_empty() {
        let raw = format!(
            "{}/api/generate",
            config
                .ollama_url
                .strip_suffix('/')
                .unwrap_or(&config.ollama_url)
        );
        let url =
            Url::parse(&raw).map_err(|_| "OLLAMA_URL 형식이 올바르지 않습니다.".to_owned())?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err("OLLAMA_URL 형식이 올바르지 않습니다.".into());
        }
        return Ok((
            url.to_string(),
            json!({"model":config.ollama_model,"system":data["system"],"prompt":generation.message,"stream":true,"options":{"temperature":0.7,"num_predict":generation.max_tokens}}),
        ));
    }
    Ok((
        config.endpoint.clone(),
        json!({"model":"claude-sonnet-4-6","max_tokens":generation.max_tokens,"stream":true,"system":data["system"],"messages":[{"role":"user","content":generation.message}]}),
    ))
}
fn request_effect(config: &Config, url: &str, payload: Value) -> Result<Value, String> {
    let url = Url::parse(url).map_err(|e| e.to_string())?;
    let mut headers =
        json!({"Content-Type":"application/json","Content-Length":json_text(&payload).len()});
    if config.ollama_url.is_empty() {
        headers["x-api-key"] = json!(config.resolved_key());
        headers["anthropic-version"] = json!("2023-06-01");
    }
    Ok(
        json!({"method":"POST","hostname":url.host_str().unwrap_or(""),"port":url.port_or_known_default().unwrap_or(if url.scheme()=="https"{443}else{80}).to_string(),"path":format!("{}{}",url.path(),if config.ollama_url.is_empty(){url.query().map(|q|format!("?{q}")).unwrap_or_default()}else{String::new()}),"headers":headers,"body":payload}),
    )
}
pub fn upstream_failure(config: &Config, kind: &str) -> &'static str {
    let ollama = config.platform == Platform::Native && !config.ollama_url.is_empty();
    match kind {
        "timeout" if ollama => {
            "로컬 AI 응답 시간이 초과되었습니다. Ollama 모델이 로드되었는지 확인하세요."
        }
        "timeout" if config.platform == Platform::Native => {
            "응답 시간이 초과되었습니다. 다시 시도하거나 기본 양식을 사용해 주세요."
        }
        "connect" | "timeout" if ollama => {
            "Ollama에 연결할 수 없습니다. http://localhost:11434 가 실행 중인지 확인하세요."
        }
        "connect" | "timeout" if config.platform == Platform::Native => {
            "AI 서비스에 연결할 수 없습니다."
        }
        "connect" | "timeout" => {
            "AI 서비스에 연결할 수 없습니다. 잠시 후 다시 시도하거나 기본 양식을 사용해 주세요."
        }
        "stream" if config.platform == Platform::Native => "연결이 끊겼습니다.",
        "stream" => EDGE_STREAM_ERROR,
        _ if ollama => "로컬 AI 서비스 연결에 실패했습니다.",
        _ if config.platform == Platform::Native => "AI 서비스 연결에 실패했습니다.",
        _ => EDGE_CONNECTION_ERROR,
    }
}
async fn mock_response(
    config: &Config,
    generation: Generation,
    mock: &Value,
) -> Result<(Answer, Option<Value>), String> {
    let (url, payload) = match generation_payload(config, &generation) {
        Ok(request) => request,
        Err(error) => {
            return Ok((
                Answer {
                    status: 200,
                    headers: generation.headers,
                    body: sse(sse_error(&error)),
                },
                None,
            ));
        }
    };
    let effect = if config.platform == Platform::Native {
        request_effect(config, &url, payload)?
    } else {
        json!({"url":url,"method":"POST","headers":{"Content-Type":"application/json","x-api-key":config.resolved_key(),"anthropic-version":"2023-06-01"},"body":payload})
    };
    let mut body = String::new();
    let ollama = config.platform == Platform::Native && !config.ollama_url.is_empty();
    if truthy(&get(mock, "timeout")) || truthy(&get(mock, "fetchError")) {
        body.push_str(&sse(sse_error(upstream_failure(
            config,
            if truthy(&get(mock, "timeout")) {
                "timeout"
            } else {
                "connect"
            },
        ))));
    } else if js::as_number(&get(mock, "status")).unwrap_or(200.0) >= 400.0 {
        body.push_str(&sse(sse_error(upstream_failure(config, "status"))));
    } else {
        let mut parser = StreamParser::new(config.platform, ollama);
        let default = json!([
            "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"한글 😀\"}}\n\ndata: {\"type\":\"message_stop\"}\n"
        ]);
        let chunks = get(mock, "chunks");
        let chunks = if truthy(&chunks) { &chunks } else { &default };
        let Some(chunks) = chunks.as_array() else {
            return Err("TypeError: mock chunks must be iterable".into());
        };
        let mut chunks: Vec<Vec<u8>> = chunks.iter().map(|s| js_text(s).into_bytes()).collect();
        if let Some(sizes) = mock.get("chunkSizes").and_then(Value::as_array) {
            let bytes = chunks.concat();
            let mut start = 0usize;
            chunks = Vec::new();
            for size in sizes {
                let end = start
                    .saturating_add(size.as_u64().unwrap_or(0) as usize)
                    .min(bytes.len());
                chunks.push(bytes[start.min(bytes.len())..end].to_vec());
                start = end;
            }
            if start < bytes.len() {
                chunks.push(bytes[start..].to_vec());
            }
        }
        let stream_error = truthy(&get(mock, "streamError"));
        let cutoff = if config.platform == Platform::Native {
            chunks.len()
        } else {
            mock.get("streamErrorAfter")
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize
        };
        let mut decoder = encoding_rs::UTF_8.new_decoder_with_bom_removal();
        let mut failed = false;
        for (i, chunk) in chunks.iter().enumerate() {
            if stream_error && i >= cutoff {
                failed = true;
                break;
            }
            let mut text = String::with_capacity(chunk.len() * 3 + 8);
            let _ = decoder.decode_to_string(chunk, &mut text, false);
            for event in parser.push(&text) {
                body.push_str(&sse(event));
            }
        }
        if stream_error && (failed || cutoff <= chunks.len()) {
            for event in parser.failure(upstream_failure(config, "stream")) {
                body.push_str(&sse(event));
            }
        } else {
            let mut final_text = String::with_capacity(8);
            let _ = decoder.decode_to_string(&[], &mut final_text, true);
            for event in parser.push(&final_text).into_iter().chain(parser.finish()) {
                body.push_str(&sse(event));
            }
        }
    }
    Ok((
        Answer {
            status: 200,
            headers: generation.headers,
            body,
        },
        Some(effect),
    ))
}
fn strict_path(v: &Value) -> Result<&str, String> {
    v.as_str()
        .ok_or_else(|| "TypeError: path must be a string".into())
}
/// Characterization facade reaches the original native handler, utilities and transport paths.
pub async fn native_scenario(input: Value) -> Result<Value, String> {
    native_scenario_at(input, &repo_root()).await
}
/// Explicit source-root injection lets immutable path records run on another
/// build host without altering paths or normalizing any recorded output.
pub async fn native_scenario_at(input: Value, source_root: &Path) -> Result<Value, String> {
    if !input.is_object() || js::is_undefined(&input) {
        return Err("TypeError: scenario input must be an object".into());
    }
    match input.get("kind").and_then(Value::as_str).unwrap_or("") {
        "path" => {
            let value = get(&input, "path");
            let normalized = normalize_path(&value);
            Ok(
                json!({"stripped":strip_path(&value),"normalized":normalized,"public":public_path(&normalized),"resolved":lexical_absolute(source_root.join(format!(".{normalized}"))).to_string_lossy()}),
            )
        }
        "env" => Ok(parse_env(&get(&input, "value"))),
        "header" => Ok(json!(header(
            &get(&input, "headers"),
            &js_text(&get(&input, "name"))
        ))),
        "ip" => {
            let request = get(&input, "request");
            let address = request
                .get("socket")
                .and_then(|v| v.get("remoteAddress"))
                .filter(|v| truthy(v));
            Ok(address.cloned().unwrap_or_else(|| json!("unknown")))
        }
        "within" => {
            let r = get(&input, "root");
            let c = get(&input, "candidate");
            let root = lexical_absolute(strict_path(&r)?);
            let candidate = lexical_absolute(strict_path(&c)?);
            Ok(json!(candidate == root || candidate.starts_with(root)))
        }
        "endpoint" => shared::build_api_endpoint(get(&input, "baseUrl")),
        "rate" => {
            let mut rate = RateLimiter::default();
            let mut out = Vec::new();
            let steps = input
                .get("steps")
                .and_then(Value::as_array)
                .ok_or_else(|| "TypeError: input.steps is not iterable".to_owned())?;
            for step in steps {
                out.push(rate.check(
                    &js_text(&get(step, "ip")),
                    js::as_number(&get(step, "now")).unwrap_or(f64::NAN),
                ));
            }
            Ok(json!(out))
        }
        "http" => {
            let mut config = Config::from_env(Platform::Native);
            config.api_key = if js::is_undefined(&get(&input, "apiKey")) {
                "recording-only".into()
            } else {
                js_text(&get(&input, "apiKey"))
            };
            config.api_base = if js::is_undefined(&get(&input, "baseUrl")) {
                "https://api.anthropic.com/v1".into()
            } else {
                js_text(&get(&input, "baseUrl"))
            };
            // The original captures API_ENDPOINT at module initialization; its getter later reads live env only for the key.
            config.endpoint = "https://api.anthropic.com/v1/messages".into();
            config.ollama_url = js_trim(&fallback_text(&get(&input, "ollamaUrl"), "")).into();
            config.ollama_model = "exaone3.5:32b".into();
            let default_requests = json!([input
                .get("request")
                .filter(|v| truthy(v))
                .cloned()
                .unwrap_or_else(|| json!({}))]);
            let requests = get(&input, "requests");
            let requests = if truthy(&requests) {
                &requests
            } else {
                &default_requests
            };
            let requests = requests
                .as_array()
                .ok_or_else(|| "TypeError: input.requests is not iterable".to_owned())?;
            let mut limiter = RateLimiter::default();
            let mut responses = Vec::new();
            let mut effects = Vec::new();
            let mock = input.get("upstream").cloned().unwrap_or_else(|| json!({}));
            for request in requests {
                match prepare(&config, request, &mut limiter, clock_ms(), None) {
                    Prepared::Answer(answer) => responses.push(
                        json!({"status":answer.status,"headers":answer.headers,"body":answer.body}),
                    ),
                    Prepared::Generate(generation) => {
                        let (answer, effect) = mock_response(&config, generation, &mock).await?;
                        if let Some(effect) = effect {
                            effects.push(effect);
                        }
                        responses.push(json!({"status":answer.status,"headers":answer.headers,"body":answer.body}));
                    }
                }
            }
            Ok(json!({"responses":responses,"effects":effects}))
        }
        _ => Err("TypeError: unknown scenario kind".into()),
    }
}
fn clock_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rate_boundary_and_capacity() {
        let mut r = RateLimiter::default();
        for _ in 0..5 {
            assert!(r.check("a", 0.0));
        }
        assert!(!r.check("a", 3_600_000.0));
        assert!(r.check("a", 3_600_001.0));
        let mut r = RateLimiter::default();
        for i in 0..1000 {
            assert!(r.check(&i.to_string(), 0.0));
        }
        assert!(!r.check("new", 1.0));
        assert!(r.check("new", 3_600_001.0));
    }
    #[test]
    fn source_paths_and_prefix_security() {
        assert_eq!(
            normalize_path(&json!("/krds-ux-writing/generator/")),
            "/generator/index.html"
        );
        assert_eq!(
            normalize_path(&json!("/shared/../../server.js")),
            "/server.js"
        );
        assert!(!public_path("/server.js"));
        assert_eq!(normalize_path(&json!("../x")), "/../x/index.html");
    }
    #[test]
    fn utf16_validation_and_optional_types() {
        let good =
            json!({"agencyName":"😀".repeat(25),"agencyType":"공공기관","samples":["다음 행동"]});
        assert!(validate(&good).is_ok());
        let mut bad = good;
        bad["agencyName"] = json!("😀".repeat(26));
        assert_eq!(
            validate(&bad).unwrap_err(),
            "기관명은 1~50자 사이여야 합니다."
        );
    }
    #[test]
    fn terminal_sse_is_once_and_eof_flushes() {
        let mut p = StreamParser::new(Platform::Native, false);
        assert_eq!(p.push("data: {\"type\":\"message_stop\"}\n"), vec![done()]);
        assert!(p.finish().is_empty());
        assert!(p.failure("error").is_empty());
        let mut p = StreamParser::new(Platform::Native, false);
        assert!(p.push("data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"😀\"}}").is_empty());
        assert_eq!(
            p.finish(),
            vec![json!({"type":"chunk","text":"😀"}), done()]
        );
    }
}
#[path = "shared.rs"]
pub mod shared;

const CONFIG_ERROR: &str = "AI 서비스 구성이 완료되지 않았습니다. 관리자에게 문의해 주세요.";
const RATE_ERROR: &str = "요청 한도를 초과했습니다. 1시간 후 다시 시도해 주세요.";
const EDGE_CONNECTION_ERROR: &str =
    "AI 서비스 연결에 실패했습니다. 잠시 후 다시 시도하거나 기본 양식을 사용해 주세요.";
const EDGE_STREAM_ERROR: &str = "연결이 끊겼습니다. 다시 시도하거나 기본 양식을 사용해 주세요.";
const ORIGINS: [&str; 5] = [
    "https://thenisaid.github.io",
    "http://localhost:3000",
    "http://127.0.0.1:3000",
    "http://localhost:8300",
    "http://127.0.0.1:8300",
];
const ROOT_FILES: [&str; 17] = [
    "/index.html",
    "/archive.html",
    "/archive.js",
    "/before-after.html",
    "/demo-slides.html",
    "/jargon-dictionary.json",
    "/jargon-dictionary.js",
    "/krds-guide-intro.html",
    "/krds-lint.js",
    "/lint.html",
    "/lint-ui.js",
    "/prompt-library.html",
    "/script.js",
    "/sema_p1.html",
    "/sema_p2.html",
    "/sema_p3.html",
    "/sema_p4.html",
];
const PREFIXES: [&str; 8] = [
    "/case-studies/",
    "/corpus/",
    "/derived/",
    "/dictionary/",
    "/generator/",
    "/principles/",
    "/research/",
    "/shared/",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Native,
    Vercel,
    Cloudflare,
}
#[derive(Clone, Debug)]
pub struct Config {
    pub platform: Platform,
    pub api_base: String,
    pub api_key: String,
    pub endpoint: String,
    pub ollama_url: String,
    pub ollama_model: String,
    pub kv_url: String,
    pub kv_token: String,
    pub insecure_tls: bool,
    pub lan_origin: Option<String>,
    pub assets: PathBuf,
}
impl Config {
    pub fn from_env(platform: Platform) -> Self {
        let api_base = std::env::var("ANTHROPIC_BASE_URL")
            .unwrap_or_else(|_| "https://api.anthropic.com/v1".into());
        let api_key = std::env::var("ANTHROPIC_API_KEY").unwrap_or_default();
        let endpoint = shared::build_api_endpoint(json!(api_base))
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_else(|| "https://api.anthropic.com/v1/messages".into());
        Self {
            platform,
            api_base,
            api_key,
            endpoint,
            ollama_url: std::env::var("OLLAMA_URL")
                .unwrap_or_default()
                .trim()
                .into(),
            ollama_model: std::env::var("OLLAMA_MODEL").unwrap_or_else(|_| "exaone3.5:32b".into()),
            kv_url: std::env::var("KV_REST_API_URL").unwrap_or_default(),
            kv_token: std::env::var("KV_REST_API_TOKEN").unwrap_or_default(),
            insecure_tls: std::env::var("ALLOW_INSECURE_TLS").as_deref() == Ok("true"),
            lan_origin: None,
            assets: std::env::var_os("KRDS_ASSET_ROOT")
                .map(PathBuf::from)
                .unwrap_or_else(repo_root),
        }
    }
    pub fn resolved_key(&self) -> String {
        shared::get_anthropic_api_key(json!(self.api_base), json!(self.api_key))
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default()
    }
    pub fn accepts_origin(&self, origin: &str) -> bool {
        ORIGINS.contains(&origin)
            || (matches!(self.platform, Platform::Vercel | Platform::Cloudflare)
                && origin == "https://krds-ux-writing.vercel.app")
            || (self.platform == Platform::Native && self.lan_origin.as_deref() == Some(origin))
    }
}
fn repo_root() -> PathBuf {
    lexical_absolute(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
fn lexical_absolute(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    let absolute = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(path)
    };
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}
fn undefined() -> Value {
    js::undefined()
}
fn get(v: &Value, key: &str) -> Value {
    if let Some(pairs) = v
        .as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get("$object16"))
        .and_then(Value::as_array)
    {
        return pairs
            .iter()
            .filter_map(Value::as_array)
            .find(|pair| {
                pair.len() == 2
                    && js::string_units(&pair[0])
                        .is_some_and(|units| units.iter().copied().eq(key.encode_utf16()))
            })
            .map(|pair| pair[1].clone())
            .unwrap_or_else(undefined);
    }
    if js::is_undefined(v) || js::string_units(v).is_some() || js::as_number(v).is_some() {
        return undefined();
    }
    v.get(key).cloned().unwrap_or_else(undefined)
}
fn truthy(v: &Value) -> bool {
    if v.is_null() || js::is_undefined(v) {
        return false;
    }
    if let Some(n) = js::as_number(v) {
        return n != 0.0 && !n.is_nan();
    }
    if let Some(s) = js::string_units(v) {
        return !s.is_empty();
    }
    !matches!(v, Value::Bool(false))
}
fn js_units(v: &Value) -> Vec<u16> {
    if let Some(s) = js::string_units(v) {
        return s;
    }
    if js::is_undefined(v) {
        return "undefined".encode_utf16().collect();
    }
    if let Some(n) = js::as_number(v) {
        return js::number_to_string(n).encode_utf16().collect();
    }
    if let Some(a) = v.as_array() {
        let mut out = Vec::new();
        for (i, v) in a.iter().enumerate() {
            if i > 0 {
                out.push(44);
            }
            if !v.is_null() && !js::is_undefined(v) {
                out.extend(js_units(v));
            }
        }
        return out;
    }
    match v {
        Value::Null => "null".encode_utf16().collect(),
        Value::Bool(b) => b.to_string().encode_utf16().collect(),
        _ => "[object Object]".encode_utf16().collect(), // recorded-literal: standard ECMAScript String(object) default.
    }
}
fn js_text(v: &Value) -> String {
    String::from_utf16_lossy(&js_units(v))
}
fn is_space(u: u16) -> bool {
    matches!(u, 0x0009..=0x000d | 0x0020 | 0x00a0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff)
}
fn trim_units(s: &[u16]) -> &[u16] {
    let a = s.iter().position(|u| !is_space(*u)).unwrap_or(s.len());
    let b = s.iter().rposition(|u| !is_space(*u)).map_or(a, |i| i + 1);
    &s[a..b]
}
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c| c as u32 <= u16::MAX as u32 && is_space(c as u16))
}
fn fallback_text(v: &Value, fallback: &str) -> String {
    if truthy(v) {
        js_text(v)
    } else {
        fallback.into()
    }
}
fn strip_path(path: &Value) -> String {
    let s = fallback_text(path, "/");
    if s == "/krds-ux-writing" || s == "/krds-ux-writing/" {
        "/".into()
    } else if s.starts_with("/krds-ux-writing/") {
        s["/krds-ux-writing".len()..].into()
    } else {
        s
    }
}
fn normalize_posix(s: &str) -> String {
    if s.is_empty() {
        return ".".into();
    }
    let absolute = s.starts_with('/');
    let trailing = s.ends_with('/');
    let mut parts = Vec::new();
    for part in s.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            ".." if !absolute => parts.push(".."),
            ".." => {}
            _ => parts.push(part),
        }
    }
    let mut result = format!("{}{}", if absolute { "/" } else { "" }, parts.join("/"));
    if result.is_empty() {
        result.push('.');
    }
    if trailing && result != "/" {
        result.push('/');
    }
    result
}
fn extension(s: &str) -> &str {
    let file = s.rsplit('/').next().unwrap_or("");
    match file.rfind('.') {
        Some(i) if i > 0 => &file[i..],
        _ => "",
    }
}
fn normalize_path(path: &Value) -> String {
    let mut s = normalize_posix(&strip_path(path));
    if !s.starts_with('/') {
        s.insert(0, '/');
    }
    if s == "/" {
        return "/index.html".into();
    }
    if s == "/generator" || s == "/generator/" {
        return "/generator/index.html".into();
    }
    if s.ends_with('/') {
        return format!("{s}index.html");
    }
    if extension(&s).is_empty() {
        return format!("{s}/index.html");
    }
    s
}
fn public_path(s: &str) -> bool {
    ROOT_FILES.contains(&s) || PREFIXES.iter().any(|prefix| s.starts_with(prefix))
}
fn parse_env(value: &Value) -> Value {
    let units = if truthy(value) {
        js_units(value)
    } else {
        Vec::new()
    };
    let s = trim_units(&units);
    let quoted = s.len() >= 2
        && ((s[0] == 34 && s[s.len() - 1] == 34) || (s[0] == 39 && s[s.len() - 1] == 39));
    js::utf16_string(if quoted { &s[1..s.len() - 1] } else { s })
}
fn header(headers: &Value, name: &str) -> String {
    let value = get(headers, name);
    if let Some(a) = value.as_array() {
        return a
            .iter()
            .filter_map(Value::as_str)
            .map(js_trim)
            .find(|s| !s.is_empty())
            .unwrap_or("")
            .into();
    }
    value.as_str().map(js_trim).unwrap_or("").into()
}
fn client_ip(platform: Platform, headers: &Value, peer: &str) -> String {
    if platform == Platform::Native {
        return if peer.is_empty() {
            "unknown".into()
        } else {
            peer.into()
        };
    }
    if platform == Platform::Cloudflare {
        let cf = get(headers, "cf-connecting-ip");
        if truthy(&cf) {
            return js_trim(&js_text(&cf)).into();
        }
    }
    let forwarded = get(headers, "x-forwarded-for");
    let f = if truthy(&forwarded) {
        js_text(&forwarded)
    } else {
        String::new()
    };
    let mut parts = f.split(',').map(js_trim).filter(|s| !s.is_empty());
    let ip = if platform == Platform::Vercel {
        parts.next_back()
    } else {
        parts.next()
    };
    ip.unwrap_or("unknown").into()
}
#[derive(Clone, Debug)]
struct Window {
    start: f64,
    count: usize,
}
#[derive(Default, Clone, Debug)]
pub struct RateLimiter {
    entries: indexmap::IndexMap<String, Window>,
}
impl RateLimiter {
    pub fn check(&mut self, ip: &str, now: f64) -> bool {
        let expired = self
            .entries
            .get(ip)
            .is_none_or(|w| now - w.start > 3_600_000.0);
        if expired {
            if self.entries.len() >= 1000 {
                let keys: Vec<_> = self.entries.keys().cloned().collect();
                for key in keys {
                    if self
                        .entries
                        .get(&key)
                        .is_some_and(|w| now - w.start > 3_600_000.0)
                    {
                        self.entries.shift_remove(&key);
                    }
                    if self.entries.len() < 1000 {
                        break;
                    }
                }
            }
            if self.entries.len() < 1000 {
                self.entries.insert(
                    ip.into(),
                    Window {
                        start: now,
                        count: 1,
                    },
                );
                return true;
            }
            return false;
        }
        let Some(window) = self.entries.get_mut(ip) else {
            return false;
        };
        if window.count >= 5 {
            return false;
        }
        window.count += 1;
        true
    }
}
#[derive(Clone, Debug)]
pub struct Answer {
    pub status: u16,
    pub headers: Value,
    pub body: String,
}
#[derive(Clone, Debug)]
pub struct Generation {
    pub mode: String,
    pub message: Value,
    pub max_tokens: u32,
    pub headers: Value,
}
pub enum Prepared {
    Answer(Answer),
    Generate(Generation),
}
fn cors(config: &Config, origin: &str, preflight: bool) -> Value {
    let mut headers = serde_json::Map::new();
    if config.accepts_origin(origin) {
        headers.insert("Access-Control-Allow-Origin".into(), json!(origin));
    }
    headers.insert("Vary".into(), json!("Origin"));
    if config.platform == Platform::Native || preflight {
        headers.insert(
            "Access-Control-Allow-Methods".into(),
            json!(if config.platform == Platform::Native {
                "GET, POST, OPTIONS"
            } else {
                "POST, OPTIONS"
            }),
        );
        headers.insert("Access-Control-Allow-Headers".into(), json!("Content-Type"));
    }
    Value::Object(headers)
}
fn error_answer(config: &Config, origin: &str, status: u16, error: &str) -> Answer {
    let mut headers = cors(config, origin, false);
    if config.platform != Platform::Native {
        let mut reordered = serde_json::Map::new();
        reordered.insert("Content-Type".into(), json!("application/json"));
        if let Some(h) = headers.as_object() {
            reordered.extend(h.clone());
        }
        headers = Value::Object(reordered);
    } else {
        headers["Content-Type"] = json!("application/json");
    }
    Answer {
        status,
        headers,
        body: json!({"error":error}).to_string(),
    }
}
fn validate(body: &Value) -> Result<(String, Value, u32), &'static str> {
    if !body.is_object() {
        return Err("요청 형식이 올바르지 않습니다.");
    }
    let name = get(body, "agencyName");
    let name = if js::string_units(&name).is_some() {
        name
    } else {
        json!("")
    };
    let name_units = js_units(&name);
    let n = trim_units(&name_units).len();
    if !(1..=50).contains(&n) {
        return Err("기관명은 1~50자 사이여야 합니다.");
    }
    let data: Value =
        serde_json::from_str(include_str!("generation-data.json")).map_err(|_| CONFIG_ERROR)?;
    if !data["agencyTypes"]
        .as_array()
        .is_some_and(|types| types.contains(&get(body, "agencyType")))
    {
        return Err("올바른 기관 유형을 선택해 주세요.");
    }
    let mode = js::string_units(&get(body, "mode"))
        .map(|s| String::from_utf16_lossy(trim_units(&s)))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "guide-draft".into());
    if !data["modes"]
        .as_array()
        .is_some_and(|modes| modes.contains(&json!(mode)))
    {
        return Err("올바른 작업 모드를 선택해 주세요.");
    }
    let Some(samples) = body
        .get("samples")
        .and_then(Value::as_array)
        .filter(|s| !s.is_empty())
    else {
        return Err("샘플 텍스트를 1개 이상 입력해 주세요.");
    };
    if samples.len() > 3 {
        return Err("샘플 텍스트는 최대 3개까지 입력할 수 있습니다.");
    }
    let samples: Vec<Value> = samples
        .iter()
        .filter(|value| js::string_units(value).is_some_and(|s| !trim_units(&s).is_empty()))
        .cloned()
        .collect();
    if samples.is_empty() {
        return Err("유효한 샘플 텍스트를 1개 이상 입력해 주세요.");
    }
    if samples.iter().any(|s| trim_units(&js_units(s)).len() > 500) {
        return Err("각 샘플 텍스트는 500자 이하여야 합니다.");
    }
    let mut input = json!({"mode":mode,"agencyName":name,"agencyType":get(body,"agencyType"),"samples":samples});
    for (key, max, error) in [
        ("screenType", 40, "화면 맥락 값을 확인해 주세요."),
        ("toneTarget", 40, "목표 톤 값을 확인해 주세요."),
        ("taskBrief", 300, "추가 요청은 300자 이하여야 합니다."),
    ] {
        let field = shared::read_optional_string_field(body.clone(), json!(key), json!(max))
            .map_err(|_| error)?;
        if field["ok"] != true {
            return Err(error);
        }
        input[key] = field["value"].clone();
    }
    let message = shared::build_user_message(input).map_err(|_| CONFIG_ERROR)?;
    if js::string_units(&message).is_none() {
        return Err(CONFIG_ERROR);
    }
    let max_tokens = if mode == "derivative-guide" {
        2800
    } else {
        2200
    };
    Ok((mode, message, max_tokens))
}
pub fn prepare_head(
    config: &Config,
    description: &Value,
    limiter: &mut RateLimiter,
    now: f64,
    rate_override: Option<bool>,
) -> Result<String, Answer> {
    let method = fallback_text(&get(description, "method"), "POST");
    let path = fallback_text(&get(description, "path"), "/api/generate");
    let mut headers = get(description, "headers");
    if !truthy(&headers) {
        headers = json!({"origin":"http://localhost:8300"});
    }
    let headers = if let Some(h) = headers.as_object() {
        Value::Object(
            h.iter()
                .map(|(k, v)| (k.to_lowercase(), v.clone()))
                .collect(),
        )
    } else {
        json!({})
    };
    let origin = if config.platform == Platform::Native {
        header(&headers, "origin")
    } else {
        headers
            .get("origin")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    if method == "OPTIONS" {
        return Err(Answer {
            status: 204,
            headers: cors(config, &origin, true),
            body: String::new(),
        });
    }
    if config.platform == Platform::Vercel && method != "POST" {
        return Err(error_answer(
            config,
            &origin,
            405,
            "허용되지 않는 메서드입니다.",
        ));
    }
    if config.platform == Platform::Native
        && (method != "POST"
            || (path != "/api/generate" && path != "/krds-ux-writing/api/generate"))
    {
        let mut h = cors(config, &origin, false);
        h["Content-Type"] = json!("text/plain; charset=utf-8");
        return Err(Answer {
            status: 404,
            headers: h,
            body: "Not Found".into(),
        });
    }
    if !config.accepts_origin(&origin) {
        return Err(error_answer(
            config,
            &origin,
            403,
            "허용되지 않은 출처입니다.",
        ));
    }
    let peer = fallback_text(&get(description, "ip"), "127.0.0.1");
    if !rate_override
        .unwrap_or_else(|| limiter.check(&client_ip(config.platform, &headers, &peer), now))
    {
        return Err(error_answer(config, &origin, 429, RATE_ERROR));
    }
    Ok(origin)
}

pub fn prepare_body(config: &Config, description: &Value, origin: &str) -> Prepared {
    let raw = match description.get("body") {
        Some(v) if js::is_undefined(v) => "{}".into(),
        Some(v) if js::string_units(v).is_some() => js_text(v),
        Some(v) => json_text(v),
        None => "{}".into(),
    };
    // Native TextDecoder consumes one BOM. The characterized Node Request.json
    // consumes one in utf8DecodeBytes and one in TextDecoder (Node 22.23.5).
    // Live transports mark their already decoded body to avoid consuming twice.
    let default_bom_count: usize = if config.platform == Platform::Native {
        1
    } else {
        2
    };
    // Host-only metadata describes the platform's Fetch implementation. Actual
    // workerd Request.json consumes one BOM; Node's Request.json consumes two.
    // This field never comes from the public JSON request payload.
    let bom_count = description
        .get("jsonBomCount")
        .and_then(Value::as_u64)
        .filter(|count| (1..=2).contains(count))
        .map_or(default_bom_count, |count| count as usize);
    let bom_count = bom_count.saturating_sub(usize::from(
        description.get("bodyDecoded") == Some(&Value::Bool(true)),
    ));
    let mut raw_json = raw.as_str();
    for _ in 0..bom_count {
        raw_json = raw_json.strip_prefix('\u{feff}').unwrap_or(raw_json);
    }
    let body = match request_payload(raw_json) {
        Some(body) => body,
        None => {
            return Prepared::Answer(error_answer(
                config,
                origin,
                400,
                "요청 형식이 올바르지 않습니다.",
            ));
        }
    };
    let (mode, message, max_tokens) = match validate(&body) {
        Ok(g) => g,
        Err(error) => return Prepared::Answer(error_answer(config, origin, 400, error)),
    };
    if (config.platform != Platform::Native || config.ollama_url.is_empty())
        && config.resolved_key().is_empty()
    {
        return Prepared::Answer(error_answer(config, origin, 503, CONFIG_ERROR));
    }
    let mut h = cors(config, origin, false);
    h["Content-Type"] = json!("text/event-stream");
    h["Cache-Control"] = json!("no-cache");
    if config.platform == Platform::Native {
        h["Connection"] = json!("keep-alive");
    }
    Prepared::Generate(Generation {
        mode,
        message,
        max_tokens,
        headers: h,
    })
}
pub fn prepare(
    config: &Config,
    description: &Value,
    limiter: &mut RateLimiter,
    now: f64,
    rate_override: Option<bool>,
) -> Prepared {
    match prepare_head(config, description, limiter, now, rate_override) {
        Ok(origin) => prepare_body(config, description, &origin),
        Err(answer) => Prepared::Answer(answer),
    }
}
pub fn sse(value: Value) -> String {
    format!("data: {}\n\n", json_text(&value))
}
/// The same JSON.stringify encoding is used for outbound requests and SSE,
/// including UTF-16 lone units, non-finite numbers and integer-key ordering.
pub fn json_text(value: &Value) -> String {
    // INFALLIBLE: runtime values are either computed JSON shapes or are produced
    // by JsonNode::into_value, which constructs valid lossless transport pairs.
    domain_core::port::json_stringify(value, false).expect("valid computed JSON transport")
}
fn request_payload(text: &str) -> Option<Value> {
    let mut parsed = parse_json(&text.encode_utf16().collect::<Vec<_>>())?;
    let JsonNode::Object(fields) = &mut parsed else {
        return None;
    };
    // The original reads exactly these own fields. Keep their values lossless;
    // unconsumed keys can themselves contain lone surrogates and are ignored.
    let mut body = serde_json::Map::new();
    for (key, mut value) in std::mem::take(fields) {
        let Ok(key) = String::from_utf16(&key) else {
            continue;
        };
        if [
            "agencyName",
            "agencyType",
            "mode",
            "samples",
            "screenType",
            "toneTarget",
            "taskBrief",
        ]
        .contains(&key.as_str())
        {
            // The original schema reads string scalars and the immediate samples
            // array. Nested containers are invalid scalars/samples; their contents
            // are never read, cloned or serialized by validation. Keep the original
            // container type and outer sample count without recursively materializing
            // an ignored subtree as a serde_json::Value.
            let projected = match &mut value {
                JsonNode::Array(samples) if key == "samples" => {
                    let mut projected = Vec::with_capacity(samples.len());
                    for mut sample in std::mem::take(samples) {
                        projected.push(match &mut sample {
                            JsonNode::Array(_) => json!([]),
                            JsonNode::Object(_) => json!({}),
                            _ => sample.into_value().ok()?,
                        });
                    }
                    Value::Array(projected)
                }
                JsonNode::Array(_) => json!([]),
                JsonNode::Object(_) => json!({}),
                _ => value.into_value().ok()?,
            };
            body.insert(key, projected);
        }
    }
    Some(Value::Object(body))
}
pub fn sse_error(message: &str) -> Value {
    json!({"type":"error","message":message})
}
fn done() -> Value {
    json!({"type":"done"})
}
#[derive(Debug)]
pub struct StreamParser {
    pub platform: Platform,
    pub ollama: bool,
    pub buffer: String,
    pub saw_content: bool,
    pub settled: bool,
}
impl StreamParser {
    pub fn new(platform: Platform, ollama: bool) -> Self {
        Self {
            platform,
            ollama,
            buffer: String::new(),
            saw_content: false,
            settled: false,
        }
    }
    pub fn push(&mut self, text: &str) -> Vec<Value> {
        self.buffer.push_str(text);
        let mut out = Vec::new();
        while !self.settled {
            let Some(i) = self.buffer.find('\n') else {
                break;
            };
            let line = self.buffer[..i].to_owned();
            self.buffer.drain(..=i);
            if let Some(v) = self.line(&line) {
                out.push(v);
            }
        }
        out
    }
    fn line(&mut self, line: &str) -> Option<Value> {
        let trimmed = js_trim(line);
        let payload = if self.ollama {
            trimmed
        } else {
            let data = trimmed.strip_prefix("data:")?;
            data.strip_prefix(' ').unwrap_or(data)
        };
        let event = parse_json(&payload.encode_utf16().collect::<Vec<_>>())
            .and_then(|node| node.into_value().ok())?;
        // The edge callbacks read evt.type outside JSON.parse's catch. JSON null
        // therefore reaches their outer stream catch and cancels the reader.
        if event.is_null() && !self.ollama && self.platform != Platform::Native {
            self.settled = true;
            return Some(sse_error(EDGE_STREAM_ERROR));
        }
        if self.ollama {
            if truthy(&get(&event, "done")) {
                self.settled = true;
                return Some(done());
            }
            let response = get(&event, "response");
            if truthy(&response) {
                self.saw_content = true;
                return Some(json!({"type":"chunk","text":response}));
            }
        } else if get(&event, "type") == "content_block_delta"
            && get(&get(&event, "delta"), "type") == "text_delta"
        {
            self.saw_content = true;
            let mut chunk = json!({"type":"chunk"});
            let text = get(&get(&event, "delta"), "text");
            if !js::is_undefined(&text) {
                chunk["text"] = text;
            }
            return Some(chunk);
        } else if get(&event, "type") == "message_stop" {
            self.settled = true;
            return Some(done());
        } else if get(&event, "type") == "error" {
            self.settled = true;
            return Some(sse_error(if self.platform == Platform::Native {
                "AI 처리 중 오류가 발생했습니다."
            } else {
                "AI 처리 중 오류가 발생했습니다. 다시 시도하거나 기본 양식을 사용해 주세요."
            }));
        }
        None
    }
    pub fn finish(&mut self) -> Vec<Value> {
        if self.settled {
            return vec![];
        }
        let line = std::mem::take(&mut self.buffer);
        let mut out = Vec::new();
        if !js_trim(&line).is_empty()
            && let Some(v) = self.line(&line)
        {
            out.push(v);
        }
        if !self.settled {
            out.push(if self.saw_content {
                done()
            } else {
                sse_error(if self.ollama {
                    "로컬 AI 서비스 연결에 실패했습니다. Ollama가 실행 중인지 확인하세요."
                } else if self.platform == Platform::Native {
                    "AI 서비스 연결에 실패했습니다."
                } else {
                    EDGE_CONNECTION_ERROR
                })
            });
            self.settled = true;
        }
        out
    }
    pub fn failure(&mut self, message: &str) -> Vec<Value> {
        if self.settled {
            return vec![];
        }
        self.settled = true;
        vec![sse_error(message)]
    }
}
