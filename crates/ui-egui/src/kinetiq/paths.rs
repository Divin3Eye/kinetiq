//! Where Kinetiq keeps its files: the assistant's workspace, artifacts, skills and MCP settings.

use std::path::{Path, PathBuf};

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}
/// `~/Documents/Kinetiq`: the assistant's working folder (its cwd; never the source tree).
pub fn workspace() -> PathBuf {
    let base = home().map(|h| h.join("Documents")).unwrap_or_else(std::env::temp_dir);
    base.join("Kinetiq")
}
/// `~/Documents/Kinetiq/Artifacts`: renders, frame sheets and files the assistant makes.
pub fn artifacts() -> PathBuf {
    workspace().join("Artifacts")
}
/// User skills, shared with Claude Code (`~/.claude/skills`).
pub fn skills() -> PathBuf {
    home().unwrap_or_default().join(".claude").join("skills")
}
/// Skills switched off in the Skills panel are parked here (Claude Code doesn't load them).
pub fn skills_disabled() -> PathBuf {
    home().unwrap_or_default().join(".claude").join("skills-disabled")
}
/// Claude Code's user config (MCP servers registered with `claude mcp add --scope user`).
pub fn claude_json() -> PathBuf {
    home().unwrap_or_default().join(".claude.json")
}
/// Claude Code's installed plugins list.
pub fn claude_plugins() -> PathBuf {
    home().unwrap_or_default().join(".claude").join("plugins").join("installed_plugins.json")
}
/// Kinetiq's own MCP server list (Plugins panel), passed to the assistant on start.
pub fn kinetiq_mcp() -> PathBuf {
    workspace().join(".kinetiq").join("mcp.json")
}

/// The folder holding `sidecar.mjs`: `KINETIQ_AGENT_DIR`, else `kinetiq/agent` found by walking up
/// from the executable (a source build runs from `target/release`), else next to the executable.
pub fn agent_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("KINETIQ_AGENT_DIR").map(PathBuf::from).filter(|d| d.join("sidecar.mjs").is_file()) {
        return Some(d);
    }
    let exe = std::env::current_exe().ok()?;
    let mut dir: Option<&Path> = exe.parent();
    while let Some(d) = dir {
        for cand in [d.join("kinetiq").join("agent"), d.join("agent")] {
            if cand.join("sidecar.mjs").is_file() {
                return Some(cand);
            }
        }
        dir = d.parent();
    }
    None
}
/// The automation CLI next to the app executable (`effectcraft-cli`, the MCP bridge).
pub fn cli() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let name = if cfg!(windows) { "effectcraft-cli.exe" } else { "effectcraft-cli" };
    let p = exe.parent()?.join(name);
    p.is_file().then_some(p)
}
