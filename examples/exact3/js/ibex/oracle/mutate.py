"""Replay only the mutated copy with the checked-in Rust vectors."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import cases
import deps

name = sys.argv[1] if len(sys.argv) > 1 else "strings"
def source(module):
    return Path(module + ".lsrk").read_text()

body = source(name)
if name == "strings":
    inputs = list(cases.vectors(Path("oracle/writer.bin").read_bytes()))
    assert inputs
    tests = source("oracle/replay") + ''.join(inputs).replace("    ", "\t")
else:
    tests = Path("oracle", name + "_cases.txt").read_text()
    if Path("oracle", name + ".lsrk").exists():
        tests = source("oracle/"+name) + tests
    if name == "host":
        body = deps.crypto() + body
    if name == "origins":
        body = deps.origins() + body
    if name in ("host", "actor", "local", "capsec"):
        body = source("wire") + body
    if name in ("host", "actor", "local", "capsec", "wire"):
        body = source("strings") + body
    if name in ("host","actor","local","capsec","wire","runtime","carrier","lib","typed","origins","intl"):
        body = source("vendor/base/text") + body
assert tests.count("pub fn test_ibx_")
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as temp:
    src = Path(temp) / "component.lsrk"
    src.write_text(body + tests)
    proc = subprocess.run([os.environ["LASER"], "test", src, "--json"], stdout=subprocess.PIPE)
    result = json.loads(proc.stdout)
    if proc.returncode or not result["ok"] or result["passed"] != tests.count("pub fn test_ibx_"):
        raise SystemExit(1)
    print(name, result["passed"], "tests")
    if name == "strings":
        wasm = Path(temp) / "text.wasm"
        subprocess.run([os.environ["LASER"],"build",src,"--lean","--release","--target=wasm32",
                        "--wasm-ld-arg","-zstack-size=1048576","-o",wasm],check=True)
        subprocess.run(["node","oracle/text_limit.js",wasm],check=True)
