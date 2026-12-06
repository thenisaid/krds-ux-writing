//! Read native screen geometry and qualify an ephemeral CI display.
//! Product sizes and smoke assertions remain independent of this controller.
use crate::Result;
use serde_json::Value;

#[cfg(any(target_os = "macos", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mode {
    width: usize,
    height: usize,
    identifier: i32,
    usable: bool,
}

#[cfg(any(target_os = "macos", test))]
fn candidates(modes: &[Mode], width: f64, height: f64) -> Vec<usize> {
    let mut indices: Vec<_> = modes
        .iter()
        .enumerate()
        .filter(|(_, mode)| {
            mode.usable && mode.width as f64 >= width && mode.height as f64 >= height
        })
        .map(|(index, _)| index)
        .collect();
    indices.sort_by_key(|&index| {
        let mode = modes[index];
        (
            mode.width.saturating_mul(mode.height),
            mode.width,
            mode.height,
            mode.identifier,
        )
    });
    indices
}

#[cfg(any(target_os = "macos", test))]
fn hosted_guard(
    github_actions: Option<&str>,
    ci: Option<&str>,
    os: Option<&str>,
    run: Option<&str>,
) -> Result<bool> {
    if github_actions != Some("true") {
        return Ok(false);
    }
    if ci == Some("true")
        && os == Some("macOS")
        && run.is_some_and(|run| !run.is_empty() && run.bytes().all(|b| b.is_ascii_digit()))
    {
        Ok(true)
    } else {
        Err("display qualification requires an actual macOS GitHub Actions CI job".into())
    }
}

#[cfg(not(target_os = "macos"))]
pub fn snapshot() -> Result<Value> {
    Err("native display snapshots require macOS".into())
}

#[cfg(target_os = "macos")]
pub fn snapshot() -> Result<Value> {
    native::snapshot()
}

#[cfg(target_os = "macos")]
pub(crate) use native::HostedDisplay;

#[cfg(target_os = "macos")]
mod native {
    use super::*;
    use crate::{
        files,
        runner::{Runner, output_json},
    };
    use objc2::{class, msg_send, rc::autoreleasepool, runtime::AnyObject};
    use objc2_foundation::NSRect;
    use serde_json::json;
    use std::{
        ffi::c_void,
        fs,
        path::{Path, PathBuf},
        ptr,
        time::Duration,
    };

    type Ref = *const c_void;
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayCopyDisplayMode(display: u32) -> Ref;
        fn CGDisplayCopyAllDisplayModes(display: u32, options: Ref) -> Ref;
        fn CGDisplayModeGetWidth(mode: Ref) -> usize;
        fn CGDisplayModeGetHeight(mode: Ref) -> usize;
        fn CGDisplayModeGetIODisplayModeID(mode: Ref) -> i32;
        fn CGDisplayModeIsUsableForDesktopGUI(mode: Ref) -> bool;
        fn CGDisplaySetDisplayMode(display: u32, mode: Ref, options: Ref) -> i32;
        fn CGDisplayModeRelease(mode: Ref);
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFArrayGetCount(array: Ref) -> isize;
        fn CFArrayGetValueAtIndex(array: Ref, index: isize) -> Ref;
        fn CFRelease(value: Ref);
    }
    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {}

    struct OwnedMode(Ref);
    impl Drop for OwnedMode {
        fn drop(&mut self) {
            // SAFETY: CopyDisplayMode transfers one retained mode reference;
            // this owner releases it exactly once after every synchronous use.
            unsafe { CGDisplayModeRelease(self.0) }
        }
    }
    struct OwnedModes(Ref);
    impl Drop for OwnedModes {
        fn drop(&mut self) {
            // SAFETY: CopyAllDisplayModes transfers one nonnull CFArray
            // reference. All borrowed mode entries are used before this drop.
            unsafe { CFRelease(self.0) }
        }
    }

    fn mode_info(mode: Ref) -> Mode {
        // SAFETY: Callers pass a nonnull live mode owned by CopyDisplayMode
        // or borrowed from a live retained CopyAllDisplayModes array.
        unsafe {
            Mode {
                width: CGDisplayModeGetWidth(mode),
                height: CGDisplayModeGetHeight(mode),
                identifier: CGDisplayModeGetIODisplayModeID(mode),
                usable: CGDisplayModeIsUsableForDesktopGUI(mode),
            }
        }
    }

    fn frame(rect: NSRect) -> Value {
        json!({"x":rect.origin.x,"y":rect.origin.y,
            "width":rect.size.width,"height":rect.size.height})
    }

    pub(super) fn snapshot() -> Result<Value> {
        autoreleasepool(|_| {
            // SAFETY: The dedicated CLI invokes this on its main thread.
            // NSScreen.screens returns a live NSArray in this autorelease pool;
            // index zero is checked and all Objective-C objects stay within it.
            // AppKit declares frame/visibleFrame as NSRect and NSScreenNumber
            // as NSNumber. Only copied scalar JSON values leave this block.
            let (screen_frame, visible, display, screens): (NSRect, NSRect, u32, usize) = unsafe {
                let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
                if screens.is_null() {
                    return Err("AppKit returned no screen array".into());
                }
                let count: usize = msg_send![screens, count];
                if count == 0 {
                    return Err("AppKit returned no native display".into());
                }
                let screen: *mut AnyObject = msg_send![screens, objectAtIndex:0usize];
                if screen.is_null() {
                    return Err("AppKit returned a null primary screen".into());
                }
                let key: *mut AnyObject =
                    msg_send![class!(NSString), stringWithUTF8String:c"NSScreenNumber".as_ptr()];
                let description: *mut AnyObject = msg_send![screen, deviceDescription];
                if key.is_null() || description.is_null() {
                    return Err("native screen description missing".into());
                }
                let number: *mut AnyObject = msg_send![description, objectForKey:key];
                if number.is_null() {
                    return Err("native screen number missing".into());
                }
                (
                    msg_send![screen, frame],
                    msg_send![screen, visibleFrame],
                    msg_send![number, unsignedIntValue],
                    count,
                )
            };
            if ![
                screen_frame.size.width,
                screen_frame.size.height,
                visible.size.width,
                visible.size.height,
            ]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
            {
                return Err("native display geometry is invalid".into());
            }
            Ok(
                json!({"schema":"krds/macos-display-snapshot@1","display_id":display,
                "screens":screens,"frame":frame(screen_frame),"visibleFrame":frame(visible)}),
            )
        })
    }

    fn observed(source: &Path, runner: &mut Runner, name: &str) -> Result<Value> {
        let executable = std::env::current_exe().map_err(|e| e.to_string())?;
        let output = runner.run(
            name,
            &files::p(&executable)?,
            &["macos-display-snapshot".into()],
            source,
        )?;
        output_json(&output)
    }

    pub(crate) struct HostedDisplay {
        display: u32,
        original: OwnedMode,
        changed: bool,
        out: PathBuf,
    }

    impl HostedDisplay {
        pub(crate) fn prepare(source: &Path, runner: &mut Runner) -> Result<Option<Self>> {
            if !hosted_guard(
                std::env::var("GITHUB_ACTIONS").ok().as_deref(),
                std::env::var("CI").ok().as_deref(),
                std::env::var("RUNNER_OS").ok().as_deref(),
                std::env::var("GITHUB_RUN_ID").ok().as_deref(),
            )? {
                return Ok(None);
            }
            let initial = observed(source, runner, "native CI display before GUI qualification")?;
            // SAFETY: CoreGraphics getters have no pointer arguments. The
            // returned copied mode is owned until restoration and final drop.
            let (display, original) = unsafe {
                let display = CGMainDisplayID();
                let mode = CGDisplayCopyDisplayMode(display);
                if mode.is_null() {
                    return Err("CoreGraphics returned no current display mode".into());
                }
                (display, OwnedMode(mode))
            };
            if initial["display_id"] != display {
                return Err(
                    "AppKit primary display does not match the CoreGraphics main display".into(),
                );
            }
            let mut guard = Self {
                display,
                original,
                changed: false,
                out: runner.out.clone(),
            };
            let original_info = mode_info(guard.original.0);
            let mut report = json!({"schema":"krds/macos-ci-display@1","passed":false,
                "scope":"ephemeral GitHub Actions macOS job only; original mode restored after GUI",
                "required_visible":{"width":1000,"height":760},"initial":initial,
                "original_mode":{"width":original_info.width,"height":original_info.height,"id":original_info.identifier},
                "attempts":[],"changed":false});
            if fits(&initial) {
                report["passed"] = true.into();
                report["selected"] = initial;
                files::json(&runner.out.join("macos-display.json"), &report)?;
                return Ok(Some(guard));
            }
            // SAFETY: options must be null per CGDirectDisplay.h. A nonnull
            // copied array is retained by OwnedModes through all entry reads.
            let modes = unsafe { CGDisplayCopyAllDisplayModes(display, ptr::null()) };
            if modes.is_null() {
                return Err("CoreGraphics returned no display modes".into());
            }
            let modes = OwnedModes(modes);
            // SAFETY: The live CFArray is retained above and its count gives
            // the range used by every subsequent indexed element read.
            let count = unsafe { CFArrayGetCount(modes.0) };
            let mut raw_modes = Vec::new();
            let mut available = Vec::new();
            for index in 0..count {
                // SAFETY: index is in the retained array's checked range.
                let mode = unsafe { CFArrayGetValueAtIndex(modes.0, index) };
                if !mode.is_null() {
                    raw_modes.push(mode);
                    available.push(mode_info(mode));
                }
            }
            report["available_modes"] = json!(
                available
                    .iter()
                    .map(|m| json!({
                "width":m.width,"height":m.height,"id":m.identifier,"usable":m.usable}))
                    .collect::<Vec<_>>()
            );
            let width = 1000.0 + initial["frame"]["width"].as_f64().unwrap_or(0.0)
                - initial["visibleFrame"]["width"].as_f64().unwrap_or(0.0);
            let height = 760.0 + initial["frame"]["height"].as_f64().unwrap_or(0.0)
                - initial["visibleFrame"]["height"].as_f64().unwrap_or(0.0);
            for index in candidates(&available, width, height) {
                guard.changed = true;
                // SAFETY: This is an explicitly qualified ephemeral CI job.
                // The selected existing mode remains retained by modes; null
                // options are required. guard restores the owned original.
                let status =
                    unsafe { CGDisplaySetDisplayMode(display, raw_modes[index], ptr::null()) };
                let mode = available[index];
                let mut attempt = json!({"width":mode.width,"height":mode.height,"id":mode.identifier,"status":status});
                if status == 0 {
                    std::thread::sleep(Duration::from_millis(200));
                    // A fresh process avoids AppKit's cached NSScreen array.
                    let current = observed(
                        source,
                        runner,
                        "fresh native CI visible frame after mode selection",
                    )?;
                    attempt["observed"] = current.clone();
                    if fits(&current) && current["display_id"] == display {
                        report["attempts"]
                            .as_array_mut()
                            .ok_or("display attempts missing")?
                            .push(attempt);
                        report["passed"] = true.into();
                        report["changed"] = true.into();
                        report["selected"] = current;
                        files::json(&runner.out.join("macos-display.json"), &report)?;
                        return Ok(Some(guard));
                    }
                }
                report["attempts"]
                    .as_array_mut()
                    .ok_or("display attempts missing")?
                    .push(attempt);
            }
            files::json(&runner.out.join("macos-display.json"), &report)?;
            Err("no existing CI display mode has a native visible frame of at least 1000x760; original product geometry assertion remains required".into())
        }

        pub(crate) fn restore(&mut self, source: &Path, runner: &mut Runner) -> Result<()> {
            let status = if self.changed {
                // SAFETY: This restores the same display's retained original
                // mode. No permanent configuration API is used.
                unsafe { CGDisplaySetDisplayMode(self.display, self.original.0, ptr::null()) }
            } else {
                0
            };
            let after = observed(source, runner, "native CI display restoration")?;
            // SAFETY: The copied current mode is a new retained CoreGraphics
            // value and is released by its temporary owner after this read.
            let restored = unsafe { CGDisplayCopyDisplayMode(self.display) };
            if restored.is_null() {
                return Err("display restoration returned no current mode".into());
            }
            let restored = OwnedMode(restored);
            let current = mode_info(restored.0);
            let original = mode_info(self.original.0);
            let passed = status == 0 && current == original;
            files::json(
                &runner.out.join("macos-display-restoration.json"),
                &json!({
                "schema":"krds/macos-ci-display-restoration@1","passed":passed,
                "status":status,"original_id":original.identifier,"current_id":current.identifier,"after":after}),
            )?;
            if !passed {
                return Err("CI display did not restore its exact original mode".into());
            }
            self.changed = false;
            Ok(())
        }
    }

    fn fits(snapshot: &Value) -> bool {
        snapshot["visibleFrame"]["width"]
            .as_f64()
            .is_some_and(|n| n >= 1000.0)
            && snapshot["visibleFrame"]["height"]
                .as_f64()
                .is_some_and(|n| n >= 760.0)
    }

    impl Drop for HostedDisplay {
        fn drop(&mut self) {
            if self.changed {
                // SAFETY: Error unwinding still owns the original retained
                // display mode. Restore it before releasing that reference.
                let status =
                    unsafe { CGDisplaySetDisplayMode(self.display, self.original.0, ptr::null()) };
                let report = json!({"schema":"krds/macos-ci-display-error-restoration@1","status":status,"passed":status==0});
                if let Ok(bytes) = serde_json::to_vec_pretty(&report) {
                    let _ = fs::write(self.out.join("macos-display-error-restoration.json"), bytes);
                }
                if status != 0 {
                    eprintln!("CI display restoration failed: {status}");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_mutation_requires_all_ephemeral_macos_job_fields() {
        assert!(!hosted_guard(None, Some("true"), Some("macOS"), Some("123")).unwrap());
        assert!(!hosted_guard(Some("false"), Some("true"), Some("macOS"), Some("123")).unwrap());
        assert!(hosted_guard(Some("true"), Some("true"), Some("macOS"), Some("123")).unwrap());
        for fields in [
            (Some("false"), Some("macOS"), Some("123")),
            (Some("true"), Some("Linux"), Some("123")),
            (Some("true"), Some("macOS"), None),
            (Some("true"), Some("macOS"), Some("")),
            (Some("true"), Some("macOS"), Some("abc")),
        ] {
            assert!(hosted_guard(Some("true"), fields.0, fields.1, fields.2).is_err());
        }
    }

    #[test]
    fn mode_selection_accounts_for_visible_insets_and_retains_exact_bounds() {
        let modes = [
            Mode {
                width: 1024,
                height: 768,
                identifier: 1,
                usable: true,
            },
            Mode {
                width: 1280,
                height: 960,
                identifier: 2,
                usable: true,
            },
            Mode {
                width: 1280,
                height: 900,
                identifier: 3,
                usable: true,
            },
            Mode {
                width: 1920,
                height: 1080,
                identifier: 4,
                usable: true,
            },
            Mode {
                width: 1200,
                height: 900,
                identifier: 5,
                usable: false,
            },
        ];
        // A 768-point screen with 684 visible points needs at least 844;
        // eligible modes retain the requested 760-point product window.
        assert_eq!(candidates(&modes, 1000.0, 760.0 + 84.0), [2, 1, 3]);
        assert!(candidates(&modes, 2000.0, 844.0).is_empty());
        assert!(candidates(&modes, 1000.0, 1200.0).is_empty());
    }
}
