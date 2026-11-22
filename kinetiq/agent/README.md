# Kinetiq assistant sidecar

`sidecar.mjs` runs the Claude Agent SDK and talks to the Kinetiq window over JSON lines (see the header of the file).
The app starts it on the first chat message: `node sidecar.mjs <config-json>`.

## Setup (once)
1. `npm install` in this folder (Node 18+).
2. **Sign in once** (your own Claude subscription, personal use). The SDK's bundled Claude Code keeps its own login:
   ```
   node_modules\@anthropic-ai\claude-agent-sdk-win32-x64\claude.exe
   ```
   then type `/login` and finish in the browser. Close it with `/exit`.

## Licensing note
`@anthropic-ai/claude-agent-sdk` is © Anthropic and governed by Anthropic's legal terms (not MIT). Using your own
subscription is for personal use; a product sold to others must use API-key authentication and follow Anthropic's terms.
