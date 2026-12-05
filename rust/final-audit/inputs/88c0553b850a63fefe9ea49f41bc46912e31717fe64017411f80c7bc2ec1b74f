//! Native replacements for the two shared site synchronization tools.
#![forbid(unsafe_code)]
mod js;
pub mod nav;
pub mod prompts;

use std::path::Path;

/// Run a tool against the supplied working/site root, preserving its CLI streams and status.
pub fn run_tool(name: &str, args: &[String], root: &Path) -> Result<(String, String, i32), String> {
    match name
        .trim_end_matches(".js")
        .rsplit('/')
        .next()
        .unwrap_or(name)
    {
        "sync-site-nav" => nav::run(args, root),
        "sync-prompts" => prompts::run(root),
        _ => Err(format!("unknown common tool: {name}")),
    }
}
