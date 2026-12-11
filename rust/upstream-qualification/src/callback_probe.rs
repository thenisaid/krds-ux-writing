//! Private callback probe over the public production decision and stream kernel.
//! No JavaScript handler or response fixture is implemented here. The caller
//! supplies the declared Fetch host ABI and deterministic upstream mock bytes.
use base64::{Engine, engine::general_purpose::STANDARD};
use encoding_rs::{CoderResult, UTF_8};
use krds_generation_core::port::{
    self, Answer, ApiDeadline, Config, HttpOutput, Platform, Prepared, RateLimiter, Runtime,
    StreamParser, shared,
};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

type ProbeResult<T> = Result<T, String>;

fn required<'a>(value: &'a Value, name: &str) -> ProbeResult<&'a Value> {
    value
        .get(name)
        .ok_or_else(|| format!("missing probe field: {name}"))
}

fn text<'a>(value: &'a Value, name: &str) -> ProbeResult<&'a str> {
    required(value, name)?
        .as_str()
        .ok_or_else(|| format!("probe field must be a string: {name}"))
}

fn raw_bytes(value: &Value) -> ProbeResult<Vec<u8>> {
    let encoded = text(value, "base64")?;
    let decoded = STANDARD
        .decode(encoded)
        .map_err(|error| error.to_string())?;
    if value["bytes"].as_u64() != Some(decoded.len() as u64) || STANDARD.encode(&decoded) != encoded
    {
        return Err("noncanonical or incorrectly sized probe byte input".into());
    }
    Ok(decoded)
}

fn byte_value(value: &[u8]) -> Value {
    json!({"bytes":value.len(),"base64":STANDARD.encode(value)})
}

fn utf8(value: &[u8]) -> ProbeResult<String> {
    let mut decoder = UTF_8.new_decoder_with_bom_removal();
    decode(&mut decoder, value, true)
}

fn decode(decoder: &mut encoding_rs::Decoder, value: &[u8], last: bool) -> ProbeResult<String> {
    let capacity = value
        .len()
        .checked_mul(3)
        .and_then(|n| n.checked_add(16))
        .ok_or("probe decoder capacity overflow")?;
    let mut decoded = String::with_capacity(capacity);
    let (result, consumed, _) = decoder.decode_to_string(value, &mut decoded, last);
    if result != CoderResult::InputEmpty || consumed != value.len() {
        return Err("probe UTF-8 decoder did not consume its complete input".into());
    }
    Ok(decoded)
}

fn config(platform: Platform, env: &Value) -> ProbeResult<Config> {
    let field = |name: &str, fallback: &str| -> ProbeResult<String> {
        match env.get(name) {
            Some(value) => value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("explicit environment value must be text: {name}")),
            None => Ok(fallback.to_owned()),
        }
    };
    if !env.is_object() {
        return Err("probe environment must be an explicit object".into());
    }
    let api_base = field("ANTHROPIC_BASE_URL", "https://api.anthropic.com/v1")?;
    let endpoint = shared::build_api_endpoint(json!(api_base))?
        .as_str()
        .ok_or("production endpoint function did not return text")?
        .to_owned();
    Ok(Config {
        platform,
        api_base,
        api_key: field("ANTHROPIC_API_KEY", "")?,
        endpoint,
        ollama_url: String::new(),
        ollama_model: String::new(),
        kv_url: field("KV_REST_API_URL", "")?,
        kv_token: field("KV_REST_API_TOKEN", "")?,
        insecure_tls: false,
        lan_origin: None,
        assets: PathBuf::new(),
    })
}

fn fetch_request(target: &str, headers: Value, body: Option<&[u8]>, deadline: bool) -> Value {
    json!({"literal_target":target,"method":"POST","original_header_fields":headers,
        "body":body.map(byte_value),"uses_declared_host_api_deadline":deadline})
}

fn mock_error(value: &Value, site: &str, phase: &str, platform: Platform) -> ProbeResult<Value> {
    // A reached local fault site is the input to the separately source-bound
    // host compatibility trace. No case ID or expected stack is consumed here.
    let name = text(value, "name")?;
    Ok(
        json!({"name":name,"message":text(value,"message")?,"stack":null,
        "native_fault":{"site":site,"phase":phase,
            "platform":if platform==Platform::Vercel {"vercel"} else {"cloudflare"},
            "constructor":if site=="api-fetch" && name!="Error" {"DOMException"} else {"Error"},
            "reached_from_actual_local_mock_fault":true}}),
    )
}

struct KvState {
    mock: Value,
    errors: Value,
    effects: Vec<Value>,
    wire: Vec<Value>,
    responses: Vec<Value>,
    failures: Vec<String>,
}

struct KvSink {
    state: Arc<Mutex<KvState>>,
    stopped: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

fn bounded_blocking_stream(stream: &TcpStream) -> ProbeResult<()> {
    // Darwin can inherit the listener's nonblocking mode on an accepted socket.
    // Only accept is polled; each bounded HTTP exchange waits for actual bytes.
    stream
        .set_nonblocking(false)
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .map_err(|error| error.to_string())?;
    stream
        .set_write_timeout(Some(std::time::Duration::from_secs(2)))
        .map_err(|error| error.to_string())
}

impl KvSink {
    fn new(config: &Config) -> ProbeResult<Self> {
        if config.kv_url != "http://127.0.0.1:18081/kv" {
            return Err("native KV probe permits only the exact declared loopback mock URL".into());
        }
        let listener = TcpListener::bind("127.0.0.1:18081").map_err(|error| error.to_string())?;
        listener
            .set_nonblocking(true)
            .map_err(|error| error.to_string())?;
        let stopped = Arc::new(AtomicBool::new(false));
        let state = Arc::new(Mutex::new(KvState {
            mock: Value::Null,
            errors: Value::Null,
            effects: Vec::new(),
            wire: Vec::new(),
            responses: Vec::new(),
            failures: Vec::new(),
        }));
        let thread_state = Arc::clone(&state);
        let thread_stopped = Arc::clone(&stopped);
        let thread = std::thread::spawn(move || {
            while !thread_stopped.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let result = (|| -> ProbeResult<()> {
                            bounded_blocking_stream(&stream)?;
                            let mut raw = Vec::new();
                            let mut byte = [0];
                            while !raw.ends_with(b"\r\n\r\n") {
                                stream
                                    .read_exact(&mut byte)
                                    .map_err(|error| error.to_string())?;
                                raw.push(byte[0]);
                                if raw.len() > 65536 {
                                    return Err(
                                        "local KV request exceeds bounded header input".into()
                                    );
                                }
                            }
                            let head = String::from_utf8(raw.clone())
                                .map_err(|error| error.to_string())?;
                            let mut lines = head.split("\r\n");
                            let first = lines.next().ok_or("missing local KV request line")?;
                            let mut parts = first.split(' ');
                            let method = parts.next().ok_or("missing local KV method")?;
                            let target = parts.next().ok_or("missing local KV target")?;
                            let mut headers = Vec::new();
                            for line in lines.filter(|line| !line.is_empty()) {
                                let (name, value) =
                                    line.split_once(':').ok_or("malformed local KV header")?;
                                headers.push((
                                    name.to_ascii_lowercase(),
                                    value.trim_start().to_owned(),
                                ));
                            }
                            let length = headers
                                .iter()
                                .find(|(name, _)| name == "content-length")
                                .map_or(Ok(0), |(_, value)| {
                                    value.parse::<usize>().map_err(|error| error.to_string())
                                })?;
                            if length > 65536 {
                                return Err("local KV request exceeds bounded body input".into());
                            }
                            let mut body = vec![0; length];
                            stream
                                .read_exact(&mut body)
                                .map_err(|error| error.to_string())?;
                            raw.extend(&body);
                            let mut state = thread_state
                                .lock()
                                .map_err(|_| "KV observation lock poisoned")?;
                            let route = if target.starts_with("/kv/incr/rl:") {
                                "incr"
                            } else if target.starts_with("/kv/expire/rl:") {
                                "expire"
                            } else {
                                return Err("unexpected actual native KV request target".into());
                            };
                            let wire_index = state.wire.len();
                            state.wire.push(json!({"request":byte_value(&raw),"method":method,"target":target,
                                "all_wire_header_fields":headers,"body":byte_value(&body),"loopback_only":true,
                                "route":format!("kv-{route}"),"response":null,"response_body":null,
                                "actual_write_completed":false,"transport_refused":false}));
                            let authorization = headers
                                .iter()
                                .find(|(name, _)| name == "authorization")
                                .ok_or("actual native KV request missing Authorization")?
                                .1
                                .clone();
                            let request = fetch_request(
                                &format!("http://127.0.0.1:18081{target}"),
                                json!([["Authorization", authorization]]),
                                None,
                                false,
                            );
                            state.effects.push(
                                json!({"kind":format!("mock-kv-{route}-fetch"),"request":request}),
                            );
                            if state.mock[format!("{route}_throw")].as_bool() == Some(true) {
                                state.wire[wire_index]["transport_refused"] = json!(true);
                                let error = mock_error(
                                    &state.errors[route],
                                    if route == "incr" {
                                        "kv-increment"
                                    } else {
                                        "kv-expire"
                                    },
                                    if route == "incr" {
                                        "before-increment-await"
                                    } else {
                                        "after-increment-json-await"
                                    },
                                    Platform::Vercel,
                                )?;
                                state.effects.push(
                                    json!({"kind":format!("mock-kv-{route}-throw"),"error":error}),
                                );
                                return Ok(()); // Closing this bounded local sink is the transport refusal.
                            }
                            let result = if route == "incr" {
                                state.mock["incr_result"].clone()
                            } else {
                                json!(1)
                            };
                            let body = port::json_text(&json!({"result":result}));
                            state.responses.push(json!({"route":format!("kv-{route}"),"status":200,
                                "body_used":null,"body_locked":null,
                                "counterpart_missing":"native Runtime KV response lifecycle is opaque"}));
                            let response = format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            );
                            state.wire[wire_index]["response"] = byte_value(response.as_bytes());
                            state.wire[wire_index]["response_body"] = byte_value(body.as_bytes());
                            drop(state);
                            stream
                                .write_all(response.as_bytes())
                                .map_err(|error| error.to_string())?;
                            thread_state
                                .lock()
                                .map_err(|_| "KV write-completion lock poisoned")?
                                .wire[wire_index]["actual_write_completed"] = json!(true);
                            Ok(())
                        })();
                        if let Err(error) = result
                            && let Ok(mut state) = thread_state.lock()
                        {
                            state.failures.push(error);
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                    Err(error) => {
                        if let Ok(mut state) = thread_state.lock() {
                            state.failures.push(error.to_string());
                        }
                        break;
                    }
                }
            }
        });
        Ok(Self {
            state,
            stopped,
            thread: Some(thread),
        })
    }

    fn prepare(&self, step: &Value) -> ProbeResult<()> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| "KV observation lock poisoned")?;
        state.mock = required(required(step, "mock")?, "kv")?.clone();
        state.errors = required(required(step, "mock_abi")?, "kv_errors")?.clone();
        state.effects.clear();
        state.wire.clear();
        state.responses.clear();
        state.failures.clear();
        Ok(())
    }
}

impl Drop for KvSink {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn output_answer(answer: Answer) -> Value {
    let body = answer.body.into_bytes();
    json!({"status":answer.status,"raw_headers":answer.headers,
        "body":byte_value(&body),"body_chunks":if answer.status == 204 {vec![]} else {vec![byte_value(&body)]},
        "has_body":answer.status != 204,"source":"production Answer"})
}

fn emit(events: Vec<Value>, chunks: &mut Vec<Vec<u8>>) {
    chunks.extend(
        events
            .into_iter()
            .map(|event| port::sse(event).into_bytes()),
    );
}

async fn mock_stream(
    config: &Config,
    step: &Value,
    generation: port::Generation,
    effects: &mut Vec<Value>,
    responses: &mut Vec<Value>,
    timers: &mut Vec<Value>,
) -> ProbeResult<Value> {
    let (target, payload) = port::generation_payload(config, &generation)?;
    let request_body = port::json_text(&payload).into_bytes();
    let mut request = fetch_request(
        &target,
        json!([
            ["Content-Type", "application/json"],
            ["x-api-key", config.resolved_key()],
            ["anthropic-version", "2023-06-01"]
        ]),
        Some(&request_body),
        true,
    );
    let mut deadline = ApiDeadline::new(config.platform, false, None);
    request["actual_production_timer_index"] = json!(timers.len());
    effects.push(json!({"kind":"mock-api-fetch","request":request}));
    deadline
        .wait("headers", std::future::ready(()))
        .await
        .map_err(|port::ApiDeadlineExpired| {
            "production callback deadline expired before local mock headers"
        })?;
    let reply = required(required(step, "mock")?, "api")?;
    let abi = required(step, "mock_abi")?;
    let kind = text(reply, "kind")?;
    let mut parser = StreamParser::new(config.platform, false);
    let mut chunks = Vec::new();
    let mut read_index = 0;
    let mut has_reader = false;
    if kind == "throw" {
        effects.push(
            json!({"kind":"mock-api-throw","error":mock_error(required(abi,"api_error")?,"api-fetch",
                if config.platform==Platform::Vercel {"background-after-rate-await"} else {"background-before-root-await"},config.platform)?,
            "simulated_transport_error":true}),
        );
        emit(
            parser.failure(port::upstream_failure(config, "connect")),
            &mut chunks,
        );
    } else {
        let status = reply["status"].as_u64().ok_or("missing mock HTTP status")?;
        let has_body = kind != "no-body";
        effects.push(
            json!({"kind":"mock-api-response","status":status,"status_text":"",
            "raw_headers":required(abi,"response_headers")?.clone(),"has_body":has_body}),
        );
        if !(200..300).contains(&status) {
            emit(
                parser.failure(port::upstream_failure(config, "status")),
                &mut chunks,
            );
        } else if !has_body {
            emit(
                parser.failure(port::upstream_failure(config, "connect")),
                &mut chunks,
            );
        } else if kind == "sse" {
            has_reader = true;
            let source_chunks = reply["chunks"]
                .as_array()
                .ok_or("missing mock stream chunks")?;
            let mut decoder = UTF_8.new_decoder_with_bom_removal();
            loop {
                deadline
                    .wait("body-read", std::future::ready(()))
                    .await
                    .map_err(|port::ApiDeadlineExpired| {
                        "production callback deadline expired during local mock read"
                    })?;
                effects.push(json!({"kind":"mock-api-stream-pull","next_chunk":read_index}));
                if reply["read_error_after"].as_u64() == Some(read_index as u64) {
                    effects.push(json!({"kind":"mock-api-stream-error",
                        "error":mock_error(required(abi,"read_error")?,"api-stream-read",
                            if read_index==0 {"first-pull"} else {"pull-after-chunk"},config.platform)?,"delivered_chunks":read_index}));
                    emit(
                        parser.failure(port::upstream_failure(config, "stream")),
                        &mut chunks,
                    );
                    break;
                }
                if read_index == source_chunks.len() {
                    effects
                        .push(json!({"kind":"mock-api-stream-end","delivered_chunks":read_index}));
                    emit(parser.push(&decode(&mut decoder, &[], true)?), &mut chunks);
                    let settled_during_final_decode = parser.settled;
                    emit(parser.finish(), &mut chunks);
                    if settled_during_final_decode {
                        effects.push(json!({"kind":"mock-api-stream-cancel","reason":{"name":"undefined","value":null},
                            "delivered_chunks":read_index}));
                    }
                    break;
                }
                let raw = raw_bytes(&source_chunks[read_index])?;
                effects.push(json!({"kind":"mock-api-stream-chunk","index":read_index,"bytes":byte_value(&raw)}));
                read_index += 1;
                emit(
                    parser.push(&decode(&mut decoder, &raw, false)?),
                    &mut chunks,
                );
                if parser.settled {
                    effects.push(json!({"kind":"mock-api-stream-cancel","reason":{"name":"undefined","value":null},
                        "delivered_chunks":read_index}));
                    break;
                }
            }
        } else {
            return Err("successful mock HTTP response has no supported stream ABI".into());
        }
        responses.push(json!({"route":"api","status":status,"body_used":has_reader,
            "body_locked":if has_body {Some(has_reader)} else {None}}));
    }
    timers.push(deadline.observation());
    let body = chunks.concat();
    Ok(
        json!({"status":200,"raw_headers":generation.headers,"body":byte_value(&body),
        "body_chunks":chunks.iter().map(|chunk|byte_value(chunk)).collect::<Vec<_>>(),
        "has_body":true,"source":"production Prepared::Generate and StreamParser",
        "parser_state":{"settled":parser.settled,"saw_content":parser.saw_content,"buffer":parser.buffer}}),
    )
}

async fn run_inner(value: Value) -> ProbeResult<Value> {
    if text(&value, "protocol")? != "krds/native-callback-probe@1" {
        return Err("unsupported native callback probe protocol".into());
    }
    let handler = text(&value, "handler")?;
    let platform = match handler {
        "vercel" => Platform::Vercel,
        "cloudflare" => Platform::Cloudflare,
        _ => return Err("probe requires an exact edge callback identity".into()),
    };
    let host = required(&value, "host")?;
    let bom_count = required(host, "request_json_bom_count")?
        .as_u64()
        .ok_or("missing host JSON BOM count")?;
    if !matches!(bom_count, 1 | 2) || host["provider_dispatch"] != false {
        return Err(
            "probe requires explicit one/two-BOM host metadata and direct callbacks".into(),
        );
    }
    let steps = required(&value, "steps")?
        .as_array()
        .ok_or("probe steps must be an array")?;
    if steps.is_empty() {
        return Err("probe must contain a callback step".into());
    }
    let env = required(&steps[0], "service_env")?;
    if steps
        .iter()
        .any(|step| step.get("service_env") != Some(env))
    {
        return Err(
            "native callback probe requires stable explicit environment within one scenario".into(),
        );
    }
    let config = config(platform, env)?;
    let mut limiter = RateLimiter::default();
    let mut now = required(&value, "initial_clock_ms")?
        .as_f64()
        .ok_or("missing explicit host clock")?;
    if !now.is_finite() {
        return Err("host clock must be finite".into());
    }
    let clock = Arc::new(AtomicU64::new(now.to_bits()));
    let kv_lifecycle = Arc::new(Mutex::new(Vec::<Value>::new()));
    let uses_kv =
        platform == Platform::Vercel && !config.kv_url.is_empty() && !config.kv_token.is_empty();
    let kv_sink = if uses_kv {
        Some(KvSink::new(&config)?)
    } else {
        None
    };
    let kv_runtime = if uses_kv {
        let observed_clock = Arc::clone(&clock);
        let observed_lifecycle = Arc::clone(&kv_lifecycle);
        Some(
            Runtime::with_clock(
                config.clone(),
                Arc::new(move || f64::from_bits(observed_clock.load(Ordering::SeqCst))),
            )?
            .with_observer(Arc::new(move |event| {
                observed_lifecycle
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .push(event);
            })),
        )
    } else {
        None
    };
    let mut observations = Vec::new();
    for (index, step) in steps.iter().enumerate() {
        now += required(step, "advance_fixed_clock_ms")?
            .as_f64()
            .ok_or("missing explicit clock step")?;
        if !now.is_finite() {
            return Err("host clock overflow".into());
        }
        clock.store(now.to_bits(), Ordering::SeqCst);
        let request = required(step, "request")?;
        let mut description = json!({"method":text(request,"method")?,"path":"/api/generate",
            "headers":required(request,"effective_headers")?.clone()});
        let mut effects = Vec::new();
        let mut wire = Vec::new();
        let mut mock_responses = Vec::new();
        let mut timers = Vec::new();
        let mut observed_kv_lifecycle = Vec::new();
        let head = if let (Some(runtime), Some(sink)) = (&kv_runtime, &kv_sink) {
            sink.prepare(step)?;
            kv_lifecycle
                .lock()
                .map_err(|_| "native KV lifecycle lock poisoned")?
                .clear();
            let actual = runtime.begin(&description).await;
            observed_kv_lifecycle = kv_lifecycle
                .lock()
                .map_err(|_| "native KV lifecycle lock poisoned")?
                .clone();
            for attempt in 0..1000 {
                let completed = {
                    let state = sink
                        .state
                        .lock()
                        .map_err(|_| "KV write-completion observation lock poisoned")?;
                    if !state.failures.is_empty() {
                        return Err(format!("native KV sink refused: {:?}", state.failures));
                    }
                    state.wire.iter().all(|wire| {
                        wire["transport_refused"] == true || wire["actual_write_completed"] == true
                    })
                };
                if completed {
                    break;
                }
                if attempt == 999 {
                    return Err("actual local KV response write did not complete".into());
                }
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
            }
            let (kv_effects, kv_wire, kv_responses) = {
                let state = sink
                    .state
                    .lock()
                    .map_err(|_| "KV observation lock poisoned")?;
                if !state.failures.is_empty() {
                    return Err(format!("native KV sink refused: {:?}", state.failures));
                }
                (
                    state.effects.clone(),
                    state.wire.clone(),
                    state.responses.clone(),
                )
            };
            effects.extend(kv_effects);
            wire.extend(kv_wire);
            mock_responses.extend(kv_responses);
            let declarations = observed_kv_lifecycle
                .iter()
                .filter(|event| event["kind"] == "kv-request-declared")
                .collect::<Vec<_>>();
            let fetches = effects
                .iter_mut()
                .filter(|effect| {
                    effect["kind"] == "mock-kv-incr-fetch"
                        || effect["kind"] == "mock-kv-expire-fetch"
                })
                .collect::<Vec<_>>();
            if declarations.len() != fetches.len() || declarations.len() != wire.len() {
                return Err(
                    "actual native KV logical declarations and physical requests differ".into(),
                );
            }
            for (declared, effect) in declarations.iter().zip(fetches) {
                let expected_kind = if declared["route"] == "kv-incr" {
                    "mock-kv-incr-fetch"
                } else {
                    "mock-kv-expire-fetch"
                };
                if effect["kind"] != expected_kind {
                    return Err(
                        "actual native KV declaration order differs from physical request order"
                            .into(),
                    );
                }
                effect["request"]["literal_target"] = declared["url"].clone();
                effect["request"]["original_header_fields"] = declared["header_fields"].clone();
                effect["actual_native_request_id"] = declared["request_id"].clone();
            }
            for response in &mut mock_responses {
                let route = response["route"].clone();
                let received = observed_kv_lifecycle
                    .iter()
                    .filter(|event| {
                        event["route"] == route && event["kind"] == "kv-response-received"
                    })
                    .collect::<Vec<_>>();
                if received.len() != 1 || received[0]["status"] != response["status"] {
                    return Err(
                        "actual native KV response headers counterpart is missing or ambiguous"
                            .into(),
                    );
                }
                let readers = observed_kv_lifecycle
                    .iter()
                    .filter(|event| {
                        event["route"] == route && event["kind"] == "kv-body-read-completed"
                    })
                    .collect::<Vec<_>>();
                if readers.len() > 1 {
                    return Err("actual native KV response was consumed more than once".into());
                }
                let state = readers.first().copied().unwrap_or(received[0]);
                // Explicit Fetch compatibility state, tied to the actual
                // exclusive native read. Physical draining/ownership remain
                // in the separately retained lifecycle and raw-wire witnesses.
                response["body_used"] = state["body_used"].clone();
                response["body_locked"] = state["exclusive_body_reader"].clone();
                response["native_state_kind"] = json!(
                    "Fetch compatibility projection of witnessed exclusive native reader; not a JavaScript object property"
                );
                response
                    .as_object_mut()
                    .ok_or("KV response observation must be an object")?
                    .remove("counterpart_missing");
            }
            match actual {
                Ok(authorized) => {
                    let result =
                        port::prepare_head(&config, &description, &mut limiter, now, Some(true));
                    drop(authorized);
                    result
                }
                Err(HttpOutput::Answer(answer)) => {
                    let observed = port::prepare_head(
                        &config,
                        &description,
                        &mut limiter,
                        now,
                        if answer.status == 429 {
                            Some(false)
                        } else {
                            None
                        },
                    );
                    match &observed {
                        Err(other)
                            if other.status == answer.status
                                && other.headers == answer.headers
                                && other.body == answer.body => {}
                        _ => {
                            return Err(
                                "native Runtime and public prepare_head counterpart differ".into(),
                            );
                        }
                    }
                    observed
                }
                Err(_) => return Err("unexpected non-callback native Runtime output".into()),
            }
        } else {
            port::prepare_head(&config, &description, &mut limiter, now, None)
        };
        let mut body_used = false;
        let response = match head {
            Err(answer) => output_answer(answer),
            Ok(origin) => {
                let body = required(request, "body")?;
                let decoded = if body.is_null() {
                    String::new()
                } else {
                    body_used = true;
                    utf8(&raw_bytes(body)?)?
                };
                description["body"] = json!(decoded);
                description["bodyDecoded"] = json!(true);
                description["jsonBomCount"] = json!(bom_count);
                match port::prepare_body(&config, &description, &origin) {
                    Prepared::Answer(answer) => output_answer(answer),
                    Prepared::Generate(generation) => {
                        mock_stream(
                            &config,
                            step,
                            generation,
                            &mut effects,
                            &mut mock_responses,
                            &mut timers,
                        )
                        .await?
                    }
                }
            }
        };
        observations.push(json!({"step":index+1,"actual_callback":if platform==Platform::Vercel {"default"}
                else if description["method"]=="OPTIONS" {"onRequestOptions"} else {"onRequestPost"},
            "request":request,"fixed_clock_ms":now,"request_body_used_after":body_used,
            "response":response,"handler_error":null,"body_read_error":null,
            "ordered_local_mock_effects":effects,"mock_response_final_states":mock_responses,
            "actual_native_KV_loopback_wire":wire,
            "actual_native_KV_lifecycle":observed_kv_lifecycle,
            "actual_production_timers":timers,
            "declared_host_abort_timeout_ms":required(host,"abort_timeout_ms")?}));
    }
    Ok(
        json!({"schema":"krds/native-callback-probe-observation@1","id":required(&value,"id")?,
        "handler":handler,"host":host,"provider_dispatch":false,"external_network_performed":false,
        "native_KV_loopback_mock_used":uses_kv,"observations":observations,
        "public_production_functions":["Config","prepare_head","prepare_body","generation_payload","StreamParser",
            "shared::build_api_endpoint","Config::resolved_key","Runtime::begin for KV"],
        "native_policy_accepts_Vercel_production_origin":Config{platform:Platform::Native,..config}.accepts_origin("https://krds-ux-writing.vercel.app")}),
    )
}

/// Runs the private protocol on a fresh thread so callers already inside Tokio
/// can use the synchronous API without nesting or changing their runtime.
pub fn run(value: Value) -> Result<Value, String> {
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| error.to_string())?;
        runtime.block_on(run_inner(value))
    })
    .join()
    .map_err(|_| "native callback probe thread panicked".to_owned())?
}

#[cfg(test)]
mod socket_controls {
    use super::*;

    #[test]
    fn an_accepted_nonblocking_socket_waits_for_delayed_request_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let started = std::time::Instant::now();
        let (mut accepted, _) = loop {
            match listener.accept() {
                Ok(connection) => break connection,
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        && started.elapsed() < std::time::Duration::from_secs(2) =>
                {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
                Err(error) => panic!("bounded local connection was not accepted: {error}"),
            }
        };
        // Establish the exact refusal condition independently of OS inheritance.
        accepted.set_nonblocking(true).unwrap();
        let mut byte = [0];
        assert_eq!(
            accepted.read(&mut byte).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        bounded_blocking_stream(&accepted).unwrap();
        let sender = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(20));
            client.write_all(b"P").unwrap();
        });
        accepted.read_exact(&mut byte).unwrap();
        sender.join().unwrap();
        assert_eq!(byte, *b"P");
    }
}
