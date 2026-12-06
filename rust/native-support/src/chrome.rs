//! Headed Chromium, real unpacked extension loading and native CDP interaction.
use crate::pycompat as py;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs,
    io::{Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, stream::MaybeTlsStream};

pub const URL: &str = "http://127.0.0.1:8300/lint.html";
pub const PASS: &str = "PASS: 실제 확장 로딩 기준 종단간 검증 통과\n";
pub const FAILURES: [&str; 5] = [
    "확장이 attach되지 않음 (backdrop 없음)",
    "샘플 로드 후 live region이 예상과 다름 — MAIN world 브리지 이벤트가 전달되지 않았을 가능성",
    "밑줄 마크가 하나도 렌더링되지 않음",
    "마크 클릭 후 팝오버가 표시되지 않음",
    "팝오버가 비어 있음",
];

pub fn validate_chrome(results: &Value) -> Value {
    let mut stdout = format!(
        "{}\n",
        serde_json::to_string_pretty(results).unwrap_or_default()
    );
    let mut failures = Vec::new();
    let mut error = None;
    if results["backdrop_present_before_sample"] != Value::Bool(true) {
        failures.push(FAILURES[0]);
    }
    let live = &results["live_region_after_sample"];
    let contains = match live {
        Value::String(text) => Ok(text.contains("16건 발견")),
        Value::Array(a) => Ok(a.contains(&Value::String("16건 발견".into()))),
        Value::Object(o) => Ok(o.contains_key("16건 발견")),
        v if !py::truth(v) => Ok(false),
        v => Err(format!(
            "argument of type '{}' is not a container or iterable",
            py::type_name(v)
        )),
    };
    match contains {
        Ok(false) => failures.push(FAILURES[1]),
        Err(e) => error = Some(e),
        _ => {}
    }
    let marks = &results["mark_count_after_sample"];
    if error.is_none() {
        let n = match marks {
            Value::Number(n) => n.as_f64(),
            Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            v if !py::truth(v) => Some(0.0),
            _ => None,
        };
        match n {
            Some(n) if n <= 0.0 => failures.push(FAILURES[2]),
            None => {
                error = Some(format!(
                    "'<=' not supported between instances of '{}' and 'int'",
                    py::type_name(marks)
                ))
            }
            _ => {}
        }
    }
    if let Some(message) = error {
        return json!({"stdout":stdout,"stderr":format!("TypeError: {message}\n"),"status":1,"error":{"type":"TypeError","message":message}});
    }
    if results["popover_visible_after_click"] != Value::Bool(true) {
        failures.push(FAILURES[3]);
    }
    if !py::truth(&results["popover_text"]) {
        failures.push(FAILURES[4]);
    }
    let stderr = failures
        .iter()
        .map(|message| format!("FAIL: {message}\n"))
        .collect::<String>();
    let status = if failures.is_empty() {
        stdout.push_str(PASS);
        0
    } else {
        1
    };
    json!({"stdout":stdout,"stderr":stderr,"status":status})
}

/// Synchronous native CDP client, with a bounded deadline and explicit errors.
pub struct Cdp {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
    events: Vec<Value>,
    timeout: Duration,
    trace: Option<fs::File>,
}

impl Cdp {
    pub fn connect(endpoint: &str, timeout: Duration) -> Result<Self, String> {
        if !endpoint.starts_with("ws://127.0.0.1:") && !endpoint.starts_with("ws://localhost:") {
            return Err("CDP endpoint must be local".into());
        }
        let uri = endpoint
            .parse::<tungstenite::http::Uri>()
            .map_err(|e| e.to_string())?;
        let port = uri.port_u16().ok_or("CDP endpoint must specify a port")?;
        let stream = TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
            timeout,
        )
        .map_err(|e| format!("CDP connect: {e}"))?;
        stream
            .set_read_timeout(Some(timeout))
            .map_err(|e| e.to_string())?;
        stream
            .set_write_timeout(Some(timeout))
            .map_err(|e| e.to_string())?;
        let (mut socket, _) = tungstenite::client(endpoint, MaybeTlsStream::Plain(stream))
            .map_err(|e| format!("CDP handshake: {e}"))?;
        if let MaybeTlsStream::Plain(stream) = socket.get_mut() {
            stream
                .set_read_timeout(Some(Duration::from_millis(100)))
                .map_err(|e| e.to_string())?;
            stream
                .set_write_timeout(Some(timeout))
                .map_err(|e| e.to_string())?;
        }
        Ok(Self {
            socket,
            next_id: 1,
            events: Vec::new(),
            timeout,
            trace: std::env::var_os("KRDS_CDP_TRACE")
                .map(|p| fs::File::create(p).map_err(|e| e.to_string()))
                .transpose()?,
        })
    }
    fn receive(&mut self) -> Result<Option<Value>, String> {
        match self.socket.read() {
            Ok(Message::Text(text)) => {
                if let Some(file) = self.trace.as_mut() {
                    writeln!(file, "RECV {text}").map_err(|e| e.to_string())?;
                }
                serde_json::from_str(text.as_str())
                    .map(Some)
                    .map_err(|e| format!("CDP invalid JSON: {e}"))
            }
            Ok(Message::Close(_)) => Err("CDP connection closed".into()),
            Ok(_) => Ok(None),
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                Ok(None)
            }
            Err(e) => Err(format!("CDP receive: {e}")),
        }
    }
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        if let Some(file) = self.trace.as_mut() {
            writeln!(
                file,
                "SEND {}",
                json!({"id":id,"method":method,"params":params})
            )
            .map_err(|e| e.to_string())?;
        }
        self.socket
            .send(Message::Text(
                json!({"id":id,"method":method,"params":params})
                    .to_string()
                    .into(),
            ))
            .map_err(|e| format!("CDP send: {e}"))?;
        let start = Instant::now();
        while start.elapsed() < self.timeout {
            let Some(message) = self.receive()? else {
                continue;
            };
            if message["id"].as_u64() == Some(id) {
                if let Some(error) = message.get("error") {
                    return Err(format!("CDP {method}: {}", error));
                }
                return message
                    .get("result")
                    .cloned()
                    .ok_or_else(|| format!("CDP {method}: response has no result"));
            }
            self.events.push(message);
        }
        Err(format!(
            "CDP {method}: timed out after {} ms",
            self.timeout.as_millis()
        ))
    }
    fn eval(&mut self, expression: &str) -> Result<Value, String> {
        let result = self.call(
            "Runtime.evaluate",
            json!({"expression":expression,"returnByValue":true,"awaitPromise":true}),
        )?;
        if let Some(exception) = result.get("exceptionDetails") {
            return Err(format!("CDP evaluation exception: {exception}"));
        }
        result["result"]
            .get("value")
            .cloned()
            .ok_or_else(|| "CDP evaluation has no JSON value".into())
    }
    fn network_idle(&mut self) -> Result<(), String> {
        let start = Instant::now();
        let mut pending = HashSet::new();
        let mut idle = Instant::now();
        let mut loaded = false;
        loop {
            let events = std::mem::take(&mut self.events);
            for event in events {
                match event["method"].as_str() {
                    Some("Network.requestWillBeSent") => {
                        pending.insert(event["params"]["requestId"].to_string());
                        idle = Instant::now();
                    }
                    Some("Network.loadingFinished" | "Network.loadingFailed") => {
                        pending.remove(&event["params"]["requestId"].to_string());
                        idle = Instant::now();
                    }
                    Some("Page.loadEventFired") => loaded = true,
                    _ => {}
                }
            }
            if loaded && pending.is_empty() && idle.elapsed() >= Duration::from_millis(500) {
                return Ok(());
            }
            if start.elapsed() > self.timeout {
                return Err("CDP navigation: networkidle timed out".into());
            }
            if let Some(event) = self.receive()? {
                self.events.push(event);
            }
        }
    }
    fn click(&mut self, selector_expression: &str) -> Result<(), String> {
        let object = self.call(
            "Runtime.evaluate",
            json!({"expression":selector_expression,"returnByValue":false}),
        )?;
        if let Some(exception) = object.get("exceptionDetails") {
            return Err(format!("CDP click evaluation exception: {exception}"));
        }
        let object_id = object["result"]["objectId"]
            .as_str()
            .ok_or("CDP click target not found")?;
        self.call("DOM.scrollIntoViewIfNeeded", json!({"objectId":object_id}))?;
        let geometry = self.call("DOM.getContentQuads", json!({"objectId":object_id}))?;
        // Match Playwright's first visible content quad, rather than a multiline
        // element's union rectangle; DOM scrolling avoids CSS smooth-scroll races.
        let quad = geometry["quads"]
            .as_array()
            .and_then(|quads| {
                quads.iter().find_map(|q| {
                    let q = q.as_array()?;
                    if q.len() != 8 {
                        return None;
                    }
                    let points = q.iter().map(Value::as_f64).collect::<Option<Vec<_>>>()?;
                    let area = (0..4)
                        .map(|i| {
                            points[i * 2] * points[((i + 1) % 4) * 2 + 1]
                                - points[i * 2 + 1] * points[((i + 1) % 4) * 2]
                        })
                        .sum::<f64>()
                        .abs()
                        / 2.0;
                    (area > 1.0).then_some(points)
                })
            })
            .ok_or("CDP click target has no visible content quad")?;
        let point = json!({"x":(quad[0]+quad[2]+quad[4]+quad[6])/4.0,"y":(quad[1]+quad[3]+quad[5]+quad[7])/4.0});
        for (kind, buttons) in [("mouseMoved", 0), ("mousePressed", 1), ("mouseReleased", 0)] {
            let mut params = json!({"type":kind,"x":point["x"],"y":point["y"],"buttons":buttons});
            if kind != "mouseMoved" {
                params["button"] = json!("left");
                params["clickCount"] = json!(1);
            }
            self.call("Input.dispatchMouseEvent", params)?;
        }
        self.call("Runtime.releaseObject", json!({"objectId":object_id}))?;
        Ok(())
    }
    fn wait_click(&mut self, expression: &str, locator: &str) -> Result<(), String> {
        let start = Instant::now();
        loop {
            match self.click(expression) {
                Ok(()) => return Ok(()),
                Err(error)
                    if error == "CDP click target not found"
                        || error == "CDP click target has no visible content quad" => {}
                Err(error) => return Err(error),
            }
            if start.elapsed() >= self.timeout {
                return Err(locator_timeout("click", locator, self.timeout));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
    fn inner_text(&mut self, selector: &str) -> Result<Value, String> {
        let start = Instant::now();
        let quoted = serde_json::to_string(selector).map_err(|e| e.to_string())?;
        let expression = format!(
            "(() => {{const es=document.querySelectorAll({quoted});return {{count:es.length,text:es.length===1?es[0].innerText:null}};}})()"
        );
        loop {
            let state = self.eval(&expression)?;
            match state["count"].as_u64() {
                Some(1) => return Ok(state["text"].clone()),
                Some(0) => {}
                _ => {
                    return Err(
                        "CDP evaluation exception: sr-only strict locator expected one element"
                            .into(),
                    );
                }
            }
            if start.elapsed() >= self.timeout {
                return Err(locator_timeout(
                    "inner_text",
                    &format!("locator({quoted})"),
                    self.timeout,
                ));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

fn locator_timeout(operation: &str, locator: &str, timeout: Duration) -> String {
    format!(
        "Locator.{operation}: Timeout {}ms exceeded.\nCall log:\n  - waiting for {locator}\n\n",
        timeout.as_millis()
    )
}

/// Compatibility presentation of the pinned source driver's failure frames.
/// The deadline, locator and navigation reason come from the native operation.
pub fn format_browser_error(message: &str, extension: &Path) -> Option<String> {
    let (site, kind) = if message.starts_with("Locator.click: Timeout ")
        && message.contains("waiting for get_by_role(\"button\", name=\"샘플 텍스트 불러오기\")")
    {
        ("button_click", "TimeoutError")
    } else if message.starts_with("Locator.inner_text: Timeout ") {
        ("live_text", "TimeoutError")
    } else if message.starts_with("Page.goto: net::") {
        ("goto", "Error")
    } else if message.starts_with("Page.goto: Timeout ") {
        ("goto", "TimeoutError")
    } else {
        return None;
    };
    let frames: Value =
        serde_json::from_str(include_str!("../assets/python-chrome-trace-frames.json")).ok()?;
    let prefix = frames[site].as_str()?.replace(
        "{SCRIPT}",
        &extension
            .join("scripts/verify-real-chrome.py")
            .to_string_lossy(),
    );
    Some(format!(
        "{prefix}playwright._impl._errors.{kind}: {message}"
    ))
}

#[derive(Clone, Debug)]
pub struct ChromeOptions {
    pub executable: PathBuf,
    pub extension: PathBuf,
    pub url: String,
    pub timeout: Duration,
    pub evidence: Option<PathBuf>,
}

struct Browser(Child);
impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn discover_chromium() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("KRDS_CHROMIUM_EXECUTABLE") {
        return Ok(PathBuf::from(path));
    }
    let home = std::env::var_os("HOME").ok_or("Set KRDS_CHROMIUM_EXECUTABLE to Chromium")?;
    let cache = PathBuf::from(home).join("Library/Caches/ms-playwright");
    let mut builds=fs::read_dir(cache).into_iter().flatten().flatten().filter_map(|entry| {
        let name=entry.file_name().to_string_lossy().into_owned();
        let build=name.strip_prefix("chromium-")?.parse::<u32>().ok()?;
        let path=entry.path().join("chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing");
        path.is_file().then_some((build,path))
    }).collect::<Vec<_>>();
    builds.sort_by_key(|(build, _)| *build);
    builds.pop().map(|(_, path)| path).ok_or_else(|| {
        "Set KRDS_CHROMIUM_EXECUTABLE to an installed extension-capable Chromium".into()
    })
}

fn http_json(port: u16, path: &str) -> Result<Value, String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let mut chunk = [0; 4096];
    loop {
        let n = stream
            .read(&mut chunk)
            .map_err(|e| format!("CDP HTTP read: {e}"))?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..n]);
        if bytes.len() > 1024 * 1024 {
            return Err("CDP HTTP response exceeds 1 MB".into());
        }
        if let Some(index) = bytes.windows(4).position(|s| s == b"\r\n\r\n") {
            let header = String::from_utf8_lossy(&bytes[..index]);
            let length = header.lines().find_map(|line| {
                line.split_once(':').and_then(|(key, v)| {
                    key.eq_ignore_ascii_case("content-length")
                        .then(|| v.trim().parse::<usize>().ok())
                        .flatten()
                })
            });
            if length.is_some_and(|len| bytes.len() >= index + 4 + len) {
                break;
            }
        }
    }
    let index = bytes
        .windows(4)
        .position(|s| s == b"\r\n\r\n")
        .ok_or("CDP HTTP response has no body")?;
    serde_json::from_slice(&bytes[index + 4..]).map_err(|e| format!("CDP HTTP JSON: {e}"))
}

pub fn verify_with_options(options: &ChromeOptions) -> Result<Value, String> {
    if !options.url.starts_with("http://127.0.0.1:")
        && !options.url.starts_with("http://localhost:")
    {
        return Err("Chrome verification URL must be local".into());
    }
    if !options.extension.join("manifest.json").is_file() {
        return Err(format!(
            "Unpacked Rust extension manifest missing: {}",
            options.extension.display()
        ));
    }
    // The original mkdtemp leaves the profile after ctx.close; retain that behavior.
    let profile = tempfile::Builder::new()
        .prefix("krds-ext-test-")
        .tempdir()
        .map_err(|e| e.to_string())?
        .keep();
    let log = if let Some(dir) = &options.evidence {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        Stdio::from(fs::File::create(dir.join("chromium.stderr")).map_err(|e| e.to_string())?)
    } else {
        Stdio::null()
    };
    let launch_args: Vec<String> =
        serde_json::from_str(include_str!("../assets/playwright-chromium-args.json"))
            .map_err(|e| e.to_string())?;
    let child = Command::new(&options.executable)
        .args(launch_args)
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("--remote-debugging-port=0")
        .arg(format!(
            "--disable-extensions-except={}",
            options.extension.display()
        ))
        .arg(format!("--load-extension={}", options.extension.display()))
        .args(["--remote-allow-origins=http://127.0.0.1", "about:blank"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .map_err(|e| format!("Chromium launch: {e}"))?;
    let mut browser = Browser(child);
    let start = Instant::now();
    let port = loop {
        if let Ok(content) = fs::read_to_string(profile.join("DevToolsActivePort"))
            && let Some(port) = content.lines().next().and_then(|s| s.parse::<u16>().ok())
        {
            break port;
        }
        if let Some(status) = browser.0.try_wait().map_err(|e| e.to_string())? {
            return Err(format!("Chromium exited before CDP was ready: {status}"));
        }
        if start.elapsed() > options.timeout {
            return Err("Chromium CDP startup timed out".into());
        }
        thread::sleep(Duration::from_millis(50));
    };
    let targets = http_json(port, "/json/list")?;
    let endpoint = targets
        .as_array()
        .into_iter()
        .flatten()
        .find(|t| t["type"] == "page")
        .and_then(|t| t["webSocketDebuggerUrl"].as_str())
        .ok_or("Chromium has no page CDP target")?;
    let mut cdp = Cdp::connect(endpoint, options.timeout)?;
    cdp.call("Page.enable", json!({}))?;
    cdp.call("Runtime.enable", json!({}))?;
    cdp.call("Network.enable", json!({}))?;
    // Match the installed Playwright persistent headed context, including its
    // explicit media/focus defaults. With no locale option it retains the OS locale.
    let window = cdp.call("Browser.getWindowForTarget", json!({}))?;
    let window_id = window["windowId"]
        .as_i64()
        .ok_or("CDP target has no browser window")?;
    let (inset_width, inset_height) = if cfg!(target_os = "macos") {
        (2, 80)
    } else if cfg!(target_os = "windows") {
        (16, 88)
    } else if cfg!(target_os = "linux") {
        (8, 85)
    } else {
        (24, 88)
    };
    cdp.call(
        "Browser.setWindowBounds",
        json!({"windowId":window_id,"bounds":{"width":1280+inset_width,"height":720+inset_height+46}}),
    )?;
    cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width":1280,"height":720,"screenWidth":1280,"screenHeight":720,
            "deviceScaleFactor":1,"mobile":false,"screenOrientation":{"angle":0,"type":"landscapePrimary"},
            "dontSetVisibleSize":false}),
    )?;
    cdp.call(
        "Emulation.setFocusEmulationEnabled",
        json!({"enabled":true}),
    )?;
    cdp.call(
        "Emulation.setEmulatedMedia",
        json!({"media":"","features":[
            {"name":"prefers-color-scheme","value":"light"},
            {"name":"prefers-reduced-motion","value":"no-preference"},
            {"name":"forced-colors","value":"none"},
            {"name":"prefers-contrast","value":"no-preference"}
        ]}),
    )?;
    cdp.events.clear();
    let nav = cdp.call("Page.navigate", json!({"url":options.url}))?;
    if let Some(error) = nav.get("errorText").and_then(Value::as_str) {
        return Err(format!(
            "Page.goto: {error} at {}\nCall log:\n  - navigating to \"{}\", waiting until \"networkidle\"\n\n",
            options.url, options.url
        ));
    }
    cdp.network_idle().map_err(|error| {
        if error == "CDP navigation: networkidle timed out" {
            format!("Page.goto: Timeout {}ms exceeded.\nCall log:\n  - navigating to \"{}\", waiting until \"networkidle\"\n\n",options.timeout.as_millis(), options.url)
        } else {error}
    })?;
    thread::sleep(Duration::from_millis(500));
    let mut results = json!({"backdrop_present_before_sample":cdp.eval("document.querySelectorAll('.krds-inline-lint-backdrop').length > 0")?});
    cdp.wait_click("Array.from(document.querySelectorAll('button,[role=button]')).find(e => (e.getAttribute('aria-label') || e.innerText || '').trim() === '샘플 텍스트 불러오기')", "get_by_role(\"button\", name=\"샘플 텍스트 불러오기\")")?;
    thread::sleep(Duration::from_millis(800));
    results["live_region_after_sample"] = cdp.inner_text(".sr-only")?;
    let marks = cdp.eval("document.querySelectorAll('mark.krds-inline-lint-mark').length")?;
    results["mark_count_after_sample"] = marks.clone();
    if marks.as_u64().unwrap_or(0) > 0 {
        cdp.wait_click(
            "document.querySelector('mark.krds-inline-lint-mark')",
            "locator(\"mark.krds-inline-lint-mark\").first",
        )?;
        thread::sleep(Duration::from_millis(300));
        let popover=cdp.eval("(() => {const es=document.querySelectorAll('.krds-inline-lint-popover');if(es.length>1) throw new Error('popover strict locator expected one element');const e=es[0];if(!e)return {visible:false,text:null};const r=e.getBoundingClientRect(),s=getComputedStyle(e);const visible=r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none';return {visible,text:visible?e.innerText:null};})()")?;
        results["popover_visible_after_click"] = popover["visible"].clone();
        results["popover_text"] = popover["text"].clone();
    } else {
        results["popover_visible_after_click"] = json!(false);
    }
    if let Some(dir) = &options.evidence {
        let context = cdp.eval("({language:navigator.language,languages:Array.from(navigator.languages),locale:new Intl.DateTimeFormat().resolvedOptions().locale,light:matchMedia('(prefers-color-scheme: light)').matches,dark:matchMedia('(prefers-color-scheme: dark)').matches,reducedMotion:matchMedia('(prefers-reduced-motion: reduce)').matches,forcedColors:matchMedia('(forced-colors: active)').matches,contrast:matchMedia('(prefers-contrast: more)').matches,viewport:{width:innerWidth,height:innerHeight},screen:{width:screen.width,height:screen.height},focused:document.hasFocus()})")?;
        fs::write(
            dir.join("context-defaults.json"),
            serde_json::to_vec_pretty(&context).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let screenshot = cdp.call(
            "Page.captureScreenshot",
            json!({"format":"jpeg","quality":75,"captureBeyondViewport":true}),
        )?;
        let data = STANDARD
            .decode(
                screenshot["data"]
                    .as_str()
                    .ok_or("CDP screenshot has no data")?,
            )
            .map_err(|e| e.to_string())?;
        fs::write(dir.join("headed-extension.jpg"), data).map_err(|e| e.to_string())?;
        let version = http_json(port, "/json/version")?;
        fs::write(dir.join("browser-inputs.json"),serde_json::to_vec_pretty(&json!({"headed":true,"executable":options.executable,"extension":options.extension,"url":options.url,"profile":profile,"version":version})).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
        fs::write(
            dir.join("measurements.json"),
            serde_json::to_vec_pretty(&results).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    }
    let _ = cdp.call("Browser.close", json!({}));
    drop(browser);
    Ok(results)
}

pub fn run_chrome(_args: &[String], root: &Path) -> Result<(String, String, i32), String> {
    let extension = if root.join("manifest.json").is_file() {
        root.to_path_buf()
    } else {
        root.join("rust/extension/dist")
    };
    let options = ChromeOptions {
        executable: discover_chromium()?,
        extension,
        url: URL.into(),
        timeout: Duration::from_secs(30),
        evidence: std::env::var_os("KRDS_CHROME_EVIDENCE").map(PathBuf::from),
    };
    let results = match verify_with_options(&options) {
        Ok(results) => results,
        Err(error) => {
            if let Some(stderr) = format_browser_error(&error, &options.extension) {
                return Ok((String::new(), stderr, 1));
            }
            return Err(error);
        }
    };
    let output = validate_chrome(&results);
    Ok((
        output["stdout"].as_str().unwrap_or_default().into(),
        output["stderr"].as_str().unwrap_or_default().into(),
        output["status"].as_i64().unwrap_or(1) as i32,
    ))
}
