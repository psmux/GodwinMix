"""Hammer a running `gmx mcp --http` and count connection resets.

    python dev/mcp-bridge-hammer.py http://127.0.0.1:8765/mcp [rounds] [source]

Every round calls core_info, create_scene_from, list_sources, list_scenes,
tools/list and ping three ways: a fresh urllib connection per call (urllib
sends Connection: close, so the server closes after each answer), one
keep-alive connection for the whole run, and a fresh connection to a plain
Python server in this process, which is the control.

A user on a Windows laptop saw WinError 10054 from the bridge on some calls.
On that machine a network filter resets loopback connections at random when
one side closes, whatever program is at either end, and the control shows
it. The bridge is at fault only if it fails clearly more often than the
control does; the script exits 1 in that case.
"""
import http.client
import http.server
import json
import sys
import threading
import time
import urllib.parse
import urllib.request

url = sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8765/mcp"
rounds = int(sys.argv[2]) if len(sys.argv) > 2 else 10
source = sys.argv[3] if len(sys.argv) > 3 else "cam1"
target = urllib.parse.urlparse(url)
HEADERS = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}


def calls(tag):
    stamp = f"{tag}{time.time():.3f}"
    return [
        ("core_info", "tools/call", {"name": "core_info", "arguments": {}}),
        ("create_scene_from", "tools/call",
         {"name": "create_scene_from", "arguments": {"sources": [source], "name": f"Hammer {stamp}"}}),
        ("list_sources", "tools/call", {"name": "list_sources", "arguments": {}}),
        ("list_scenes", "tools/call", {"name": "list_scenes", "arguments": {}}),
        ("tools/list", "tools/list", {}),
        ("ping", "ping", {}),
    ]


def body(i, method, params):
    return json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}).encode()


class Control(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length", 0)))
        answer = b'{"jsonrpc":"2.0","id":1,"result":{}}'
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(answer)))
        self.end_headers()
        self.wfile.write(answer)

    def log_message(self, *args):
        pass


control = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Control)
threading.Thread(target=control.serve_forever, daemon=True).start()
control_url = f"http://127.0.0.1:{control.server_address[1]}/mcp"

failed = {"bridge, fresh": 0, "bridge, kept alive": 0, "control, fresh": 0}
by_call = {}
total = 0


def fresh(to, data):
    req = urllib.request.Request(to, data=data, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=30) as resp:
        resp.read()


conn = http.client.HTTPConnection(target.hostname, target.port, timeout=30)
for r in range(rounds):
    for n, (name, method, params) in enumerate(calls(f"{r}f")):
        total += 1
        try:
            fresh(url, body(n, method, params))
        except OSError as e:
            failed["bridge, fresh"] += 1
            by_call[name] = by_call.get(name, 0) + 1
            print(f"bridge, fresh, {name}: {e}")
        try:
            fresh(control_url, body(n, method, params))
        except OSError as e:
            failed["control, fresh"] += 1
            print(f"control, fresh: {e}")
    for n, (name, method, params) in enumerate(calls(f"{r}k")):
        try:
            conn.request("POST", target.path, body=body(n, method, params), headers=HEADERS)
            resp = conn.getresponse()
            resp.read()
            if resp.status >= 300:
                raise OSError(f"HTTP {resp.status}")
        except OSError as e:
            failed["bridge, kept alive"] += 1
            print(f"bridge, kept alive, {name}: {e}")
            conn.close()
            conn = http.client.HTTPConnection(target.hostname, target.port, timeout=30)

for k, v in failed.items():
    print(f"{k}: {v} of {total} failed")
if by_call:
    print("bridge failures by call:", by_call)
worse = failed["bridge, kept alive"] > 0 or failed["bridge, fresh"] > failed["control, fresh"] + total // 10
print("the bridge does worse than the control" if worse else "no fault of the bridge's own")
sys.exit(1 if worse else 0)
