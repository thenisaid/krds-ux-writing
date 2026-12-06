mod http;
mod lint;

use crate::{Result, audit, manifest, process};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Deserialize)]
struct Fixture {
    request: http::Request,
    response: Expected,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Expected {
    status: u16,
    #[serde(default)]
    headers: BTreeMap<String, String>,
}
#[derive(Debug, Serialize)]
pub struct HttpCase {
    pub name: String,
    pub provenance: String,
    pub request: http::Request,
    pub expected: Expected,
    pub expected_body: process::Bytes,
    pub expected_effects: process::Bytes,
    pub observed: Option<http::Response>,
    pub observed_effects: Vec<http::Effect>,
    pub observed_tool_effects: process::Bytes,
    pub passed: bool,
    pub differences: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct ServerRun {
    pub phase: String,
    pub address: SocketAddr,
    pub environment: BTreeMap<String, String>,
    pub output: process::Output,
    pub termination: String,
}
#[derive(Debug, Serialize)]
pub struct LiveCheck {
    pub name: String,
    pub request: http::Request,
    pub response: Option<http::Response>,
    pub passed: bool,
    pub differences: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct ToolCheck {
    pub name: String,
    pub output: process::Output,
    pub passed: bool,
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub schema: String,
    pub passed: bool,
    pub complete: bool,
    pub release: String,
    pub manifest_sha256: String,
    pub audit: audit::Report,
    pub fixture_sha256: BTreeMap<String, String>,
    pub original_http_order: Vec<String>,
    pub http: Vec<HttpCase>,
    pub fresh_validation: Vec<HttpCase>,
    pub live: Vec<LiveCheck>,
    pub lint: Option<lint::Report>,
    pub maintenance: Vec<ToolCheck>,
    pub servers: Vec<ServerRun>,
    pub all_local_upstream_effects: Vec<http::Effect>,
    pub sink_errors: Vec<String>,
    pub release_files_unchanged: bool,
    pub limitations: Vec<String>,
    pub differences: Vec<String>,
}

struct Server {
    process: Option<process::Running>,
    address: SocketAddr,
    env: BTreeMap<String, String>,
    phase: String,
}
impl Server {
    fn start(
        release: &Path,
        scratch: &Path,
        sink: SocketAddr,
        preview: bool,
        phase: &str,
    ) -> Result<Self> {
        let reservation = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
        let address = reservation.local_addr().map_err(|e| e.to_string())?;
        let mut env = process::sanitized(scratch);
        env.extend([
            ("PORT".into(), address.port().to_string()),
            (
                "KRDS_ASSET_ROOT".into(),
                release.join("site").to_string_lossy().into_owned(),
            ),
            ("ANTHROPIC_API_KEY".into(), "recording-only".into()),
            ("ANTHROPIC_BASE_URL".into(), format!("http://{sink}")),
            ("OLLAMA_URL".into(), String::new()),
            ("ALLOW_LAN_ACCESS".into(), "false".into()),
            ("ALLOW_INSECURE_TLS".into(), "false".into()),
            ("KV_REST_API_URL".into(), String::new()),
            ("KV_REST_API_TOKEN".into(), String::new()),
        ]);
        let mut command = Command::new(release.join(if preview {
            "krds-preview"
        } else {
            "krds-server"
        }));
        command
            .current_dir(scratch)
            .env_clear()
            .envs(&env)
            .stdin(Stdio::null());
        drop(reservation);
        let mut running = process::Running::spawn(&mut command)?;
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if running.has_exited()? {
                let out = running.finish(Duration::from_secs(1), false)?;
                return Err(format!(
                    "{phase} server exited before listening: stdout {:?}; stderr {:?}",
                    out.stdout.utf8, out.stderr.utf8
                ));
            }
            if TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_ok() {
                break;
            }
            if Instant::now() > deadline {
                return Err(format!(
                    "{phase} native server did not listen at owned {address}"
                ));
            }
            thread::sleep(Duration::from_millis(20));
        }
        Ok(Self {
            process: Some(running),
            address,
            env,
            phase: phase.into(),
        })
    }
    fn finish(mut self) -> Result<ServerRun> {
        let output = self
            .process
            .take()
            .ok_or("server process missing")?
            .finish(Duration::from_secs(3), true)?;
        Ok(ServerRun { phase: self.phase.clone(), address: self.address, environment: self.env.clone(), output, termination: "Only this owned child is killed/reaped after observations; this teardown status is not an original process-exit comparison".into() })
    }
}

struct CaseInput {
    name: String,
    provenance: String,
    request: http::Request,
    expected: Expected,
    body: Vec<u8>,
    effects: Vec<u8>,
}
fn recorded_case(server: &Server, sink: &http::Sink, input: CaseInput) -> Result<HttpCase> {
    let CaseInput {
        name,
        provenance,
        request,
        expected,
        body,
        effects,
    } = input;
    let start = sink.observed()?.len();
    let mut result = HttpCase {
        name,
        provenance,
        request,
        expected,
        expected_body: process::Bytes::new(&body),
        expected_effects: process::Bytes::new(&effects),
        observed: None,
        observed_effects: Vec::new(),
        observed_tool_effects: process::Bytes::new(&[]),
        passed: false,
        differences: Vec::new(),
    };
    match http::request(server.address, &result.request) {
        Ok(response) => {
            if response.status != result.expected.status {
                result.differences.push(format!(
                    "status: expected {}, observed {}",
                    result.expected.status, response.status
                ));
            }
            for (name, value) in &result.expected.headers {
                if response.header(name) != Some(value) {
                    result.differences.push(format!(
                        "header {name}: expected {value:?}, observed {:?}",
                        response.header(name)
                    ));
                }
            }
            if response.body.base64 != result.expected_body.base64 {
                result.differences.push("response body bytes differ".into());
            }
            result.observed = Some(response);
        }
        Err(error) => result.differences.push(error),
    }
    let observed = sink.observed()?;
    result.observed_effects = observed[start..].to_owned();
    let projection = http::tool_effects(&result.observed_effects)?;
    if projection != effects {
        result.differences.push("outbound method/path/selected headers/body/order differ in the original tool effect format".into());
    }
    result.observed_tool_effects = process::Bytes::new(&projection);
    result.passed = result.differences.is_empty();
    Ok(result)
}

fn fixture_hash(
    fixtures: &Path,
    relative: &str,
    hashes: &mut BTreeMap<String, String>,
) -> Result<Vec<u8>> {
    if !manifest::safe_path(relative) {
        return Err("unsafe fixture input path".into());
    }
    let bytes = manifest::read(&fixtures.join(relative))?;
    hashes.insert(relative.into(), manifest::hash(&bytes));
    Ok(bytes)
}

fn live(server: &Server, release: &Path, path: &str) -> LiveCheck {
    let request = http::Request {
        method: "GET".into(),
        path: path.into(),
        headers: BTreeMap::new(),
        body: String::new(),
    };
    let mut check = LiveCheck {
        name: format!("native-site:{path}"),
        request,
        response: None,
        passed: false,
        differences: Vec::new(),
    };
    match http::request(server.address, &check.request) {
        Ok(response) => {
            if response.status != 200 {
                check
                    .differences
                    .push(format!("expected HTTP 200, observed {}", response.status));
            }
            let stripped = path.strip_prefix("/krds-ux-writing").unwrap_or(path);
            let relative = if stripped == "/" {
                "index.html"
            } else if stripped == "/generator" {
                "generator/index.html"
            } else {
                stripped.trim_start_matches('/')
            };
            match manifest::read(&release.join("site").join(relative)) {
                Ok(expected) => {
                    if response.body.base64 != process::Bytes::new(&expected).base64 {
                        check
                            .differences
                            .push(format!("response differs from packaged site/{relative}"));
                    }
                }
                Err(error) => check.differences.push(error),
            }
            if path.ends_with(".wasm")
                && response.header("content-type") != Some("application/wasm")
            {
                check.differences.push("WASM MIME type differs".into());
            }
            if let Some(csp) = response.header("content-security-policy")
                && csp
                    .split_whitespace()
                    .any(|part| part.trim_end_matches(';') == "'unsafe-eval'")
            {
                check
                    .differences
                    .push("HTTP CSP broadens eval permission".into());
            }
            check.response = Some(response);
        }
        Err(error) => check.differences.push(error),
    }
    check.passed = check.differences.is_empty();
    check
}

/// Reuse immutable source-function recordings for fresh validation, where the
/// HTTP41 process recording itself intentionally observes a saturated limiter.
fn fresh_cases(
    release: &Path,
    fixtures: &Path,
    scratch: &Path,
    sink: &http::Sink,
    report: &mut Report,
) -> Result<()> {
    let data = fixture_hash(
        fixtures,
        "server-rs/cases.jsonl",
        &mut report.fixture_sha256,
    )?;
    for (index, line) in std::str::from_utf8(&data)
        .map_err(|e| e.to_string())?
        .lines()
        .enumerate()
    {
        let record: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        let scenario = &record["args"][0];
        if scenario["kind"] != "http"
            || scenario.get("requests").is_some()
            || scenario.get("apiKey").is_some()
            || scenario.get("ollamaUrl").is_some()
        {
            continue;
        }
        let description = &scenario["request"];
        let Some(body) = description["body"].as_str() else {
            continue;
        };
        let Some(expected_responses) = record["ok"]["responses"]
            .as_array()
            .filter(|a| a.len() == 1)
        else {
            continue;
        };
        let response = &expected_responses[0];
        if response["status"] != 400
            || record["ok"]["effects"]
                .as_array()
                .is_none_or(|a| !a.is_empty())
        {
            continue;
        }
        // Only default native handler requests. Other source facades model
        // arbitrary JavaScript values that are not literal HTTP wire bytes.
        if description.get("method").is_some()
            || description.get("url").is_some()
            || description.get("path").is_some()
            || description.get("headers").is_some()
            || description.get("socket").is_some()
        {
            continue;
        }
        let expected = Expected {
            status: 400,
            headers: response["headers"]
                .as_object()
                .ok_or("fresh recorded headers missing")?
                .iter()
                .map(|(k, v)| {
                    Ok((
                        k.clone(),
                        v.as_str().ok_or("fresh header must be string")?.into(),
                    ))
                })
                .collect::<Result<_>>()?,
        };
        let expected_body = response["body"]
            .as_str()
            .ok_or("fresh recorded body missing")?
            .as_bytes()
            .to_owned();
        let name = format!("native-record-line-{}", index + 1);
        let server = Server::start(release, scratch, sink.address, false, &name)?;
        let request = http::Request {
            method: "POST".into(),
            path: "/api/generate".into(),
            headers: BTreeMap::from([("Origin".into(), "http://localhost:8300".into())]),
            body: body.into(),
        };
        report.fresh_validation.push(recorded_case(&server, sink, CaseInput { name, provenance: format!("server-rs/cases.jsonl:{}; literal body, native facade default POST /api/generate and Origin http://localhost:8300", index + 1), request, expected, body: expected_body, effects: Vec::new() })?);
        report.servers.push(server.finish()?);
    }
    if report.fresh_validation.is_empty() {
        report
            .differences
            .push("no literal source-recorded fresh validation cases were exercised".into());
    }
    Ok(())
}

pub fn run(
    release: &Path,
    fixtures: &Path,
    expected_manifest_sha256: Option<&str>,
) -> Result<Report> {
    if fs::symlink_metadata(release)
        .map_err(|e| e.to_string())?
        .is_symlink()
    {
        return Err("release root is a symlink".into());
    }
    let release = fs::canonicalize(release).map_err(|e| e.to_string())?;
    let fixtures = fs::canonicalize(fixtures).map_err(|e| e.to_string())?;
    let audit = audit::run(&release, expected_manifest_sha256)?;
    let mut report = Report { schema: "krds/native-release-verification@1".into(), passed: false, complete: false, release: release.to_string_lossy().into_owned(), manifest_sha256: audit.manifest_sha256.clone(), audit, fixture_sha256: BTreeMap::new(), original_http_order: Vec::new(), http: Vec::new(), fresh_validation: Vec::new(), live: Vec::new(), lint: None, maintenance: Vec::new(), servers: Vec::new(), all_local_upstream_effects: Vec::new(), sink_errors: Vec::new(), release_files_unchanged: false, limitations: vec!["HTTP recorder omits unselected response headers and process stdout/stderr/exit. Every saved header/body/status is compared exactly; complete native headers and server process streams are additionally captured without invented original expectations.".into(), "The source recorder names its local upstream http://sink and selects only content-type. Native requests retain actual loopback URLs and all headers beside an exact original-tool projection; recorded effect files are never changed.".into(), "Native processes have PATH empty, dummy API credentials, owned HOME/TMPDIR, explicit local upstreams, no production .env beside binaries, and no KV/account/SMTP settings. Verification observes these local sinks; it is not a system-wide network syscall trace.".into()], differences: Vec::new() };
    if !report.audit.passed {
        report
            .differences
            .push("release audit failed; no untrusted packaged process was executed".into());
        return Ok(report);
    }
    let before = manifest::tree(&release)?;
    let temporary = tempfile::Builder::new()
        .prefix("krds-release-verify-")
        .tempdir()
        .map_err(|e| e.to_string())?;
    let scratch = temporary.path();
    let metadata_data = fixture_hash(
        &fixtures,
        "app-cases/rust-anything.json",
        &mut report.fixture_sha256,
    )?;
    let metadata: Value = serde_json::from_slice(&metadata_data).map_err(|e| e.to_string())?;
    let order = metadata["recorded"]
        .as_array()
        .ok_or("HTTP recorded order missing")?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_owned)
                .ok_or("HTTP recorded name must be string")
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if order.len() != 41 {
        return Err(format!(
            "require the immutable HTTP41 sequence, found {}",
            order.len()
        ));
    }
    report.original_http_order = order.clone();
    let response = &metadata["effects"]["http_responses"][0];
    if response["method"] != "POST" || response["path"] != "/v1/messages" {
        return Err("unsupported recorded mock route; no original run command is executed".into());
    }
    let sink = http::Sink::start(
        response["status"].as_u64().ok_or("mock status missing")? as u16,
        response["content_type"]
            .as_str()
            .ok_or("mock content type missing")?
            .into(),
        response["body"]
            .as_str()
            .ok_or("mock body missing")?
            .as_bytes()
            .to_owned(),
    )?;
    let server = Server::start(
        &release,
        scratch,
        sink.address,
        false,
        "HTTP41 recorded order",
    )?;
    for name in order {
        let data = fixture_hash(
            &fixtures,
            &format!("app-cases/http/{name}.toml"),
            &mut report.fixture_sha256,
        )?;
        let fixture: Fixture =
            toml::from_str(std::str::from_utf8(&data).map_err(|e| e.to_string())?)
                .map_err(|e| format!("{name} fixture TOML: {e}"))?;
        let body = fixture_hash(
            &fixtures,
            &format!("app-cases/http/{name}.body"),
            &mut report.fixture_sha256,
        )?;
        let effects = fixture_hash(
            &fixtures,
            &format!("app-cases/http/{name}.effects"),
            &mut report.fixture_sha256,
        )?;
        report.http.push(recorded_case(
            &server,
            &sink,
            CaseInput {
                name: name.clone(),
                provenance: format!(
                    "app-cases/http/{name}.toml + .body + .effects, saved sequence"
                ),
                request: fixture.request,
                expected: fixture.response,
                body,
                effects,
            },
        )?);
    }
    for path in [
        "/",
        "/index.html",
        "/lint.html",
        "/generator",
        "/generator/index.html",
        "/krds-ux-writing/",
        "/krds-ux-writing/lint.html",
        "/krds-ux-writing/generator",
        "/wasm/krds_web.js",
        "/wasm/krds_web_bg.wasm",
    ] {
        report.live.push(live(&server, &release, path));
    }
    report.servers.push(server.finish()?);
    fresh_cases(&release, &fixtures, scratch, &sink, &mut report)?;
    let preview = Server::start(
        &release,
        scratch,
        sink.address,
        true,
        "packaged krds-preview",
    )?;
    report.live.push(live(&preview, &release, "/index.html"));
    report
        .live
        .push(live(&preview, &release, "/wasm/krds_web_bg.wasm"));
    report.servers.push(preview.finish()?);
    for relative in ["cli/fixtures/cli-cases.json", "cli/fixtures/seed.json"] {
        fixture_hash(&fixtures, relative, &mut report.fixture_sha256)?;
    }
    let lint = lint::run(&release, &fixtures, scratch)?;
    for case in &lint.cases {
        if let Some(reason) = &case.limitation {
            report.limitations.push(reason.clone());
        }
    }
    report.lint = Some(lint);
    let maintenance = process::native(
        &release.join("krds-tools"),
        &[],
        scratch,
        &process::sanitized(scratch),
        &[],
        Duration::from_secs(5),
    )?;
    let maintenance_passed = maintenance.exit_code == Some(2)
        && maintenance.stdout.bytes == 0
        && maintenance.stderr.decode()?
            == "사용법: krds-tools [--root PATH] <도구명> [옵션]\n".as_bytes();
    report.maintenance.push(ToolCheck {
        name: "actual packaged krds-tools missing tool diagnostic".into(),
        output: maintenance,
        passed: maintenance_passed,
    });
    report.all_local_upstream_effects = sink.observed()?;
    report.sink_errors = sink.errors()?;
    let after = manifest::tree(&release)?;
    report.release_files_unchanged =
        before.files == after.files && before.directories == after.directories;
    for (relative, expected) in &report.fixture_sha256 {
        if manifest::hash(manifest::read(&fixtures.join(relative))?) != *expected {
            report.differences.push(format!(
                "immutable fixture changed during verification: {relative}"
            ));
        }
    }
    if !report.release_files_unchanged {
        report
            .differences
            .push("native processes changed release files".into());
    }
    if !report.sink_errors.is_empty() {
        report
            .differences
            .push("owned upstream sink recorded protocol errors".into());
    }
    if report
        .http
        .iter()
        .chain(&report.fresh_validation)
        .any(|c| !c.passed)
    {
        report
            .differences
            .push("original HTTP status/header/body/effect comparisons differ".into());
    }
    if report.live.iter().any(|c| !c.passed) {
        report
            .differences
            .push("live site/preview artifact responses differ".into());
    }
    if report
        .lint
        .as_ref()
        .is_none_or(|r| r.cases.iter().any(|c| !c.passed) || !r.file_differences.is_empty())
    {
        report.differences.push(
            "original lint process stdout/stderr/status/files comparison is incomplete or differs"
                .into(),
        );
    }
    if report.maintenance.iter().any(|c| !c.passed) {
        report
            .differences
            .push("native maintenance entrypoint diagnostic differs".into());
    }
    report.complete = report.http.len() == 41
        && report
            .lint
            .as_ref()
            .is_some_and(|r| r.cases.iter().all(|c| c.limitation.is_none()))
        && !report.fresh_validation.is_empty();
    report.passed = report.complete && report.differences.is_empty();
    Ok(report)
}
