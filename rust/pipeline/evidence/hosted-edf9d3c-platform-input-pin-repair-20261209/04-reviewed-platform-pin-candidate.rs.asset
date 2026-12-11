//! Mandatory current-upstream requirements composed with the original platform gate.
use crate::{Result, files};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

const UPSTREAM: &str = "fd6490132f27a103f29da14e9f5c610231de6669";
const SOURCE_MANIFEST: &str = "90c6c328b42ce2723922dd90d920aa21786a25f4c38c570ed7134e7b54f6a696";
const BOOTSTRAP_MANIFEST: &str = "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0";
const PREFIX: &str = "upstream-fd64901-";
const ORIGINS: [&str; 6] = [
    "https://krds-ux-writing.vercel.app",
    "https://thenisaid.github.io",
    "http://localhost:3000",
    "http://127.0.0.1:3000",
    "http://localhost:8300",
    "http://127.0.0.1:8300",
];
const PRODUCTION_INPUTS: [&str; 13] = [
    "rust/generation-core/src/lib.rs",
    "rust/server-rs/src/port.rs",
    "rust/server-rs/src/shared.rs",
    "rust/server-rs/src/generation-data.json",
    "rust/server-rs/src/js.rs",
    "rust/http-host/src/lib.rs",
    "rust/http-host/src/port.rs",
    "rust/http-host/src/settings.rs",
    "rust/vercel/api/generate.rs",
    "rust/vercel/src/lib.rs",
    "rust/cloudflare/src/lib.rs",
    "rust/cloudflare/src/assets.rs",
    "rust/research/platform-runner/src/lib.rs",
];
const VERIFIERS: [&str; 5] = [
    "verify-vercel.mjs",
    "verify-cloudflare.mjs",
    "upstream-runtime-fixtures.mjs",
    "runtime-fixtures.mjs",
    "workerd-json-controls.mjs",
];
const SECURITY: [(&str, &str); 4] = [
    ("x-frame-options", "DENY"),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "strict-origin-when-cross-origin"),
    (
        "permissions-policy",
        "geolocation=(), microphone=(), camera=()",
    ),
];

fn observed(source: &Path, relative: &str) -> Result<Value> {
    let path = source.join(relative);
    let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(format!(
            "ordinary mandatory provider input required: {relative}"
        ));
    }
    let bytes = files::read(&path)?;
    Ok(json!({"bytes":bytes.len(),"sha256":files::hash(&bytes),"mode":files::mode(&path)?}))
}

fn same(actual: &Value, expected: &Value, context: &str) -> Result<()> {
    if actual != expected {
        return Err(format!(
            "mandatory provider correspondence differs: {context}"
        ));
    }
    Ok(())
}

fn approved_native_version(native: &Value) -> Result<()> {
    if native["bootstrap"]["sha256"] != BOOTSTRAP_MANIFEST
        || native["vercel"]["sha256"]
            != "38531a84249e653db4d3bb6d22c90af845685995015e9f10ee666b00ee4bcec3"
    {
        return Err("the approved native builder or sealed package input version differs".into());
    }
    Ok(())
}

fn sources(source: &Path, report: &Value) -> Result<()> {
    let before = &report["source_before"];
    same(
        before,
        &report["source_after"],
        "complete upstream source before/after",
    )?;
    if before["upstream"] != UPSTREAM || before["source_manifest_sha256"] != SOURCE_MANIFEST {
        return Err("actual immutable upstream source version is missing".into());
    }
    let raw = files::read(&source.join("rust/upstream-reference/fd64901/source-manifest.json"))?;
    if files::hash(&raw) != SOURCE_MANIFEST {
        return Err("immutable upstream source manifest changed".into());
    }
    let manifest: Value = serde_json::from_slice(&raw).map_err(|error| error.to_string())?;
    let originals = manifest["all_upstream_tracked_files"]
        .as_object()
        .ok_or("upstream file map missing")?;
    let bindings = before["bindings"]
        .as_object()
        .ok_or("executed upstream file map missing")?;
    if originals.len() != 232 || bindings.len() != originals.len() {
        return Err("every immutable upstream file must be bound to the provider execution".into());
    }
    for (relative, row) in originals {
        let expected = json!({"bytes":row["bytes"],"sha256":row["sha256"],"mode":row["mode"]});
        same(
            bindings
                .get(relative)
                .ok_or("an executed upstream source binding is missing")?,
            &expected,
            relative,
        )?;
        same(
            &observed(
                source,
                &format!("rust/upstream-reference/fd64901/source/{relative}"),
            )?,
            &expected,
            relative,
        )?;
    }
    let native = &report["native_before"];
    same(
        native,
        &report["native_after"],
        "complete native input before/after",
    )?;
    for (name, relative) in [
        ("package", "package.json"),
        ("vercel", "vercel.json"),
        (
            "bootstrap",
            "rust/default-build/bootstrap/bootstrap-manifest.json",
        ),
        ("local_reference_server", "tools/local-server.js"),
    ] {
        same(&native[name], &observed(source, relative)?, relative)?;
    }
    approved_native_version(native)?;
    let package: Value = serde_json::from_slice(&files::read(&source.join("package.json"))?)
        .map_err(|e| e.to_string())?;
    if package.get("main").is_some()
        || package["bin"] != json!({"krds-lint":"rust/build/npm-cli/krds-lint.exe"})
        || package["scripts"]["start:reference"] != "node tools/local-server.js"
    {
        return Err("native main/bin/reference entry requirements differ".into());
    }
    for directory in ["", "src"] {
        for name in ["app", "index", "server", "main"] {
            for extension in ["js", "cjs", "mjs", "ts", "cts", "mts"] {
                if fs::symlink_metadata(source.join(directory).join(format!("{name}.{extension}")))
                    .is_ok()
                {
                    return Err("native source exposes a zero-config backend candidate".into());
                }
            }
        }
    }
    for flag in [
        "no_backend_entry_candidate",
        "no_package_main",
        "native_bin_declared",
        "exact_existing_fixed_native_builder",
        "native_installation_remains_a_separate_required_gate",
    ] {
        if native[flag] != true {
            return Err(format!("native requirement omitted: {flag}"));
        }
    }
    for (name, paths) in [
        (
            "production_bindings",
            PRODUCTION_INPUTS
                .iter()
                .map(|p| (*p).to_owned())
                .collect::<Vec<_>>(),
        ),
        (
            "verification_bindings",
            VERIFIERS
                .iter()
                .map(|p| format!("rust/research/platform-runner/{p}"))
                .collect(),
        ),
    ] {
        if native[name]
            .as_object()
            .is_none_or(|map| map.len() != paths.len())
        {
            return Err(format!("complete native {name} required"));
        }
        for relative in paths {
            same(
                &native[name][&relative],
                &observed(source, &relative)?,
                &relative,
            )?;
        }
    }
    Ok(())
}

fn plan() -> BTreeMap<String, usize> {
    let mut result = BTreeMap::new();
    for origin in 1..=6 {
        for kind in [
            "success",
            "preflight",
            "malformed-json",
            "validation",
            "rate-limit",
        ] {
            result.insert(
                format!("{PREFIX}origin-{origin}-{kind}"),
                if kind == "rate-limit" { 7 } else { 1 },
            );
        }
    }
    for kind in [
        "unconfigured-service",
        "upstream-http-error",
        "fetch-error",
        "empty-stream",
        "null-stream-event",
        "stream-error",
    ] {
        result.insert(format!("{PREFIX}production-{kind}"), 1);
    }
    for denied in 0..8 {
        for kind in ["post", "preflight", "malformed-before-parse"] {
            result.insert(format!("{PREFIX}denied-{denied}-{kind}"), 1);
        }
    }
    for method in ["GET", "HEAD", "PUT", "PATCH", "DELETE"] {
        for origin in 0..2 {
            result.insert(format!("{PREFIX}method-{method}-origin-{origin}"), 1);
        }
    }
    result
}

fn body(response: &Value) -> Result<Vec<u8>> {
    let encoded = response["body_base64"]
        .as_str()
        .ok_or("actual response byte input missing")?;
    let raw = STANDARD
        .decode(encoded)
        .map_err(|error| error.to_string())?;
    if STANDARD.encode(&raw) != encoded
        || response["bytes"].as_u64() != Some(raw.len() as u64)
        || response["sha256"].as_str() != Some(&files::hash(&raw))
        || response["body"].as_str().map(str::as_bytes) != Some(raw.as_slice())
    {
        return Err("actual provider response bytes/hash/text differ".into());
    }
    Ok(raw)
}

fn responses(case: &Value) -> Result<()> {
    let count = case["requests"]
        .as_u64()
        .ok_or("mandatory request count missing")? as usize;
    let expected = case["detail"]["expected"]
        .as_array()
        .ok_or("actual original provider responses missing")?;
    let actual = case["detail"]["actual"]
        .as_array()
        .ok_or("actual native provider responses missing")?;
    let summary = case["responses"]
        .as_array()
        .ok_or("native response summary missing")?;
    if expected.len() != count || actual.len() != count || summary.len() != count {
        return Err("a mandatory provider request/response counterpart is missing".into());
    }
    for index in 0..count {
        let (original, native) = (&expected[index], &actual[index]);
        same(
            &original["status"],
            &native["status"],
            "actual response status",
        )?;
        if body(original)? != body(native)? {
            return Err("actual upstream/native response body bytes differ".into());
        }
        for key in ["status", "bytes", "sha256", "headers"] {
            same(
                &summary[index][key],
                &native[key],
                "native response summary",
            )?;
        }
        let original_headers = original["headers"]
            .as_object()
            .ok_or("original response headers missing")?;
        let native_headers = native["headers"]
            .as_object()
            .ok_or("native response headers missing")?;
        for (name, value) in original_headers {
            if ![
                "date",
                "connection",
                "keep-alive",
                "content-length",
                "transfer-encoding",
            ]
            .contains(&name.as_str())
            {
                same(&native["headers"][name], value, name)?;
            }
        }
        for name in original_headers.keys().chain(native_headers.keys()) {
            if name.starts_with("access-control-") {
                same(
                    &original["headers"][name],
                    &native["headers"][name],
                    "CORS presence and exact bytes",
                )?;
            }
        }
    }
    let original_effects = case["detail"]["originalEffects"]
        .as_array()
        .ok_or("original effects missing")?;
    let native_effects = case["detail"]["actualEffects"]
        .as_array()
        .ok_or("native effects missing")?;
    if original_effects.len() != native_effects.len() {
        return Err("actual outbound effect count differs".into());
    }
    for (original, native) in original_effects.iter().zip(native_effects) {
        for key in ["path", "method", "body"] {
            same(&original[key], &native[key], "actual outbound effect bytes")?;
        }
        for key in [
            "content-type",
            "x-api-key",
            "anthropic-version",
            "authorization",
        ] {
            same(
                &original["headers"][key],
                &native["headers"][key],
                "actual source-controlled outbound header bytes",
            )?;
        }
    }
    Ok(())
}

fn cases(report: &Value, platform: &str) -> Result<()> {
    let expected = plan();
    let records = report["upstream_cases"]
        .as_array()
        .ok_or("mandatory current-upstream provider cases missing")?;
    let upstream = &report["upstream"];
    if records.len() != expected.len()
        || upstream["planned_fixtures"] != expected.len()
        || upstream["planned_requests"] != 106
        || upstream["production_network_calls"] != 0
        || upstream["direct_callback_oracle_is_separate"] != true
    {
        return Err("complete separate upstream provider execution required".into());
    }
    let ids = upstream["planned_ids"]
        .as_array()
        .ok_or("mandatory provider plan IDs missing")?;
    let mut planned = BTreeMap::new();
    for id in ids {
        let id = id.as_str().ok_or("invalid provider plan ID")?;
        if planned
            .insert(
                id.to_owned(),
                *expected.get(id).ok_or("unexpected provider plan ID")?,
            )
            .is_some()
        {
            return Err("duplicate mandatory provider plan ID".into());
        }
    }
    same(
        &json!(planned),
        &json!(expected),
        "complete mandatory provider plan",
    )?;
    let mut executed = BTreeMap::new();
    for case in records {
        let id = case["id"]
            .as_str()
            .ok_or("mandatory provider case ID missing")?;
        let count = *expected
            .get(id)
            .ok_or("unexpected mandatory provider case")?;
        if case["upstream"] != UPSTREAM
            || case["all_channels_exact"] != true
            || case["requests"] != count
            || executed.insert(id.to_owned(), count).is_some()
        {
            return Err("incomplete, duplicate or failed mandatory provider case".into());
        }
        let input = &case["input"];
        if !input.is_object()
            || case["input_sha256"].as_str()
                != Some(&files::hash(
                    &serde_json::to_vec(input).map_err(|e| e.to_string())?,
                ))
        {
            return Err("actual mandatory provider input identity differs".into());
        }
        let requests = input
            .get("requests")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_else(|| vec![input["request"].clone()]);
        if requests.len() != count {
            return Err("literal mandatory provider request count differs".into());
        }
        let suffix = id
            .strip_prefix(PREFIX)
            .ok_or("wrong provider version prefix")?;
        if let Some(origin) = suffix.strip_prefix("origin-") {
            let index = origin
                .split('-')
                .next()
                .ok_or("origin index missing")?
                .parse::<usize>()
                .map_err(|e| e.to_string())?;
            let expected_origin = ORIGINS
                .get(index.checked_sub(1).ok_or("origin index zero")?)
                .ok_or("origin index outside the reviewed policy")?;
            if requests
                .iter()
                .any(|request| request["headers"]["Origin"] != *expected_origin)
            {
                return Err("one of the six actual allowed Origin inputs is missing".into());
            }
        }
        if suffix.starts_with("production-")
            && requests
                .iter()
                .any(|request| request["headers"]["Origin"] != ORIGINS[0])
        {
            return Err("production Origin error/stream input is missing".into());
        }
        if let Some(denied) = suffix.strip_prefix("denied-") {
            let index = denied
                .split('-')
                .next()
                .ok_or("denied index missing")?
                .parse::<usize>()
                .map_err(|e| e.to_string())?;
            let origins = [
                Some("https://evil.example"),
                Some("https://krds-ux-writing.vercel.app/"),
                Some("https://krds-ux-writing.vercel.app.evil.example"),
                Some("http://krds-ux-writing.vercel.app"),
                Some("http://192.0.2.20:3000"),
                Some("null"),
                Some(""),
                None,
            ];
            let expected_origin = origins
                .get(index)
                .ok_or("denied index outside the reviewed policy")?;
            if requests.iter().any(|request| {
                request["headers"].get("Origin").and_then(Value::as_str) != *expected_origin
            }) {
                return Err("a denied or missing Origin input is omitted".into());
            }
        }
        let expected_method = if let Some(method) = suffix.strip_prefix("method-") {
            method.split('-').next().ok_or("method missing")?
        } else if suffix.ends_with("preflight") {
            "OPTIONS"
        } else {
            "POST"
        };
        if requests
            .iter()
            .any(|request| request["method"].as_str().unwrap_or("POST") != expected_method)
        {
            return Err("mandatory provider method-ordering input differs".into());
        }
        if platform == "cloudflare"
            && suffix.starts_with("method-")
            && case["wrong_method_expectation"]
                != "actual Pages dispatch to ASSETS; separate from direct callback observations"
        {
            return Err("direct callback wrong-method data cannot qualify Pages dispatch".into());
        }
        responses(case)?;
    }
    same(
        &json!(executed),
        &json!(expected),
        "complete actual provider execution",
    )
}

fn security(headers: &Value) -> Result<()> {
    for (name, expected) in SECURITY {
        if headers[name] != expected {
            return Err(format!(
                "mandatory path security header missing or changed: {name}"
            ));
        }
    }
    Ok(())
}

fn paths(value: &Value) -> Result<usize> {
    let inventory = &value["manifest_inventory"];
    let encoded = inventory["manifest_raw_base64"]
        .as_str()
        .ok_or("actual complete static manifest bytes missing")?;
    let raw = STANDARD.decode(encoded).map_err(|e| e.to_string())?;
    if STANDARD.encode(&raw) != encoded
        || inventory["manifest_sha256"].as_str() != Some(&files::hash(&raw))
    {
        return Err("actual static manifest bytes/hash differ".into());
    }
    let manifest: Value = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    if manifest["schema"] != "krds/rust-assets@1"
        || manifest["original_runtime_fallbacks"] != 0
        || manifest["authored_product_javascript"] != 0
    {
        return Err("manifest-verified Rust-only site required".into());
    }
    let assets = manifest["assets"]
        .as_array()
        .ok_or("complete asset inventory missing")?;
    let observed_assets = inventory["assets"]
        .as_array()
        .ok_or("actual asset inventory missing")?;
    if assets.is_empty() || observed_assets.len() != assets.len() {
        return Err("complete actual asset inventory required".into());
    }
    let mut expected = BTreeMap::new();
    expected.insert(
        "rust-assets.json".to_owned(),
        (raw.len() as u64, files::hash(&raw)),
    );
    for asset in assets {
        let path = asset["path"].as_str().ok_or("asset path missing")?;
        if !files::safe_relative(Path::new(path)) || expected.contains_key(path) {
            return Err("duplicate or unsafe static manifest asset".into());
        }
        let bytes = asset["bytes"].as_u64().ok_or("asset bytes missing")?;
        let hash = asset["sha256"].as_str().ok_or("asset hash missing")?;
        let matches = observed_assets
            .iter()
            .filter(|row| row["path"] == path)
            .collect::<Vec<_>>();
        if matches.len() != 1
            || matches[0]["bytes"] != bytes
            || matches[0]["sha256"] != hash
            || matches[0]["mode"].as_u64().is_none()
        {
            return Err("actual static asset identity/mode differs".into());
        }
        expected.insert(path.into(), (bytes, hash.into()));
    }
    let routes = value["manifest_routes"]
        .as_array()
        .ok_or("complete actual asset routes missing")?;
    if routes.len() != expected.len() * 2
        || inventory["planned_routes"] != routes.len()
        || inventory["routes_per_asset"] != 2
    {
        return Err("every actual asset requires root and prefixed GET/HEAD responses".into());
    }
    let mut seen = BTreeMap::new();
    for row in routes {
        let asset = row["asset"].as_str().ok_or("actual route asset missing")?;
        let (bytes, hash) = expected
            .get(asset)
            .ok_or("actual route asset outside manifest")?;
        let path = row["path"].as_str().ok_or("actual route path missing")?;
        if ![format!("/{asset}"), format!("/krds-ux-writing/{asset}")].contains(&path.to_owned())
            || row["status"] != 200
            || row["head_status"] != 200
            || row["head_body_bytes"] != 0
            || row["bytes"] != *bytes
            || row["sha256"] != *hash
            || seen.insert(path.to_owned(), ()).is_some()
        {
            return Err("actual full-path asset or HEAD response differs".into());
        }
        security(&row["headers"])?;
        security(&row["head_headers"])?;
        if asset.ends_with(".wasm")
            && (row["headers"]["content-type"] != "application/wasm"
                || row["head_headers"]["content-type"] != "application/wasm")
        {
            return Err("actual WebAssembly route MIME differs".into());
        }
    }
    let rewrites = value["rewrite_routes"]
        .as_array()
        .ok_or("actual generator rewrite responses missing")?;
    if rewrites.len() != 4 {
        return Err("all actual root/prefixed generator GET and HEAD rewrites are required".into());
    }
    let generator = expected
        .get("generator/index.html")
        .ok_or("generator asset absent from manifest")?;
    let mut seen_rewrites = BTreeMap::new();
    for row in rewrites {
        let path = row["path"].as_str().ok_or("rewrite path missing")?;
        if ![
            "/generator",
            "/generator/",
            "/krds-ux-writing/generator",
            "/krds-ux-writing/generator/",
        ]
        .contains(&path)
            || row["asset"] != "generator/index.html"
            || row["status"] != 200
            || row["head_status"] != 200
            || row["head_body_bytes"] != 0
            || row["bytes"] != generator.0
            || row["sha256"] != generator.1
            || seen_rewrites.insert(path, ()).is_some()
        {
            return Err("actual generator rewrite status/body/path differs".into());
        }
        security(&row["headers"])?;
        security(&row["head_headers"])?;
    }
    Ok(routes.len())
}

pub fn qualify(source: &Path, value: &Value, platform: &str) -> Result<Value> {
    cases(value, platform)?;
    sources(source, &value["upstream"])?;
    if platform == "cloudflare" {
        let host = &value["workerd_json_controls"];
        let observations = host["observations"]
            .as_array()
            .ok_or("actual workerd JSON host controls are missing")?;
        if host["schema"] != "krds/independent-actual-workerd-json-bom-controls@1"
            || host["passed"] != true
            || host["request_json_total_BOM_consumption"] != 1
            || observations.len() != 3
            || observations.iter().enumerate().any(|(count, observation)| {
                observation["bom_count"] != count
                    || observation["passed"] != true
                    || observation["actual"]["parsed"]["passed"] != (count <= 1)
            })
        {
            return Err(
                "actual workerd must independently retain its one-BOM JSON behavior".into(),
            );
        }
    }
    let routes = paths(value)?;
    Ok(
        json!({"upstream":UPSTREAM,"passed":true,"fixtures":70,"requests":106,
        "manifest_routes":routes,"source_and_verifier_inputs_unchanged":true,
        "direct_callback_oracle_requires_separate_complete_qualification":true,
        "native_installation_requires_separate_complete_qualification":true}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reviewed_bootstrap_version_is_exact_and_refuses_previous_or_changed_inputs() {
        let bootstrap = files::hash(include_bytes!(
            "../../default-build/bootstrap/bootstrap-manifest.json"
        ));
        assert_eq!(
            bootstrap,
            "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec0"
        );
        let native = json!({"bootstrap":{"sha256":bootstrap},
            "vercel":{"sha256":files::hash(include_bytes!("../../../vercel.json"))}});
        assert!(approved_native_version(&native).is_ok());
        for rejected in [
            "3e7bc92314724778c9587aa209d8beaf9d5aacb7d9994ec7fe547d707324beae",
            "7e727f17249d73fd018ef4e790844951816f0e751ef371d76813f0dc6297dec1",
        ] {
            let mut changed = native.clone();
            changed["bootstrap"]["sha256"] = json!(rejected);
            assert_eq!(
                approved_native_version(&changed),
                Err("the approved native builder or sealed package input version differs".into())
            );
        }
        let mut changed = native;
        changed["vercel"]["sha256"] =
            json!("38531a84249e653db4d3bb6d22c90af845685995015e9f10ee666b00ee4bcec4");
        assert!(approved_native_version(&changed).is_err());
        let selector = include_str!("../../research/platform-runner/upstream-runtime-fixtures.mjs");
        assert!(selector.contains(&format!(
            "const selectedBootstrapSha = '{BOOTSTRAP_MANIFEST}';"
        )));
    }

    #[test]
    fn original_platform_success_cannot_omit_current_upstream_execution() {
        let mut original = json!({"passed":true,"cases":vec![json!({"requests":1});253],
            "skipped":vec![json!({"reason":"original explicit skip"});24],"routes":vec![json!({});27]});
        original["cases"][0]["requests"] = json!(92);
        assert!(crate::platform::qualify(&original, "vercel").is_ok());
        assert!(crate::platform::qualify_current(Path::new("."), &original, "vercel").is_err());
    }

    #[test]
    fn complete_provider_plan_keeps_six_origins_denied_inputs_and_all_requests() {
        let expected = plan();
        assert_eq!(expected.len(), 70);
        assert_eq!(expected.values().sum::<usize>(), 106);
        for origin in 1..=6 {
            assert_eq!(expected[&format!("{PREFIX}origin-{origin}-rate-limit")], 7);
        }
        assert!(expected.contains_key(&format!("{PREFIX}denied-7-malformed-before-parse")));
        assert!(expected.contains_key(&format!("{PREFIX}method-HEAD-origin-1")));
    }

    #[test]
    fn provider_body_checks_exact_bytes_and_refuses_hash_or_text_substitution() {
        let raw = "한글 😀".as_bytes();
        let valid = json!({"body":"한글 😀","body_base64":STANDARD.encode(raw),"bytes":raw.len(),"sha256":files::hash(raw)});
        assert_eq!(body(&valid).unwrap(), raw);
        for field in ["body", "body_base64", "sha256", "bytes"] {
            let mut changed = valid.clone();
            changed[field] = json!("different");
            assert!(body(&changed).is_err(), "{field}");
        }
    }

    #[test]
    fn all_four_headers_are_required_for_get_and_head() {
        let complete = json!(
            SECURITY
                .into_iter()
                .map(|(name, value)| (name.to_owned(), json!(value)))
                .collect::<BTreeMap<_, _>>()
        );
        assert!(security(&complete).is_ok());
        for (name, _) in SECURITY {
            let mut missing = complete.clone();
            missing.as_object_mut().unwrap().remove(name);
            assert!(security(&missing).is_err());
        }
    }
}
