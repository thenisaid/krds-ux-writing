//! Linux proof bindings; production callers use native_support directly.

/// The original launcher uses execve on the current Linux host. Check its
/// aggregate argv/environment budget and its per-string kernel limit.
#[cfg(target_os = "linux")]
fn exceeds_argv_budget(input: &serde_json::Value) -> Result<bool, String> {
    use std::os::unix::ffi::OsStrExt;
    // SAFETY: sysconf reads process limits, takes no pointers and has no mutable
    // input. Its negative error sentinel is checked before integer conversion.
    let (arg_max, page_size) = unsafe {
        (
            libc::sysconf(libc::_SC_ARG_MAX),
            libc::sysconf(libc::_SC_PAGESIZE),
        )
    };
    let arg_max = usize::try_from(arg_max).map_err(|_| "Linux ARG_MAX unavailable")?;
    let page_size = usize::try_from(page_size).map_err(|_| "Linux page size unavailable")?;
    let environment: Vec<_> = std::env::vars_os().collect();
    let env_bytes: usize = environment
        .iter()
        .map(|(name, value)| name.as_bytes().len() + value.as_bytes().len() + 2)
        .sum();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("native-support root missing")?;
    let script = root
        .join("reference/runs")
        .join(input["id"].as_str().ok_or("Invalid fixture id")?)
        .join("scripts/switch-ai-mode.sh");
    for step in input["steps"].as_array().into_iter().flatten() {
        let args: Vec<_> = step
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .collect();
        if args.iter().any(|arg| arg.len() >= page_size * 32) {
            return Ok(true);
        }
        let argv_bytes = "bash".len()
            + 1
            + script.as_os_str().as_bytes().len()
            + 1
            + args.iter().map(|arg| arg.len() + 1).sum::<usize>();
        let pointers = (args.len() + 2 + environment.len()) * std::mem::size_of::<usize>();
        if argv_bytes
            .saturating_add(env_bytes)
            .saturating_add(pointers)
            > arg_max
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Port of the unchanged `switchAi` on its actual Linux execution host.
pub fn switch_ai(input: serde_json::Value) -> Result<serde_json::Value, String> {
    if !cfg!(target_os = "linux") {
        return Err("Linux original process profile requires a Linux host".into());
    }
    #[cfg(target_os = "linux")]
    if exceeds_argv_budget(&input)? {
        return Err("spawnSync bash E2BIG".into());
    }
    native_support::port::switch_ai(&input)
}

#[cfg(test)]
#[path = "../tests/profile/port_tests.rs"]
mod tests;
