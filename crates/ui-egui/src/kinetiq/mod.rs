//! Kinetiq additions: the in-app AI assistant (Claude Agent SDK sidecar driving this window over
//! its loopback control channel + MCP bridge) and the AI Chat, Skills, Plugins and Artifacts panels.
//! Kept in one module so upstream EffectCraft merges stay easy. Desktop only (the sidecar is a
//! local Node process); on the web build the panels say so.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU16, Ordering};

pub mod paths;
#[cfg(not(target_arch = "wasm32"))]
pub mod agent;
pub mod panels;

static AGENT_PORT: AtomicU16 = AtomicU16::new(0);
static STARTED: OnceLock<()> = OnceLock::new();

/// The loopback control-channel port the assistant bridges to (KINETIQ_AGENT_PORT, default 9888).
pub fn default_agent_port() -> u16 {
    std::env::var("KINETIQ_AGENT_PORT").ok().and_then(|v| v.parse().ok()).filter(|p| *p > 0).unwrap_or(9888)
}
/// Called by the desktop app once its control server is listening.
pub fn set_agent_port(port: u16) {
    AGENT_PORT.store(port, Ordering::Relaxed);
    let _ = STARTED.set(());
}
/// The port, if this window has a control channel the assistant can use.
pub fn agent_port() -> Option<u16> {
    match AGENT_PORT.load(Ordering::Relaxed) {
        0 => None,
        p => Some(p),
    }
}
