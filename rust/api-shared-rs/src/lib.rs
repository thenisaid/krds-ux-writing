//! JS bindings for `api/shared/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `buildApiEndpoint`.
#[napi(js_name = "buildApiEndpoint")]
pub fn build_api_endpoint(base_url: String) -> napi::Result<String> {
    run(move || {
        let base_url = crate::js::from_json(&base_url)?;
        let out = port::build_api_endpoint(base_url)?;
        crate::js::to_json(&out)
    })
}

/// `getAnthropicApiKey`.
#[napi(js_name = "getAnthropicApiKey")]
pub fn get_anthropic_api_key(base_url: String, api_key: String) -> napi::Result<String> {
    run(move || {
        let base_url = crate::js::from_json(&base_url)?;
        let api_key = crate::js::from_json(&api_key)?;
        let out = port::get_anthropic_api_key(base_url, api_key)?;
        crate::js::to_json(&out)
    })
}

/// `readOptionalStringField`.
#[napi(js_name = "readOptionalStringField")]
pub fn read_optional_string_field(
    body: String,
    key: String,
    max_length: String,
) -> napi::Result<String> {
    run(move || {
        let body = crate::js::from_json(&body)?;
        let key = crate::js::from_json(&key)?;
        let max_length = crate::js::from_json(&max_length)?;
        let out = port::read_optional_string_field(body, key, max_length)?;
        crate::js::to_json(&out)
    })
}

/// `buildUserMessage`.
#[napi(js_name = "buildUserMessage")]
pub fn build_user_message(input: String) -> napi::Result<String> {
    run(move || {
        let input = crate::js::from_json(&input)?;
        let out = port::build_user_message(input)?;
        crate::js::to_json(&out)
    })
}

/// `buildOntologyMessage`.
#[napi(js_name = "buildOntologyMessage")]
pub fn build_ontology_message(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = crate::js::from_json(&arg0)?;
        let out = port::build_ontology_message(arg0)?;
        crate::js::to_json(&out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output, len)));
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_BUILD_API_ENDPOINT_0: wire::Schema = wire::Schema::Dyn;
static S_BUILD_API_ENDPOINT_OUT: wire::Schema = wire::Schema::Dyn;

/// `buildApiEndpoint` over the binary wire.
#[napi(js_name = "buildApiEndpointWire")]
pub fn build_api_endpoint_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let base_url: serde_json::Value = wire::read_value(r, &S_BUILD_API_ENDPOINT_0)?;
        let out = &port::build_api_endpoint(base_url)?;
        wire::write_value(w, out, &S_BUILD_API_ENDPOINT_OUT)?;
        Ok(())
    })
}

static S_GET_ANTHROPIC_API_KEY_0: wire::Schema = wire::Schema::Dyn;
static S_GET_ANTHROPIC_API_KEY_1: wire::Schema = wire::Schema::Dyn;
static S_GET_ANTHROPIC_API_KEY_OUT: wire::Schema = wire::Schema::Dyn;

/// `getAnthropicApiKey` over the binary wire.
#[napi(js_name = "getAnthropicApiKeyWire")]
pub fn get_anthropic_api_key_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let base_url: serde_json::Value = wire::read_value(r, &S_GET_ANTHROPIC_API_KEY_0)?;
        let api_key: serde_json::Value = wire::read_value(r, &S_GET_ANTHROPIC_API_KEY_1)?;
        let out = &port::get_anthropic_api_key(base_url, api_key)?;
        wire::write_value(w, out, &S_GET_ANTHROPIC_API_KEY_OUT)?;
        Ok(())
    })
}

static S_READ_OPTIONAL_STRING_FIELD_0: wire::Schema = wire::Schema::Dyn;
static S_READ_OPTIONAL_STRING_FIELD_1: wire::Schema = wire::Schema::Dyn;
static S_READ_OPTIONAL_STRING_FIELD_2: wire::Schema = wire::Schema::Dyn;
static S_READ_OPTIONAL_STRING_FIELD_OUT: wire::Schema = wire::Schema::Dyn;

/// `readOptionalStringField` over the binary wire.
#[napi(js_name = "readOptionalStringFieldWire")]
pub fn read_optional_string_field_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = wire::read_value(r, &S_READ_OPTIONAL_STRING_FIELD_0)?;
        let key: serde_json::Value = wire::read_value(r, &S_READ_OPTIONAL_STRING_FIELD_1)?;
        let max_length: serde_json::Value = wire::read_value(r, &S_READ_OPTIONAL_STRING_FIELD_2)?;
        let out = &port::read_optional_string_field(body, key, max_length)?;
        wire::write_value(w, out, &S_READ_OPTIONAL_STRING_FIELD_OUT)?;
        Ok(())
    })
}

static S_BUILD_USER_MESSAGE_0: wire::Schema = wire::Schema::Dyn;
static S_BUILD_USER_MESSAGE_OUT: wire::Schema = wire::Schema::Dyn;

/// `buildUserMessage` over the binary wire.
#[napi(js_name = "buildUserMessageWire")]
pub fn build_user_message_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = wire::read_value(r, &S_BUILD_USER_MESSAGE_0)?;
        let out = &port::build_user_message(input)?;
        wire::write_value(w, out, &S_BUILD_USER_MESSAGE_OUT)?;
        Ok(())
    })
}

static S_BUILD_ONTOLOGY_MESSAGE_0: wire::Schema = wire::Schema::Dyn;
static S_BUILD_ONTOLOGY_MESSAGE_OUT: wire::Schema = wire::Schema::Dyn;

/// `buildOntologyMessage` over the binary wire.
#[napi(js_name = "buildOntologyMessageWire")]
pub fn build_ontology_message_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_BUILD_ONTOLOGY_MESSAGE_0)?;
        let out = &port::build_ontology_message(arg0)?;
        wire::write_value(w, out, &S_BUILD_ONTOLOGY_MESSAGE_OUT)?;
        Ok(())
    })
}
