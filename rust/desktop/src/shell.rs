use std::{borrow::Cow, error::Error, rc::Rc};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopWindowTarget},
    window::{Window, WindowBuilder},
};
use wry::{
    NewWindowResponse, WebView, WebViewBuilder,
    http::{Response, StatusCode, header},
};

use crate::{ENTRY_URL, HEIGHT, MIN_HEIGHT, MIN_WIDTH, TITLE, WIDTH};

/// The only bytes available to the renderer are these embedded offline assets.
/// The parent supplies the Rust offline bundle; no filesystem or server is exposed.
pub fn asset(path: &str) -> Option<(&'static str, &'static [u8])> {
    match path {
        "/index.html" => Some((
            "text/html; charset=utf-8",
            include_bytes!(concat!(env!("KRDS_DESKTOP_EMBEDDED_ASSETS"), "/index.html")),
        )),
        "/dist/offline-loader.js" => Some((
            "text/javascript; charset=utf-8",
            include_bytes!(concat!(
                env!("KRDS_DESKTOP_EMBEDDED_ASSETS"),
                "/dist/offline-loader.js"
            )),
        )),
        "/dist/offline-wasm-bytes.js" => Some((
            "text/javascript; charset=utf-8",
            include_bytes!(concat!(
                env!("KRDS_DESKTOP_EMBEDDED_ASSETS"),
                "/dist/offline-wasm-bytes.js"
            )),
        )),
        "/dist/krds_web_product.js" => Some((
            "text/javascript; charset=utf-8",
            include_bytes!(concat!(
                env!("KRDS_DESKTOP_EMBEDDED_ASSETS"),
                "/dist/krds_web_product.js"
            )),
        )),
        "/dist/krds_web_product_bg.wasm" => Some((
            "application/wasm",
            include_bytes!(concat!(
                env!("KRDS_DESKTOP_EMBEDDED_ASSETS"),
                "/dist/krds_web_product_bg.wasm"
            )),
        )),
        _ => None,
    }
}

pub struct Shell {
    pub webview: WebView,
    pub window: Rc<Window>,
}

#[cfg(any(target_os = "windows", target_os = "macos", test))]
fn content_sizes_for_outer(
    scale: f64,
    frame: (u32, u32),
) -> Result<(LogicalSize<f64>, LogicalSize<f64>), Box<dyn Error>> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err("Invalid Windows DPI scale".into());
    }
    let convert = |width: f64, height: f64| -> Result<LogicalSize<f64>, Box<dyn Error>> {
        let outer = LogicalSize::new(width, height).to_physical::<u32>(scale);
        let width = outer
            .width
            .checked_sub(frame.0)
            .filter(|n| *n > 0)
            .ok_or("Windows frame exceeds window width")?;
        let height = outer
            .height
            .checked_sub(frame.1)
            .filter(|n| *n > 0)
            .ok_or("Windows frame exceeds window height")?;
        Ok(tao::dpi::PhysicalSize::new(width, height).to_logical(scale))
    };
    Ok((convert(WIDTH, HEIGHT)?, convert(MIN_WIDTH, MIN_HEIGHT)?))
}

#[cfg(target_os = "macos")]
fn frame_insets(window: &Window, _scale: f64) -> Result<(u32, u32), Box<dyn Error>> {
    let outer = window.outer_size();
    let content = window.inner_size();
    Ok((
        outer
            .width
            .checked_sub(content.width)
            .ok_or("Invalid native window frame width")?,
        outer
            .height
            .checked_sub(content.height)
            .ok_or("Invalid native window frame height")?,
    ))
}

#[cfg(target_os = "windows")]
fn frame_insets(window: &Window, scale: f64) -> Result<(u32, u32), Box<dyn Error>> {
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::{
        Foundation::{HWND, RECT},
        UI::{
            HiDpi::AdjustWindowRectExForDpi,
            WindowsAndMessaging::{
                GWL_EXSTYLE, GWL_STYLE, GetMenu, GetWindowLongPtrW, WINDOW_EX_STYLE, WINDOW_STYLE,
            },
        },
    };
    let hwnd = HWND(window.hwnd() as *mut std::ffi::c_void);
    let mut rect = RECT::default();
    // SAFETY: The live Tao window is queried on its owning event-loop thread.
    // Style/menu reads do not retain pointers. AdjustWindowRectExForDpi writes
    // only this initialized stack RECT, valid throughout the synchronous call.
    unsafe {
        AdjustWindowRectExForDpi(
            &mut rect,
            WINDOW_STYLE(GetWindowLongPtrW(hwnd, GWL_STYLE) as u32),
            !GetMenu(hwnd).is_invalid(),
            WINDOW_EX_STYLE(GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32),
            (scale * 96.0).round() as u32,
        )?;
    }
    Ok((
        (rect.right - rect.left).try_into()?,
        (rect.bottom - rect.top).try_into()?,
    ))
}

#[cfg(target_os = "windows")]
pub(crate) fn refresh_minimum(window: &Window, scale: f64) -> Result<(), Box<dyn Error>> {
    let (_, minimum) = content_sizes_for_outer(scale, frame_insets(window, scale)?)?;
    window.set_min_inner_size(Some(minimum));
    Ok(())
}

pub fn create_window(event_loop: &EventLoopWindowTarget<()>) -> Result<Shell, Box<dyn Error>> {
    let builder = WindowBuilder::new()
        .with_title(TITLE)
        .with_inner_size(LogicalSize::new(WIDTH, HEIGHT))
        .with_min_inner_size(LogicalSize::new(MIN_WIDTH, MIN_HEIGHT));
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let builder = builder.with_visible(false);
    let window = Rc::new(builder.build(event_loop)?);
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        // Electron's default useContentSize=false gives outer dimensions.
        // Tao accepts inner sizes; subtract the actual frame at the active DPI.
        let scale = window.scale_factor();
        let (content, minimum) = content_sizes_for_outer(scale, frame_insets(&window, scale)?)?;
        window.set_min_inner_size(Some(minimum));
        window.set_inner_size(content);
    }
    let title_window = window.clone();
    let builder = WebViewBuilder::new()
        .with_custom_protocol("krds-offline".into(), move |_, request| {
            let allowed_method = request.method() == "GET" || request.method() == "HEAD";
            let found = allowed_method.then(|| asset(request.uri().path())).flatten();
            let (status, mime, bytes) = if let Some((mime, bytes)) = found {
                (StatusCode::OK, mime, if request.method() == "HEAD" { &[][..] } else { bytes })
            } else {
                (StatusCode::NOT_FOUND, "text/plain; charset=utf-8", &b"Not found"[..])
            };
            let mut response = Response::new(Cow::Borrowed(bytes));
            *response.status_mut() = status;
            response.headers_mut().insert(header::CONTENT_TYPE, header::HeaderValue::from_static(mime));
            // WKWebView's custom-scheme module transport uses CORS. The assets
            // contain no private data and cannot invoke native APIs.
            response.headers_mut().insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, header::HeaderValue::from_static("*"));
            response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, header::HeaderValue::from_static(
                "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self'; connect-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none';"
            ));
            response
        })
        .with_navigation_handler(|target| crate::is_allowed_shell_navigation(&target))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_document_title_changed_handler(move |title| title_window.set_title(&title))
        .with_devtools(false)
        .with_url(ENTRY_URL);

    // Keep Wry's documented HTTP mapping explicit. These URLs are intercepted
    // locally by WebView2; the renderer still has connect-src 'none'.
    #[cfg(target_os = "windows")]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        builder.with_https_scheme(false)
    };

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let webview = builder.build(window.as_ref())?;
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window.default_vbox().ok_or("GTK window has no container")?;
        builder.build_gtk(vbox)?
    };
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    window.set_visible(true);
    Ok(Shell { webview, window })
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new();
    let mut shell = Some(create_window(&event_loop)?);
    event_loop.run(move |event, _target, flow| {
        *flow = ControlFlow::Wait;
        match event {
            #[cfg(target_os = "windows")]
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { scale_factor, .. },
                window_id,
                ..
            } if shell.as_ref().is_some_and(|s| s.window.id() == window_id) => {
                if let Some(shell) = &shell
                    && let Err(error) = refresh_minimum(&shell.window, scale_factor)
                {
                    eprintln!("Windows minimum size: {error}");
                    *flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
                ..
            } if shell
                .as_ref()
                .is_some_and(|shell| shell.window.id() == window_id) =>
            {
                shell = None;
                #[cfg(not(target_os = "macos"))]
                {
                    *flow = ControlFlow::Exit;
                }
            }
            #[cfg(target_os = "macos")]
            Event::Reopen { .. } if shell.is_none() => match create_window(_target) {
                Ok(window) => shell = Some(window),
                Err(error) => {
                    eprintln!("{error}");
                    *flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn macos_sizes_preserve_the_measured_electron_outer_and_minimum_bounds() {
        // The actual original Electron 44 process records 1000x760 outer,
        // 1000x728 content, and 640x480 minimum on this macOS titlebar.
        for scale in [1.0, 2.0] {
            let frame = (0, (32.0 * scale) as u32);
            let (content, minimum) = content_sizes_for_outer(scale, frame).unwrap();
            assert_eq!((content.width, content.height), (1000.0, 728.0));
            assert_eq!((minimum.width, minimum.height), (640.0, 448.0));
            assert_eq!(content.height + f64::from(frame.1) / scale, HEIGHT);
            assert_eq!(minimum.height + f64::from(frame.1) / scale, MIN_HEIGHT);
        }
    }
    #[test]
    fn windows_sizes_preserve_outer_bounds_and_minimum_at_each_dpi() {
        for (scale, frame, expected_content, expected_minimum) in [
            (1.0, (16, 39), (984, 721), (624, 441)),
            (1.25, (20, 49), (1230, 901), (780, 551)),
            (2.0, (32, 78), (1968, 1442), (1248, 882)),
        ] {
            let (content, minimum) = content_sizes_for_outer(scale, frame).unwrap();
            let content = content.to_physical::<u32>(scale);
            let minimum = minimum.to_physical::<u32>(scale);
            assert_eq!((content.width, content.height), expected_content);
            assert_eq!((minimum.width, minimum.height), expected_minimum);
            assert_eq!(content.width + frame.0, (WIDTH * scale).round() as u32);
            assert_eq!(content.height + frame.1, (HEIGHT * scale).round() as u32);
            assert_eq!(minimum.width + frame.0, (MIN_WIDTH * scale).round() as u32);
            assert_eq!(
                minimum.height + frame.1,
                (MIN_HEIGHT * scale).round() as u32
            );
        }
    }
    #[test]
    fn invalid_scale_or_frame_cannot_produce_wrapped_window_sizes() {
        for scale in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(content_sizes_for_outer(scale, (16, 39)).is_err());
        }
        assert!(content_sizes_for_outer(1.0, (640, 39)).is_err());
        assert!(content_sizes_for_outer(1.0, (16, 480)).is_err());
    }
}
