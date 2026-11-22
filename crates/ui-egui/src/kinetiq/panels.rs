//! Kinetiq panels: AI Chat, Skills, Plugins, Artifacts. Built from egui widgets with theme tokens.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use egui::{Color32, Rect, RichText, ScrollArea, TextEdit};

use super::paths;
use crate::EffectcraftApp;
use crate::i18n::tr;
use crate::theme::Tokens;

/// Lay the panel out inside `rect` with ordinary egui widgets.
fn area(ui: &mut egui::Ui, rect: Rect, f: impl FnOnce(&mut egui::Ui)) {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(6.0)));
    child.set_clip_rect(rect);
    f(&mut child);
}

#[derive(Default)]
struct PanelState {
    chat_input: String,
    skill_sel: Option<PathBuf>,
    skill_text: String,
    skill_dirty: bool,
    new_skill: String,
    mcp_name: String,
    mcp_cmd: String,
    status: String,
}
fn st() -> &'static Mutex<PanelState> {
    static S: OnceLock<Mutex<PanelState>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(PanelState::default()))
}
fn with_st<R>(f: impl FnOnce(&mut PanelState) -> R) -> R {
    let mut g = st().lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g)
}

fn reveal(p: &Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(p).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

// ------------------------------------------------------------------------------------- AI Chat
pub fn chat(app: &mut EffectcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    #[cfg(target_arch = "wasm32")]
    {
        area(ui, rect, |ui| {
            ui.label(RichText::new(tr("The AI assistant runs in the desktop app.")).color(t.text_dim));
        });
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use super::agent::{self, ChatEntry};
        let ctx = ui.ctx().clone();
        let input_h = 92.0;
        let log_rect = Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.max.y - input_h));
        let in_rect = Rect::from_min_max(egui::pos2(rect.min.x, rect.max.y - input_h), rect.max);
        ui.painter().rect_filled(log_rect, 0.0, t.field_bg);
        let (entries, busy, ready, model, cost) =
            agent::with_chat(|c| (c.entries.clone(), c.busy, c.ready, c.model.clone(), c.last_cost));
        area(ui, log_rect, |ui| {
            ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                if entries.is_empty() {
                    ui.add_space(8.0);
                    ui.label(RichText::new(tr("Ask Kinetiq's assistant to animate, build or fix things in your project.")).color(t.text_dim));
                    ui.label(RichText::new(tr("Try: \"Add a title that slams in with an eased bounce and a soft shadow\"")).color(t.text_faint).italics());
                }
                for e in &entries {
                    match e {
                        ChatEntry::User(s) => {
                            ui.add_space(6.0);
                            ui.label(RichText::new(tr("You")).color(t.accent).strong().size(11.0));
                            ui.label(RichText::new(s).color(t.text));
                        }
                        ChatEntry::Assistant(s) => {
                            ui.add_space(6.0);
                            ui.label(RichText::new("Kinetiq").color(t.hot_text).strong().size(11.0));
                            ui.label(RichText::new(s).color(t.text));
                        }
                        ChatEntry::Tool { name, input, result, .. } => {
                            let (mark, col) = match result {
                                None => ("…", t.text_faint),
                                Some((true, _)) => ("✓", t.cache_green),
                                Some((false, _)) => ("✗", t.danger),
                            };
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(mark).color(col).monospace());
                                ui.label(RichText::new(name).color(t.text_dim).monospace().size(11.0))
                                    .on_hover_text(format!("{input}\n\n{}", result.as_ref().map(|r| r.1.as_str()).unwrap_or("")));
                            });
                        }
                        ChatEntry::Note(s) => {
                            ui.label(RichText::new(s).color(t.warning).size(11.0));
                        }
                    }
                }
                if busy {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new(tr("Working…")).color(t.text_faint));
                    });
                }
            });
        });
        area(ui, in_rect, |ui| {
            let mut send_now = false;
            with_st(|s| {
                let te = TextEdit::multiline(&mut s.chat_input)
                    .id(egui::Id::unique("kinetiq-chat-input"))
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .lock_focus(false)
                    .hint_text(tr("Message the assistant… (Enter sends, Shift+Enter new line)"));
                let resp = ui.add(te);
                if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift) {
                    send_now = true;
                }
            });
            ui.horizontal(|ui| {
                if busy {
                    if ui.button(tr("Stop")).clicked() {
                        agent::interrupt();
                    }
                } else if ui.button(tr("Send")).clicked() {
                    send_now = true;
                }
                if ui.button(tr("New chat")).clicked() {
                    agent::new_chat();
                }
                let status = if ready { format!("● {model}") } else { tr("○ not started").to_string() };
                let mut line = status;
                if let Some(c) = cost.filter(|c| *c > 0.0) {
                    line.push_str(&format!("  ·  ${c:.3}"));
                }
                ui.label(RichText::new(line).color(t.text_faint).size(11.0));
            });
            if send_now && !busy {
                let text = with_st(|s| std::mem::take(&mut s.chat_input));
                let text = text.trim_end_matches('\n').to_string();
                agent::send(&ctx, &text);
            }
        });
    }
}

// -------------------------------------------------------------------------------------- Skills
struct Skill {
    dir: PathBuf,
    name: String,
    description: String,
    enabled: bool,
}

fn frontmatter(text: &str, key: &str) -> Option<String> {
    let body = text.strip_prefix("---")?;
    let end = body.find("\n---")?;
    body[..end].lines().find_map(|l| l.trim().strip_prefix(&format!("{key}:")).map(|v| v.trim().trim_matches('"').to_string()))
}

fn list_skills() -> Vec<Skill> {
    let mut out = Vec::new();
    for (root, enabled) in [(paths::skills(), true), (paths::skills_disabled(), false)] {
        let Ok(rd) = std::fs::read_dir(&root) else { continue };
        for e in rd.flatten() {
            let dir = e.path();
            let Ok(text) = std::fs::read_to_string(dir.join("SKILL.md")) else { continue };
            let name = frontmatter(&text, "name").unwrap_or_else(|| e.file_name().to_string_lossy().into_owned());
            let description = frontmatter(&text, "description").unwrap_or_default();
            out.push(Skill { dir, name, description, enabled });
        }
    }
    out.sort_by_key(|s| s.name.to_lowercase());
    out
}

const SKILL_TEMPLATE: &str = "---\nname: {name}\ndescription: Use when ... (say exactly when the assistant should load this skill)\n---\n\n# {name}\n\nSteps, rules and examples for the assistant.\n";

pub fn skills(app: &mut EffectcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    let list = list_skills();
    area(ui, rect, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} {}", list.len(), tr("skills"))).color(t.text_dim));
            if ui.button(tr("Open folder")).clicked() {
                let _ = std::fs::create_dir_all(paths::skills());
                reveal(&paths::skills());
            }
            with_st(|s| {
                ui.add(TextEdit::singleline(&mut s.new_skill).hint_text(tr("new-skill-name")).desired_width(130.0));
                if ui.button(tr("New skill")).clicked() {
                    let slug: String = s.new_skill.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
                    if !slug.is_empty() {
                        let dir = paths::skills().join(&slug);
                        if dir.exists() {
                            s.status = format!("{slug} already exists");
                        } else if std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join("SKILL.md"), SKILL_TEMPLATE.replace("{name}", &slug))).is_ok() {
                            s.skill_text = SKILL_TEMPLATE.replace("{name}", &slug);
                            s.skill_sel = Some(dir);
                            s.skill_dirty = false;
                            s.new_skill.clear();
                            s.status = format!("created {slug}");
                        }
                    }
                }
            });
        });
        ui.separator();
        let editing = with_st(|s| s.skill_sel.clone());
        let list_h = if editing.is_some() { (ui.available_height() * 0.38).max(80.0) } else { ui.available_height() - 20.0 };
        ScrollArea::vertical().id_salt("kinetiq-skills").max_height(list_h).auto_shrink([false, true]).show(ui, |ui| {
            for sk in &list {
                ui.horizontal(|ui| {
                    let mut on = sk.enabled;
                    if ui.checkbox(&mut on, "").on_hover_text(tr("Enabled: the assistant can load it")).changed() {
                        let (from_root, to_root) = if on { (paths::skills_disabled(), paths::skills()) } else { (paths::skills(), paths::skills_disabled()) };
                        if let Some(name) = sk.dir.file_name() {
                            let _ = std::fs::create_dir_all(&to_root);
                            let r = std::fs::rename(from_root.join(name), to_root.join(name));
                            with_st(|s| s.status = if r.is_ok() { format!("{} {}", sk.name, if on { "enabled" } else { "disabled" }) } else { format!("couldn't move {}", sk.name) });
                        }
                    }
                    let sel = editing.as_deref() == Some(sk.dir.as_path());
                    let label = RichText::new(&sk.name).color(if sk.enabled { t.text } else { t.text_faint }).strong();
                    if ui.selectable_label(sel, label).on_hover_text(&sk.description).clicked() {
                        with_st(|s| {
                            s.skill_text = std::fs::read_to_string(sk.dir.join("SKILL.md")).unwrap_or_default();
                            s.skill_sel = Some(sk.dir.clone());
                            s.skill_dirty = false;
                        });
                    }
                    let d: String = sk.description.chars().take(90).collect();
                    ui.label(RichText::new(d).color(t.text_faint).size(11.0));
                });
            }
        });
        if let Some(dir) = editing {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new(dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()).color(t.accent).strong());
                let dirty = with_st(|s| s.skill_dirty);
                if ui.add_enabled(dirty, egui::Button::new(tr("Save"))).clicked() {
                    with_st(|s| {
                        s.status = match std::fs::write(dir.join("SKILL.md"), &s.skill_text) {
                            Ok(()) => {
                                s.skill_dirty = false;
                                "saved".into()
                            }
                            Err(e) => format!("save failed: {e}"),
                        }
                    });
                }
                if ui.button(tr("Reveal")).clicked() {
                    reveal(&dir);
                }
                if ui.button(tr("Close")).clicked() {
                    with_st(|s| s.skill_sel = None);
                }
            });
            ScrollArea::vertical().id_salt("kinetiq-skill-edit").auto_shrink([false, false]).max_height(ui.available_height() - 22.0).show(ui, |ui| {
                with_st(|s| {
                    let r = ui.add(TextEdit::multiline(&mut s.skill_text).font(Tokens::mono(12.0)).desired_width(f32::INFINITY).desired_rows(14).lock_focus(false));
                    if r.changed() {
                        s.skill_dirty = true;
                    }
                });
            });
        }
        let status = with_st(|s| s.status.clone());
        if !status.is_empty() {
            ui.label(RichText::new(status).color(t.text_faint).size(11.0));
        }
    });
}

// ------------------------------------------------------------------------------------- Plugins
fn read_json(p: &Path) -> serde_json::Value {
    std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(serde_json::Value::Null)
}

pub fn plugins(app: &mut EffectcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    let kin_path = paths::kinetiq_mcp();
    let mut kin = read_json(&kin_path);
    let user = read_json(&paths::claude_json());
    let installed = read_json(&paths::claude_plugins());
    area(ui, rect, |ui| {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.label(RichText::new(tr("Built in")).color(t.accent).strong());
            ui.label(RichText::new(format!(
                "kinetiq — {} {}",
                tr("this editor (live, through its control channel)"),
                super::agent_port().map(|p| format!("· port {p}")).unwrap_or_default()
            ))
            .color(t.text));
            ui.add_space(6.0);
            ui.label(RichText::new(tr("Kinetiq MCP servers")).color(t.accent).strong());
            let servers = kin["servers"].as_object().cloned().unwrap_or_default();
            if servers.is_empty() {
                ui.label(RichText::new(tr("None yet. Add a command that starts an MCP server (e.g. npx some-mcp-server).")).color(t.text_faint).size(11.0));
            }
            let mut remove = None;
            for (name, v) in &servers {
                ui.horizontal(|ui| {
                    let desc = v["url"].as_str().map(str::to_string).unwrap_or_else(|| {
                        format!("{} {}", v["command"].as_str().unwrap_or(""), v["args"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" ")).unwrap_or_default())
                    });
                    ui.label(RichText::new(name).color(t.text).strong());
                    ui.label(RichText::new(desc).color(t.text_faint).monospace().size(11.0));
                    if ui.small_button(tr("Remove")).clicked() {
                        remove = Some(name.clone());
                    }
                });
            }
            ui.horizontal(|ui| {
                with_st(|s| {
                    ui.add(TextEdit::singleline(&mut s.mcp_name).hint_text(tr("name")).desired_width(90.0));
                    ui.add(TextEdit::singleline(&mut s.mcp_cmd).hint_text(tr("command args…  or  https://url/mcp")).desired_width(240.0));
                    if ui.button(tr("Add")).clicked() && !s.mcp_name.trim().is_empty() && !s.mcp_cmd.trim().is_empty() {
                        let c = s.mcp_cmd.trim();
                        let entry = if c.starts_with("http://") || c.starts_with("https://") {
                            serde_json::json!({"type": "http", "url": c})
                        } else {
                            let mut parts = c.split_whitespace().map(str::to_string);
                            let cmd = parts.next().unwrap_or_default();
                            serde_json::json!({"type": "stdio", "command": cmd, "args": parts.collect::<Vec<_>>()})
                        };
                        if !kin.is_object() {
                            kin = serde_json::json!({});
                        }
                        kin["servers"][s.mcp_name.trim()] = entry;
                        let _ = std::fs::create_dir_all(kin_path.parent().unwrap_or(Path::new(".")));
                        s.status = match std::fs::write(&kin_path, serde_json::to_string_pretty(&kin).unwrap_or_default()) {
                            Ok(()) => "added: starts with the next chat (New chat)".into(),
                            Err(e) => format!("couldn't save: {e}"),
                        };
                        s.mcp_name.clear();
                        s.mcp_cmd.clear();
                    }
                });
            });
            if let Some(name) = remove
                && let Some(obj) = kin["servers"].as_object_mut()
            {
                obj.remove(&name);
                let _ = std::fs::write(&kin_path, serde_json::to_string_pretty(&kin).unwrap_or_default());
            }
            ui.add_space(8.0);
            ui.label(RichText::new(tr("From Claude Code (shared)")).color(t.accent).strong());
            if let Some(m) = user["mcpServers"].as_object() {
                for (name, v) in m {
                    let what = v["url"].as_str().or(v["command"].as_str()).unwrap_or("");
                    ui.label(RichText::new(format!("{name} — {what}")).color(t.text_dim).size(12.0));
                }
            }
            if let Some(p) = installed["plugins"].as_object() {
                for name in p.keys() {
                    ui.label(RichText::new(format!("plugin: {name}")).color(t.text_dim).size(12.0));
                }
            }
            ui.label(RichText::new(tr("The assistant loads these the same way Claude Code does.")).color(t.text_faint).size(11.0));
            let status = with_st(|s| s.status.clone());
            if !status.is_empty() {
                ui.label(RichText::new(status).color(t.text_faint).size(11.0));
            }
        });
    });
}

// ----------------------------------------------------------------------------------- Artifacts
struct Thumbs(std::collections::HashMap<PathBuf, (std::time::SystemTime, Option<egui::TextureHandle>)>);
fn thumbs() -> &'static Mutex<Thumbs> {
    static T: OnceLock<Mutex<Thumbs>> = OnceLock::new();
    T.get_or_init(|| Mutex::new(Thumbs(Default::default())))
}

fn thumb(ctx: &egui::Context, p: &Path, mtime: std::time::SystemTime) -> Option<egui::TextureHandle> {
    let mut g = thumbs().lock().unwrap_or_else(|e| e.into_inner());
    if let Some((m, t)) = g.0.get(p)
        && *m == mtime
    {
        return t.clone();
    }
    let tex = image::open(p).ok().map(|img| {
        let img = img.thumbnail(256, 256).to_rgba8();
        let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
        ctx.load_texture(p.to_string_lossy(), ci, egui::TextureOptions::LINEAR)
    });
    g.0.insert(p.to_path_buf(), (mtime, tex.clone()));
    tex
}

pub fn artifacts(app: &mut EffectcraftApp, ui: &mut egui::Ui, rect: Rect) {
    let t = app.tokens;
    let dir = paths::artifacts();
    let mut files: Vec<(PathBuf, std::time::SystemTime, u64)> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let m = e.metadata().ok()?;
                    m.is_file().then(|| (e.path(), m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len()))
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort_by(|a, b| b.1.cmp(&a.1));
    let ctx = ui.ctx().clone();
    area(ui, rect, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} {}", files.len(), tr("artifacts"))).color(t.text_dim));
            if ui.button(tr("Open folder")).clicked() {
                let _ = std::fs::create_dir_all(&dir);
                reveal(&dir);
            }
        });
        ui.separator();
        if files.is_empty() {
            ui.label(RichText::new(tr("Renders, frame sheets and files the assistant makes appear here.")).color(t.text_faint));
        }
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (p, mtime, len) in &files {
                    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let is_img = matches!(p.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref(), Some("png" | "jpg" | "jpeg" | "webp"));
                    ui.vertical(|ui| {
                        ui.set_width(150.0);
                        let tex = if is_img { thumb(&ctx, p, *mtime) } else { None };
                        let resp = match tex {
                            Some(tx) => ui.add(egui::Image::new(&tx).max_size(egui::vec2(150.0, 110.0)).sense(egui::Sense::click())),
                            None => ui.add(egui::Button::new(RichText::new("📄").size(40.0)).min_size(egui::vec2(150.0, 80.0))),
                        };
                        if resp.on_hover_text(tr("Open")).clicked() {
                            reveal(p);
                        }
                        ui.label(RichText::new(&name).color(t.text).size(11.0));
                        ui.label(RichText::new(format!("{:.1} KB", *len as f64 / 1024.0)).color(t.text_faint).size(10.0));
                    });
                }
            });
        });
    });
    let _ = Color32::WHITE;
}
