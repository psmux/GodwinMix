"""Programme against Preview across a seek, read off the frames a client gets.

Reads /mjpeg/program and /mjpeg/preview at once, keeps the newest frame of
each, and saves both side by side in time once a second: three times before
a seek of the source `clip`, then every second after it. With a clip that has its
timecode burned in, the saved pairs say how far Programme and Preview are
apart and whether Programme went on showing the old position.

usage: python3 dev/seek-timing.py <base url> <out dir> <gmx> [seek ms]
"""
import os
import subprocess
import sys
import threading
import time
import urllib.request

base, out, gmx = sys.argv[1], sys.argv[2], sys.argv[3]
seek_ms = int(sys.argv[4]) if len(sys.argv) > 4 else 30000
os.makedirs(out, exist_ok=True)
latest = {}
stop = threading.Event()


def reader(name, path):
    with urllib.request.urlopen(base + path, timeout=30) as r:
        buf = b""
        while not stop.is_set():
            chunk = r.read(65536)
            if not chunk:
                return
            buf += chunk
            while True:
                a = buf.find(b"\xff\xd8")
                b = buf.find(b"\xff\xd9", a + 2)
                if a < 0 or b < 0:
                    break
                latest[name] = (time.time(), buf[a:b + 2])
                buf = buf[b + 2:]


def save(tag):
    now = time.time()
    for name in ("program", "preview"):
        got = latest.get(name)
        if got:
            with open(os.path.join(out, f"{tag}-{name}.jpg"), "wb") as f:
                f.write(got[1])
            print(f"{tag} {name} age {int((now - got[0]) * 1000)} ms", flush=True)


def seek():
    args = '{"name": "seek_source", "arguments": {"id": "clip", "position_ms": %d}}' % seek_ms
    r = subprocess.run([gmx, "tool", "call_tool", args], capture_output=True, text=True)
    print("seek", r.stdout.replace("\n", " ")[:160], flush=True)


for name, path in (("program", "/mjpeg/program?fps=15"), ("preview", "/mjpeg/preview?fps=15")):
    threading.Thread(target=reader, args=(name, path), daemon=True).start()
t0 = time.time()
plan = [(6 + k, (lambda k=k: save(f"b{k}-before"))) for k in range(3)]
plan += [(9, seek)]
plan += [(9 + k, (lambda k=k: save(f"s{k:02d}-after"))) for k in range(1, 12)]
for at, act in plan:
    time.sleep(max(0, t0 + at - time.time()))
    act()
stop.set()
