//! Cloudflare's official Rust SDK connects the gated API to Fetch and streams.
#![forbid(unsafe_code)]
use encoding_rs::UTF_8;
use futures_channel::mpsc::{UnboundedSender, unbounded};
use futures_util::{
    StreamExt,
    future::{Either, select},
};
use krds_generation_core::port::{self, Config, Platform, Prepared, RateLimiter, StreamParser};
use serde_json::{Value, json};
use std::{cell::RefCell, time::Duration};
use worker::{
    Context, Delay, Env, Fetch, Headers, Method, Request, RequestInit, Response, ResponseBody,
    Result, event,
};

mod assets;

thread_local! {
    static LIMITER: RefCell<RateLimiter> = RefCell::new(RateLimiter::default());
}

fn setting(env: &Env, name: &str) -> String {
    env.secret(name)
        .map(|value| value.to_string())
        .or_else(|_| env.var(name).map(|value| value.to_string()))
        .unwrap_or_default()
}

fn config(env: &Env) -> Config {
    let mut config = Config::from_env(Platform::Cloudflare);
    config.api_key = setting(env, "ANTHROPIC_API_KEY");
    let base = setting(env, "ANTHROPIC_BASE_URL");
    if !base.is_empty() {
        config.api_base = base;
    }
    config.endpoint = port::shared::build_api_endpoint(json!(config.api_base))
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default();
    config.ollama_url.clear();
    config
}

fn response_headers(value: &Value) -> Result<Headers> {
    let headers = Headers::new();
    if let Some(value) = value.as_object() {
        for (name, value) in value {
            if let Some(value) = value.as_str() {
                headers.set(name, value)?;
            }
        }
    }
    assets::security_headers(&headers)?;
    Ok(headers)
}

#[event(fetch)]
pub async fn fetch(mut request: Request, env: Env, ctx: Context) -> Result<Response> {
    let path = request.path();
    let is_api = path == "/api/generate" || path == "/krds-ux-writing/api/generate";
    if !is_api || !matches!(request.method(), Method::Post | Method::Options) {
        return assets::serve(request, &env).await;
    }
    let mut headers = serde_json::Map::new();
    for (name, value) in request.headers().entries() {
        headers.insert(name, json!(value));
    }
    let mut description = json!({"method": request.method().to_string(), "path": path, "headers": headers, "bodyDecoded": true, "jsonBomCount": 1});
    let configuration = config(&env);
    let authorized = LIMITER.with(|limiter| {
        port::prepare_head(
            &configuration,
            &description,
            &mut limiter.borrow_mut(),
            js_sys::Date::now(),
            None,
        )
    });
    let prepared = match authorized {
        Err(answer) => Prepared::Answer(answer),
        Ok(origin) => {
            // Match the original: reject Origin/rate before awaiting Request.json.
            // workerd text consumes the one BOM its JSON decoder also consumes.
            description["body"] = json!(
                request
                    .text()
                    .await
                    .unwrap_or_else(|_| "invalid request body".into())
            );
            port::prepare_body(&configuration, &description, &origin)
        }
    };
    match prepared {
        Prepared::Answer(answer) => {
            let body = if answer.status == 204 {
                ResponseBody::Empty
            } else {
                ResponseBody::Body(answer.body.into_bytes())
            };
            Ok(Response::from_body(body)?
                .with_status(answer.status)
                .with_headers(response_headers(&answer.headers)?))
        }
        Prepared::Generate(generation) => {
            let headers = response_headers(&generation.headers)?;
            let (sender, receiver) = unbounded::<Result<Vec<u8>>>();
            ctx.wait_until(async move {
                pump(configuration, generation, sender).await;
            });
            Ok(Response::from_stream(receiver)?.with_headers(headers))
        }
    }
}

fn send(sender: &UnboundedSender<Result<Vec<u8>>>, event: Value) -> bool {
    sender
        .unbounded_send(Ok(port::sse(event).into_bytes()))
        .is_ok()
}

async fn pump(
    config: Config,
    generation: port::Generation,
    sender: UnboundedSender<Result<Vec<u8>>>,
) {
    let (url, payload) = match port::generation_payload(&config, &generation) {
        Ok(request) => request,
        Err(error) => {
            send(&sender, port::sse_error(&error));
            return;
        }
    };
    let headers = Headers::new();
    let built = (|| -> Result<Request> {
        headers.set("Content-Type", "application/json")?;
        headers.set("x-api-key", &config.resolved_key())?;
        headers.set("anthropic-version", "2023-06-01")?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(headers)
            .with_body(Some(port::json_text(&payload).into()));
        Request::new_with_init(&url, &init)
    })();
    let request = match built {
        Ok(request) => Fetch::Request(request),
        Err(_) => {
            send(
                &sender,
                port::sse_error(port::upstream_failure(&config, "connect")),
            );
            return;
        }
    };
    let controller = worker::AbortController::default();
    let signal = controller.signal();
    let started = js_sys::Date::now();
    let timeout = Delay::from(Duration::from_secs(30));
    let mut response = match select(
        Box::pin(request.send_with_signal(&signal)),
        Box::pin(timeout),
    )
    .await
    {
        Either::Left((Ok(response), _)) => response,
        Either::Left((Err(_), _)) => {
            send(
                &sender,
                port::sse_error(port::upstream_failure(&config, "connect")),
            );
            return;
        }
        Either::Right(_) => {
            controller.abort();
            send(
                &sender,
                port::sse_error(port::upstream_failure(&config, "timeout")),
            );
            return;
        }
    };
    if !(200..300).contains(&response.status_code()) {
        send(
            &sender,
            port::sse_error(port::upstream_failure(&config, "status")),
        );
        return;
    }
    let mut parser = StreamParser::new(Platform::Cloudflare, false);
    let mut decoder = UTF_8.new_decoder_with_bom_removal();
    let mut stream = match response.stream() {
        Ok(stream) => stream,
        Err(_) => {
            // The original obtains body.getReader() before entering its read
            // loop's catch. A null upstream body (204/205) is a connect error.
            send(
                &sender,
                port::sse_error(port::upstream_failure(&config, "connect")),
            );
            return;
        }
    };
    loop {
        let remaining = (30_000.0 - (js_sys::Date::now() - started)).max(0.0) as u64;
        let next = match select(
            Box::pin(stream.next()),
            Box::pin(Delay::from(Duration::from_millis(remaining))),
        )
        .await
        {
            Either::Left((next, _)) => next,
            Either::Right(_) => {
                controller.abort();
                // Abort after upstream headers enters the original reader
                // loop's catch, which uses the disconnected-stream message.
                for event in parser.failure(port::upstream_failure(&config, "stream")) {
                    send(&sender, event);
                }
                return;
            }
        };
        let last = next.is_none();
        let bytes = match next {
            Some(Ok(bytes)) => bytes,
            Some(Err(_)) => {
                for event in parser.failure(port::upstream_failure(&config, "stream")) {
                    send(&sender, event);
                }
                return;
            }
            None => Vec::new(),
        };
        let mut text = String::with_capacity(bytes.len() * 3 + 8);
        let _ = decoder.decode_to_string(&bytes, &mut text, last);
        for event in parser.push(&text) {
            if !send(&sender, event) {
                controller.abort();
                return;
            }
        }
        if last {
            for event in parser.finish() {
                send(&sender, event);
            }
            return;
        }
        if parser.settled {
            controller.abort();
            return;
        }
    }
}
