"""Drive a running Kinetiq window over its MCP bridge (dev/test helper).

  python kinetiq/tools/mcp_call.py '[["open_project", {"demo": true}], ["screenshot", {"path": "C:/tmp/a.png"}]]'
Each step is [tool, arguments]; prints a one-line result per step. Port: KINETIQ_AGENT_PORT or 9888.
"""
import json, os, subprocess, sys, pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
CLI = ROOT / "target" / "release" / ("effectcraft-cli.exe" if os.name == "nt" else "effectcraft-cli")
port = os.environ.get("KINETIQ_AGENT_PORT", "9888")
steps = json.loads(sys.argv[1])
p = subprocess.Popen([str(CLI), "mcp", "--bridge", port], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf-8")

def rpc(i, method, params=None):
    msg = {"jsonrpc": "2.0", "id": i, "method": method}
    if params is not None:
        msg["params"] = params
    p.stdin.write(json.dumps(msg) + "\n"); p.stdin.flush()
    while True:
        line = p.stdout.readline()
        if not line:
            return {"error": "bridge closed"}
        m = json.loads(line)
        if m.get("id") == i:
            return m

rpc(0, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "kinetiq-test", "version": "1"}})
p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n"); p.stdin.flush()
for i, (tool, args) in enumerate(steps, 1):
    m = rpc(i, "tools/call", {"name": tool, "arguments": args})
    r = m.get("result", m.get("error"))
    txt = json.dumps(r)
    if '"type": "image"' in txt:
        txt = "[image returned]" + (" " + json.dumps(r.get("_meta", {}))[:200] if isinstance(r, dict) else "")
    print(f"{tool}: {txt[:400]}")
p.stdin.close(); p.wait(timeout=10)
