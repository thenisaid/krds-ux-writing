//! Explicit local diagnostic for the production WKWebView/WebView2 shell.
//! The JavaScript below drives the DOM; all product behavior runs in Rust WASM.
use crate::{ShellPlatform, shell::Shell};
use serde_json::{Value, json};
use std::{
    error::Error,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tao::{
    dpi::LogicalSize,
    event::Event,
    event_loop::{ControlFlow, EventLoop},
};

const PROBE: &str = r#"(() => {
  try {
    const get = id => document.getElementById(id);
    if (!get('lint-btn')) return {ready:false,url:location.href,state:document.readyState};
    get('input-text').value = '😀귀하의 신청이 반려되었습니다.';
    get('lint-btn').click();
    if (!get('result-panel').querySelector('.summary')) return {ready:false,url:location.href,state:document.readyState,result:get('result-panel').textContent};
    const result = get('result-panel').textContent;
    get('rulepack-input').value = JSON.stringify({agencyName:'서울😀시',version:'1.0',entries:[{term:'귀하',rationale:'공식 서식',agencyName:'서울😀시',approver:'김검토',approvedDate:'2026-01-01',reviewDate:'2027-12-31'}]});
    get('rulepack-apply-btn').click();
    const exempt = get('result-panel').textContent;
    const status = get('rulepack-status').textContent;
    get('rulepack-input').value = '{invalid😀}';
    get('rulepack-apply-btn').click();
    const invalid = get('rulepack-status').textContent;
    const retained = get('result-panel').textContent === exempt;
    get('clear-btn').click();
    return {ready:true,url:location.href,title:document.title,result,exempt,status,invalid,retained,
      clear:get('input-text').value,empty:get('result-panel').textContent,
      focus:document.activeElement.id,node:typeof process,require:typeof require,
      ipc:typeof window.ipc,csp:document.querySelector('meta[http-equiv="Content-Security-Policy"]').content,
      scripts:Array.from(document.scripts).filter(s=>s.src).map(s=>s.src),
      resources:performance.getEntriesByType('resource').map(r=>r.name)};
  } catch(error) { return {ready:true,error:String(error)}; }
})()"#;

const CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self'; connect-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none';";

fn validate(webview: &Value, size: LogicalSize<f64>, platform: ShellPlatform) -> bool {
    let valid_urls = |key: &str| {
        webview[key].as_array().is_some_and(|items| {
            items.iter().all(|v| {
                v.as_str()
                    .is_some_and(|s| crate::is_allowed_shell_resource_for(s, platform))
            })
        })
    };
    let expected_scripts = [
        "/dist/krds_web_product.js",
        "/dist/offline-wasm-bytes.js",
        "/dist/offline-loader.js",
    ];
    let script_paths_match = webview["scripts"].as_array().is_some_and(|scripts| {
        scripts.len() == expected_scripts.len()
            && scripts.iter().zip(expected_scripts).all(|(script, path)| {
                script
                    .as_str()
                    .and_then(|s| url::Url::parse(s).ok())
                    .is_some_and(|url| url.path() == path)
            })
    });
    size.width == crate::WIDTH
        && size.height == crate::HEIGHT
        && webview["ready"] == true
        && webview["error"].is_null()
        && webview["url"]
            .as_str()
            .is_some_and(|s| crate::is_allowed_shell_navigation_for(s, platform))
        && webview["title"] == crate::TITLE
        && webview["result"]
            .as_str()
            .is_some_and(|s| s.contains("1행 3열"))
        && webview["exempt"]
            .as_str()
            .is_some_and(|s| s.contains("기관 승인 예외"))
        && webview["status"]
            .as_str()
            .is_some_and(|s| s.contains("서울😀시"))
        && webview["invalid"]
            .as_str()
            .is_some_and(|s| s.contains("실패"))
        && webview["retained"] == true
        && webview["clear"] == ""
        && webview["empty"] == "검사 버튼을 누르면 결과가 여기에 표시됩니다."
        && webview["focus"] == "input-text"
        && webview["node"] == "undefined"
        && webview["require"] == "undefined"
        && webview["ipc"] == "undefined"
        && webview["csp"] == CSP
        && script_paths_match
        && valid_urls("scripts")
        && valid_urls("resources")
}

#[cfg(target_os = "windows")]
fn tracking_size(shell: &Shell) -> Value {
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        UI::WindowsAndMessaging::{MINMAXINFO, SendMessageW, WM_GETMINMAXINFO},
    };
    let mut tracking = MINMAXINFO::default();
    let hwnd = HWND(shell.window.hwnd() as *mut std::ffi::c_void);
    // SAFETY: This is the live Tao window on its owning event-loop thread.
    // WM_GETMINMAXINFO synchronously writes to this initialized stack value;
    // the pointer remains valid until SendMessageW returns. No renderer IPC is registered.
    unsafe {
        SendMessageW(
            hwnd,
            WM_GETMINMAXINFO,
            Some(WPARAM(0)),
            Some(LPARAM((&mut tracking as *mut MINMAXINFO) as isize)),
        );
    }
    let minimum = LogicalSize::new(crate::MIN_WIDTH, crate::MIN_HEIGHT)
        .to_physical::<u32>(shell.window.scale_factor());
    let expected_width = minimum.width;
    let expected_height = minimum.height;
    json!({"width":tracking.ptMinTrackSize.x,"height":tracking.ptMinTrackSize.y,
        "expectedWidth":expected_width,"expectedHeight":expected_height,
        "passed":tracking.ptMinTrackSize.x == expected_width as i32 && tracking.ptMinTrackSize.y == expected_height as i32})
}

#[cfg(target_os = "macos")]
fn tracking_size(shell: &Shell) -> Value {
    use objc2::{msg_send, runtime::AnyObject};
    use objc2_foundation::NSSize;
    use tao::platform::macos::WindowExtMacOS;

    // SAFETY: This is the live NSWindow owned by Tao on its AppKit event-loop
    // thread. The pointer is borrowed only for this synchronous property read.
    // NSWindow.contentMinSize returns the Foundation NSSize value declared by
    // AppKit; no pointer or renderer/native API is retained or exposed.
    let minimum: NSSize = unsafe {
        let window = &*shell.window.ns_window().cast::<AnyObject>();
        msg_send![window, contentMinSize]
    };
    let scale = shell.window.scale_factor();
    let outer = shell.window.outer_size().to_logical::<f64>(scale);
    let content = shell.window.inner_size().to_logical::<f64>(scale);
    let width = minimum.width + outer.width - content.width;
    let height = minimum.height + outer.height - content.height;
    json!({"width":width,"height":height,"contentWidth":minimum.width,
        "contentHeight":minimum.height,"expectedWidth":crate::MIN_WIDTH,
        "expectedHeight":crate::MIN_HEIGHT,"sizeKind":"outer",
        "passed":width == crate::MIN_WIDTH && height == crate::MIN_HEIGHT})
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn tracking_size(_: &Shell) -> Value {
    Value::Null
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new();
    let shell = crate::shell::create_window(&event_loop)?;
    let webview_version = wry::webview_version()?;
    let result = Arc::new(Mutex::new(None::<String>));
    let pending = Arc::new(AtomicBool::new(false));
    let started = Instant::now();
    let mut next_probe = started + Duration::from_secs(1);
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(100));
        #[cfg(target_os = "windows")]
        if let Event::WindowEvent { event: tao::event::WindowEvent::ScaleFactorChanged {scale_factor, ..}, window_id, .. } = &event
            && *window_id == shell.window.id()
            && let Err(error) = crate::shell::refresh_minimum(&shell.window, *scale_factor)
        {
            eprintln!("Windows minimum size: {error}");
            std::process::exit(1);
        }
        if !matches!(event, Event::MainEventsCleared) { return; }
        let value = result.lock().ok().and_then(|mut value| value.take());
        if let Some(raw) = value {
            match serde_json::from_str::<Value>(&raw) {
                Ok(value) if value["ready"] == true => {
                    let content = shell.window.inner_size().to_logical::<f64>(shell.window.scale_factor());
                    let size = if cfg!(any(target_os = "windows", target_os = "macos")) { shell.window.outer_size().to_logical::<f64>(shell.window.scale_factor()) } else { content };
                    let tracking = tracking_size(&shell);
                    let valid = validate(&value, size, ShellPlatform::current()) && shell.window.title() == crate::TITLE
                        && (!cfg!(any(target_os = "windows", target_os = "macos")) || tracking["passed"] == true);
                    println!("{}", json!({"passed":valid,"platform":std::env::consts::OS,"webviewVersion":webview_version,
                        "window":{"width":size.width,"height":size.height,"title":shell.window.title(),
                            "sizeKind":if cfg!(any(target_os = "windows", target_os = "macos")) {"outer"} else {"content"},
                            "contentWidth":content.width,"contentHeight":content.height,
                            "minWidth":crate::MIN_WIDTH,"minHeight":crate::MIN_HEIGHT,"minTrack":tracking},"webview":value}));
                    if valid { println!("Native desktop smoke: passed"); *flow = ControlFlow::Exit; }
                    else { eprintln!("Native desktop smoke: failed"); std::process::exit(1); }
                    return;
                }
                Err(error) => { eprintln!("Native WebView result: {error}: {raw}"); std::process::exit(1); }
                _ => eprintln!("Native WebView waiting: {raw}"),
            }
        }
        if started.elapsed() > Duration::from_secs(20) {
            eprintln!("Native desktop smoke: WASM UI did not initialize within 20 seconds");
            std::process::exit(1);
        }
        if Instant::now() >= next_probe && !pending.swap(true, Ordering::Relaxed) {
            next_probe = Instant::now() + Duration::from_millis(200);
            let output = result.clone(); let in_flight = pending.clone();
            if let Err(error) = shell.webview.evaluate_script_with_callback(PROBE, move |value| {
                if let Ok(mut output) = output.lock() { *output = Some(value); }
                in_flight.store(false, Ordering::Relaxed);
            }) { eprintln!("Native WebView probe: {error}"); std::process::exit(1); }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn observed_probe(platform: ShellPlatform) -> Value {
        let origin = platform.entry_url().trim_end_matches("/index.html");
        json!({"ready":true,"url":platform.entry_url(),"title":crate::TITLE,"result":"오류1행 3열 행정어/금지어: 귀하",
            "exempt":"기관 승인 예외1행 3열", "status":"적용됨: 서울😀시 Rule Pack", "invalid":"Rule Pack 적용 실패:유효한 JSON 형식이 아닙니다.",
            "retained":true,"clear":"","empty":"검사 버튼을 누르면 결과가 여기에 표시됩니다.","focus":"input-text",
            "node":"undefined","require":"undefined","ipc":"undefined","csp":CSP,
            "scripts":[format!("{origin}/dist/krds_web_product.js"), format!("{origin}/dist/offline-wasm-bytes.js"), format!("{origin}/dist/offline-loader.js")],
            "resources":[format!("{origin}/dist/offline-loader.js")]})
    }
    #[test]
    fn probe_accepts_both_real_transport_forms_and_rejects_the_other_platform() {
        let size = LogicalSize::new(crate::WIDTH, crate::HEIGHT);
        for platform in [ShellPlatform::CustomScheme, ShellPlatform::Windows] {
            let observed = observed_probe(platform);
            assert!(validate(&observed, size, platform));
            let other = if platform == ShellPlatform::Windows {
                ShellPlatform::CustomScheme
            } else {
                ShellPlatform::Windows
            };
            assert!(!validate(&observed, size, other));
        }
    }
    #[test]
    fn smoke_cannot_pass_with_bad_utf16_positions_network_or_legacy_script() {
        let size = LogicalSize::new(crate::WIDTH, crate::HEIGHT);
        for platform in [ShellPlatform::CustomScheme, ShellPlatform::Windows] {
            for (key, bad_value) in [
                ("result", json!("1행 2열")),
                ("retained", json!(false)),
                ("ipc", json!("object")),
                ("node", json!("object")),
                ("focus", json!("clear-btn")),
                ("csp", json!("default-src *")),
                ("resources", json!(["https://example.test/app.js"])),
                (
                    "resources",
                    json!(["http://krds-offline.localhost/dist/legacy.js"]),
                ),
                ("scripts", json!([])),
                ("error", json!("TypeError: 한글😀")),
            ] {
                let mut observed = observed_probe(platform);
                observed[key] = bad_value;
                assert!(!validate(&observed, size, platform), "{platform:?}: {key}");
            }
            assert!(!validate(
                &observed_probe(platform),
                LogicalSize::new(640.0, 480.0),
                platform
            ));
        }
    }
}
