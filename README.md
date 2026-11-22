# Kinetiq

**An AI-native motion-graphics and compositing app.** Chat with a built-in AI assistant that edits your project live,
extend it with Skills and Plugins, and collect everything it makes in Artifacts, without leaving the editor.

> Status: early fork, in active development. See [`kinetiq/ARCHITECTURE.md`](kinetiq/ARCHITECTURE.md).

## Based on EffectCraft
Kinetiq is built on [EffectCraft](https://github.com/storytold/effectcraft), an open-source, clean-room motion-graphics
engine written in Rust, used under its **MIT OR Apache-2.0** licence (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`; those
notices are kept unchanged). The upstream README is preserved as [`UPSTREAM_README.md`](UPSTREAM_README.md).
Kinetiq is not affiliated with or endorsed by the EffectCraft or ArtCraft teams. ArtCraft names and logos are not used.

## What Kinetiq adds
- In-app **AI chat** (Claude Agent SDK) that drives the editor through its command/MCP automation layer.
- **Skills**, **Plugins** (MCP connections) and **Artifacts** panels.
- Kinetiq branding.

## Build (Windows)
```
cargo build --release -p effectcraft -p effectcraft-cli
cd kinetiq\agent && npm install
target\release\effectcraft.exe
```
