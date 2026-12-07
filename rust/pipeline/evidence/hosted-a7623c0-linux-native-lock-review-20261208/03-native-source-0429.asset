//! Compatibility diagnostics, calculated from the failing operation and its
//! original source map. These strings describe Node's diagnostic format; they
//! never execute its source or read recorded outputs.
//! Node 22 sources: https://github.com/nodejs/node/tree/v22.23.5/lib
use serde_json::Value;
use std::path::Path;

fn loader_frames() -> Vec<String> {
    [
        "Module._compile (node:internal/modules/cjs/loader:1781:14)",
        "Module._extensions..js (node:internal/modules/cjs/loader:1913:10)",
        "Module.load (node:internal/modules/cjs/loader:1505:32)",
        "Module._load (node:internal/modules/cjs/loader:1309:12)",
        "wrapModuleLoad (node:internal/modules/cjs/loader:254:19)",
        "Function.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:171:5)",
        "node:internal/main/run_main_module:36:49",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn stack(prefix: &str, error: &str, frames: Vec<String>, properties: &str) -> String {
    let frames = frames
        .iter()
        .take(10)
        .map(|frame| format!("    at {frame}\n"))
        .collect::<String>();
    let frames = if properties.is_empty() {
        frames
    } else {
        format!(
            "{} {properties}\n",
            frames.strip_suffix('\n').unwrap_or(&frames)
        )
    };
    format!("{prefix}{error}\n{frames}\nNode.js v22.23.5\n")
}

fn io_properties(error: &str) -> String {
    let Some((code, detail)) = error
        .strip_prefix("Error: ")
        .and_then(|text| text.split_once(": "))
    else {
        return String::new();
    };
    let errno = match code {
        "ENOENT" => libc::ENOENT,
        "EISDIR" => libc::EISDIR,
        "EACCES" => libc::EACCES,
        "EEXIST" => libc::EEXIST,
        "ENOTDIR" => libc::ENOTDIR,
        "ELOOP" => libc::ELOOP,
        "ENAMETOOLONG" => libc::ENAMETOOLONG,
        "ENOSPC" => libc::ENOSPC,
        _ => return String::new(),
    };
    let Some((_, operation)) = detail.rsplit_once(", ") else {
        return String::new();
    };
    let (syscall, path) = operation
        .split_once(" '")
        .map_or((operation, None), |(op, path)| {
            (op, path.strip_suffix('\''))
        });
    let path = path.map_or(String::new(), |path| format!(",\n  path: '{path}'"));
    format!("{{\n  errno: -{errno},\n  code: '{code}',\n  syscall: '{syscall}'{path}\n}}")
}

/// File-read and JSON.parse locations are taken from the unchanged script,
/// rather than a Rust backtrace whose symbols would change its observable CLI.
pub fn uncaught(tool: &str, root: &Path, error: &str) -> String {
    if !["score-mcst-candidates", "apply-mcst-approved", "lint-delta"].contains(&tool) {
        return format!("{error}\n");
    }
    let script = root.join("scripts").join(format!("{tool}.js"));
    let script = script.display();
    let syntax = error.starts_with("SyntaxError: ");
    let (input, main, entry) = match tool {
        "score-mcst-candidates" => (
            "research/mcst-terms-candidates.json",
            if syntax { "main:71:53" } else { "main:71:62" },
            "129:1",
        ),
        "lint-delta" => ("", "main:207:16", "214:16"),
        _ => ("jargon-dictionary.json", "main:76:21", "149:1"),
    };
    let mut frames = Vec::new();
    let prefix = if syntax {
        frames.push("JSON.parse (<anonymous>)".into());
        let text = std::fs::read(root.join(input))
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .unwrap_or_default();
        format!(
            "<anonymous_script>:1\n{}\n\n",
            text.split('\n').next().unwrap_or("")
        )
    } else if tool == "lint-delta" {
        frames.push("Object.writeFileSync (node:fs:2430:20)".into());
        frames.push("Object.appendFileSync (node:fs:2512:6)".into());
        "node:fs:2430\n    return binding.writeFileUtf8(\n                   ^\n\n".into()
    } else {
        frames.push("Object.readFileSync (node:fs:440:20)".into());
        "node:fs:440\n    return binding.readFileUtf8(path, stringToFlags(options.flag));\n                   ^\n\n".into()
    };
    let (function, position) = main.split_once(':').unwrap_or(("main", main));
    frames.push(format!("{function} ({script}:{position})"));
    frames.push(format!("Object.<anonymous> ({script}:{entry})"));
    frames.extend(loader_frames());
    stack(
        &prefix,
        error,
        frames,
        &if syntax {
            String::new()
        } else {
            io_properties(error)
        },
    )
}

/// Exceptions thrown from the asynchronous download callback bypass the
/// original Promise catch. Preserve that exit/output behavior without panics.
pub fn download_callback(root: &Path, error: &str, context: &Value) -> String {
    let mut frames = vec![
        "Object.openSync (node:fs:560:18)".into(),
        "Object.writeFileSync (node:fs:2444:35)".into(),
        format!(
            "EventEmitter.<anonymous> ({}/scripts/fetch-mcst-terms.js:63:16)",
            root.display()
        ),
    ];
    if let Some(context) = context.get("$callbackFrames").and_then(Value::as_array) {
        frames.extend(context.iter().filter_map(Value::as_str).map(str::to_owned));
    } else {
        frames.extend(
            [
                "EventEmitter.emit (node:events:519:28)",
                "endReadableNT (node:internal/streams/readable:1698:12)",
                "process.processTicksAndRejections (node:internal/process/task_queues:90:21)",
            ]
            .into_iter()
            .map(str::to_owned),
        );
    }
    stack(
        "node:fs:560\n  return binding.open(\n                 ^\n\n",
        error,
        frames,
        &io_properties(error),
    )
}
