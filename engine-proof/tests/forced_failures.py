#!/usr/bin/env python3
"""Forces the failures of stage 1 and checks what Sync does. Usage: forced_failures.py <sync-proof> <work folder> [<bytes of the big file>]"""
# SPDX-License-Identifier: Apache-2.0
import hashlib, os, pathlib, re, shutil, signal, subprocess, sys, time

EXE = str(pathlib.Path(sys.argv[1]).resolve())
ROOT = pathlib.Path(sys.argv[2]).resolve() / "sync-proof-test"
BIG = int(sys.argv[3]) if len(sys.argv) > 3 else 0
shutil.rmtree(ROOT, ignore_errors=True)
ROOT.mkdir(parents=True)
port, results = 47310, []

def run(*a, wait=180):
    r = subprocess.run([EXE, *a], capture_output=True, text=True, timeout=wait)
    return r.returncode, r.stdout + r.stderr
def begin(*a): return subprocess.Popen([EXE, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
class Listener:
    def __init__(self, folder, cut=None):
        global port
        port += 1
        self.dir, self.at, self.log = ROOT / folder, f"127.0.0.1:{port}", ROOT / f"{folder}.log"
        self.dir.mkdir()
        self.start(cut)
    def start(self, cut=None):
        with open(self.log, "a") as f: f.write("--start--\n")
        self.p = subprocess.Popen([EXE, "listen", "--home", str(ROOT / "laptop"), "--name", "Desk laptop", "--dir", str(self.dir), "--port", self.at.split(":")[1], "--numbers", "yes"],
                                  stdout=open(self.log, "a"), stderr=subprocess.STDOUT, env={**os.environ, "SYNC_PROOF_CUT": cut or ""})
        for _ in range(400):
            if "READY" in self.text().rsplit("--start--", 1)[1]: break
            time.sleep(.05)
        self.id = re.search(r"READY (\w+)", self.text())[1]
    def text(self): return self.log.read_text()
    def stop(self): self.p.kill(); self.p.wait()
def to(l): return ["--to", l.id, "--at", l.at]
def check(what, ok, why=""):
    results.append(bool(ok))
    print(("PASS " if ok else "FAIL ") + what + ("" if ok else f"\n     {why}"), flush=True)
def sha(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        while b := f.read(1 << 20): h.update(b)
    return h.hexdigest()
def same(out, p):
    m = re.search(r"sha256 (\w+)", out)
    return p.is_file() and m and m[1] == sha(p)
def part(o): return int((re.findall(r"START at part (\d+)", o) or [-1])[-1])

for n in ["Café.jpg", "Photo (1).jpg", "日本/旅行.mp4", "Ünï & Söhne's file.txt", "a/b/c.txt", "console.txt"]:
    c, o = run("name", n); check(f"good name {n}", c == 0 and o.strip() == n, o)
for n in ["../x", "/etc/passwd", "a/../../x", "a//b", ".", "a/.", "con", "COM1.txt", "x\ny", "a\\b", "C:x", "photo\u202egpj.exe", "x" * 256, "end.", " x", "a/" * 40 + "x"]:
    c, o = run("name", n); check(f"bad name {ascii(n)[:40]} refused", c != 0, o)

L = Listener("in")
phone = ["--home", str(ROOT / "phone"), "--name", "Phone"]
c, o = run("send", "gen:1000:x", "--as", "Secret plan.txt", *phone, *to(L))
check("a stranger is refused", c != 0 and "not paired" in o, o)
check("the file name of a stranger is never heard", "Secret plan" not in L.text(), L.text())
c, o = run("pair", *phone, *to(L), "--numbers", "no")
check("unconfirmed numbers do not pair", c != 0 and not (ROOT / "laptop/trusted.tsv").exists() and not (ROOT / "phone/trusted.tsv").exists(), o)
c, o = run("pair", *phone, *to(L), "--numbers", "yes")
mine, theirs = re.findall(r"NUMBERS ([\d ]+)", o), re.findall(r"NUMBERS ([\d ]+)", L.text())
check("pairing works and both show the same numbers", c == 0 and mine and mine[-1].strip() == theirs[-1].strip(), o + L.text())
check("each pairing has new numbers", len(theirs) == 2 and theirs[0] != theirs[1], str(theirs))
c, o = run("send", "gen:20000000:a", "--as", "Fotos/Café (1).jpg", *phone, *to(L))
check("a file arrives with its real name", c == 0 and same(o, L.dir / "Fotos/Café (1).jpg"), o)
c, o = run("send", "gen:20000000:b", "--as", "Fotos/Café (1).jpg", *phone, *to(L))
check("a second file never replaces the first", c == 0 and same(o, L.dir / "Fotos/Café (1) (2).jpg"), o)
c, o = run("send", "gen:0:b", "--as", "empty.txt", *phone, *to(L)); check("an empty file arrives", c == 0 and same(o, L.dir / "empty.txt"), o)
thief = ["--home", str(ROOT / "thief"), "--name", "phone "]
c, o = run("send", "gen:1000:x", "--as", "x.txt", *thief, *to(L)); check("a copied name with another key is refused", c != 0 and "another key" in o, o)
c, o = run("pair", *thief, *to(L), "--numbers", "yes"); check("a copied name cannot pair either", c != 0 and "already has this name" in o, o)
c, o = run("send", "gen:1000:x", "--as", "../../out.txt", *phone, *to(L)); check("a path out of the folder is refused", c != 0 and not (ROOT / "out.txt").exists() and not (ROOT.parent / "out.txt").exists(), o)
(ROOT / "outside").mkdir(); (L.dir / "door").symlink_to(ROOT / "outside")
c, o = run("send", "gen:1000:x", "--as", "door/x.txt", *phone, *to(L)); check("a link out of the folder is refused", c != 0 and not list((ROOT / "outside").iterdir()), o)
L.stop()

# Switched off in the middle: at every step of a part, and while the file gets its name.
SIZE = 60_000_000
for i, cut in enumerate(["before:3", "saved:3", "half-note:3", "noted:3", "noted:7", "end:0", "named:0"]):
    l = Listener(f"cut{i}", cut)
    s = begin("send", f"gen:{SIZE}:{cut}", "--as", "Film.mp4", *phone, *to(l))
    try: died = l.p.wait(60) == -signal.SIGABRT
    except subprocess.TimeoutExpired: died = False; l.stop()
    l.start()
    o = s.communicate(timeout=180)[0]
    files = sorted(str(p.relative_to(l.dir)) for p in l.dir.rglob("*") if p.is_file())
    ok = died and s.returncode == 0 and same(o, l.dir / "Film.mp4") and files == ["Film.mp4"] and part(o) >= 3
    check(f"goes on after a stop at {cut}, from part {part(o)} of 8", ok, f"died {died} files {files}\n{o}\n{l.text()}")
    l.stop()

# The sender is killed, and then a saved part is damaged on disk.
l = Listener("killed")
def film(seed, slow): return ["send", f"gen:{SIZE * 4}:{seed}", "--as", "Film.mp4", *phone, *to(l), "--slow", str(slow)]
s = begin(*film("k", 100)); time.sleep(3); s.kill(); s.wait()
c, o = run(*film("k", 0)); check(f"goes on after the sender was killed, from part {part(o)} of 29", c == 0 and part(o) > 0 and same(o, l.dir / "Film.mp4"), o)
s = begin(*film("d", 100)); time.sleep(3); s.kill(); s.wait(); time.sleep(.5); l.stop()
with open(next((l.dir / ".sync-incoming").glob("*/data")), "r+b") as f: f.seek(9_000_000); f.write(b"broken")
l.start(); c, o = run(*film("d", 0))
check("a part damaged on disk is noticed and sent again", c == 0 and part(o) == 1 and same(o, l.dir / "Film (2).mp4"), o)
l.stop()

if BIG:
    l = Listener("big", f"saved:{BIG // (8 << 20) // 3}")
    began = time.time()
    s = begin("send", f"gen:{BIG}:big", "--as", "Big film.mkv", *phone, *to(l), "--patience", "600")
    l.p.wait(1800); l.start(); o = s.communicate(timeout=3600)[0]
    f = l.dir / "Big film.mkv"
    check(f"{BIG:,} bytes arrive after one stop, in {time.time() - began:.0f} s, second start at part {part(o)}", s.returncode == 0 and f.stat().st_size == BIG and part(o) > 0 and same(o, f), o + l.text())
    print(o, flush=True); l.stop()
shutil.rmtree(ROOT, ignore_errors=True)
print(f"{sum(results)} of {len(results)} checks passed")
sys.exit(0 if all(results) else 1)
