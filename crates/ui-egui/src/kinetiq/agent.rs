//! The assistant process: `node kinetiq/agent/sidecar.mjs <config>` (Claude Agent SDK), spoken to
//! in JSON lines over stdin/stdout. One process per window, started on the first message. A reader
//! thread turns its events into [`ChatEntry`]s and asks egui for a repaint.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::{Value, json};

use super::paths;

/// One line of the conversation as shown in the AI Chat panel.
#[derive(Clone, Debug, PartialEq)]
pub enum ChatEntry {
    User(String),
    /// Assistant text (streamed deltas are appended to the last one).
    Assistant(String),
    /// A tool the assistant called: (name, short input), then whether it worked and a summary.
    Tool { id: String, name: String, input: String, result: Option<(bool, String)> },
    /// Status / errors from the assistant process.
    Note(String),
}

#[derive(Default)]
pub struct Chat {
    pub entries: Vec<ChatEntry>,
    pub busy: bool,
    pub ready: bool,
    pub model: String,
    pub last_cost: Option<f64>,
    /// The last assistant entry is still receiving deltas.
    streaming: bool,
}

struct Proc {
    child: Child,
    stdin: ChildStdin,
}

fn chat_cell() -> &'static Arc<Mutex<Chat>> {
    static C: OnceLock<Arc<Mutex<Chat>>> = OnceLock::new();
    C.get_or_init(|| Arc::new(Mutex::new(Chat::default())))
}
fn proc_cell() -> &'static Mutex<Option<Proc>> {
    static P: OnceLock<Mutex<Option<Proc>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(None))
}
/// Run `f` with the chat state.
pub fn with_chat<R>(f: impl FnOnce(&mut Chat) -> R) -> R {
    let mut c = chat_cell().lock().unwrap_or_else(|e| e.into_inner());
    f(&mut c)
}

fn note(text: impl Into<String>) {
    with_chat(|c| c.entries.push(ChatEntry::Note(text.into())));
}

/// The sidecar's start-up config: the MCP bridge to this window, the workspace and extra servers.
fn config() -> Result<Value, String> {
    let port = super::agent_port().ok_or("this window has no control channel for the assistant")?;
    let cli = paths::cli().ok_or("effectcraft-cli was not found next to the app (build it with cargo build -p effectcraft-cli)")?;
    let ws = paths::workspace();
    let art = paths::artifacts();
    let _ = std::fs::create_dir_all(&art);
    let extra = std::fs::read_to_string(paths::kinetiq_mcp()).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    let p = |p: &std::path::Path| p.to_string_lossy().replace('\\', "/");
    Ok(json!({
        "cwd": p(&ws),
        "artifactsDir": p(&art),
        "mcp": {
            "command": p(&cli),
            "args": ["mcp", "--bridge", port.to_string(),
                     "--automation-read-root", p(&ws), "--automation-write-root", p(&ws)]
        },
        "extraMcp": extra.and_then(|v| v.get("servers").cloned()).unwrap_or(json!({})),
    }))
}

fn spawn(ctx: &egui::Context) -> Result<Proc, String> {
    let dir = paths::agent_dir().ok_or("the assistant (kinetiq/agent/sidecar.mjs) was not found")?;
    if !dir.join("node_modules").is_dir() {
        return Err(format!("run `npm install` in {} first", dir.display()));
    }
    let cfg = config()?;
    let _ = std::fs::create_dir_all(paths::workspace());
    let mut cmd = Command::new("node");
    cmd.arg(dir.join("sidecar.mjs")).arg(cfg.to_string()).current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().map_err(|e| format!("couldn't start Node.js for the assistant ({e}); is Node 18+ installed and on PATH?"))?;
    let stdin = child.stdin.take().ok_or("no stdin")?;
    let stdout = child.stdout.take().ok_or("no stdout")?;
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                handle(&v);
                ctx.request_repaint();
            }
        }
        with_chat(|c| {
            c.busy = false;
            c.ready = false;
            c.entries.push(ChatEntry::Note("The assistant stopped.".into()));
        });
        ctx.request_repaint();
    });
    Ok(Proc { child, stdin })
}

fn handle(v: &Value) {
    let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    with_chat(|c| match v["type"].as_str().unwrap_or_default() {
        "ready" => {
            c.ready = true;
            c.model = s("model");
        }
        "assistant_delta" => {
            let t = s("text");
            match c.entries.last_mut() {
                Some(ChatEntry::Assistant(a)) if c.streaming => a.push_str(&t),
                _ => {
                    c.entries.push(ChatEntry::Assistant(t));
                    c.streaming = true;
                }
            }
        }
        "assistant" => {
            // The full block arrives after its deltas: keep the streamed text, or add it if none streamed.
            if !c.streaming {
                let t = s("text");
                if t.contains("Not logged in") || t.contains("/login") {
                    c.entries.push(ChatEntry::Note(
                        "Sign in needed: open a terminal and run the assistant's Claude login once (see kinetiq/agent/README.md).".into(),
                    ));
                }
                c.entries.push(ChatEntry::Assistant(t));
            }
            c.streaming = false;
        }
        "tool_use" => {
            c.streaming = false;
            let input = v["input"].to_string();
            let short: String = input.chars().take(160).collect();
            let name = s("name").trim_start_matches("mcp__kinetiq__").to_string();
            c.entries.push(ChatEntry::Tool { id: s("id"), name, input: short, result: None });
        }
        "tool_result" => {
            let id = s("id");
            let ok = v["ok"].as_bool().unwrap_or(true);
            if let Some(ChatEntry::Tool { result, .. }) = c.entries.iter_mut().rev().find(|e| matches!(e, ChatEntry::Tool { id: i, .. } if *i == id)) {
                *result = Some((ok, s("summary")));
            }
        }
        "done" => {
            c.busy = false;
            c.streaming = false;
            c.last_cost = v["cost_usd"].as_f64();
            if v["ok"].as_bool() == Some(false) {
                c.entries.push(ChatEntry::Note(format!("Stopped: {}", s("error"))));
            }
        }
        "error" => {
            c.busy = false;
            c.entries.push(ChatEntry::Note(format!("Error: {}", s("message"))));
        }
        "status" => {}
        _ => {}
    });
}

fn write(p: &mut Proc, v: Value) -> bool {
    writeln!(p.stdin, "{v}").and_then(|_| p.stdin.flush()).is_ok()
}

/// Send a user message, starting the assistant if needed.
pub fn send(ctx: &egui::Context, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    with_chat(|c| {
        c.entries.push(ChatEntry::User(text.to_string()));
        c.busy = true;
        c.streaming = false;
    });
    let mut guard = proc_cell().lock().unwrap_or_else(|e| e.into_inner());
    let alive = guard.as_mut().is_some_and(|p| matches!(p.child.try_wait(), Ok(None)));
    if !alive {
        match spawn(ctx) {
            Ok(p) => *guard = Some(p),
            Err(e) => {
                with_chat(|c| c.busy = false);
                note(e);
                return;
            }
        }
    }
    if let Some(p) = guard.as_mut()
        && !write(p, json!({"type": "user", "text": text}))
    {
        with_chat(|c| c.busy = false);
        note("Couldn't reach the assistant; send again to restart it.");
        *guard = None;
    }
}

/// Stop the current answer.
pub fn interrupt() {
    if let Some(p) = proc_cell().lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        write(p, json!({"type": "interrupt"}));
    }
}

/// End the assistant process and clear the conversation.
pub fn new_chat() {
    if let Some(mut p) = proc_cell().lock().unwrap_or_else(|e| e.into_inner()).take() {
        write(&mut p, json!({"type": "quit"}));
        let _ = p.child.kill();
    }
    with_chat(|c| *c = Chat::default());
}
