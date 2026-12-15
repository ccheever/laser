"""Check successful K calls per adapter entry, then seed a full Rust fallback."""
import json
import os
from pathlib import Path
import re
import subprocess

out = Path(os.environ["TMPDIR"])
here = Path(__file__).resolve().parent
src = out / "integrated/game/core/src"
original = Path(os.environ["RUST_TREE"]) / "game/core/src"
files = ("hier/affine.rs", "pose.rs")
adapter = {name: (src / name).read_bytes() for name in files}
abi = Path(os.environ["POSE_ABI"]).read_text()
exports = set(re.findall(r"^pub fn (gc_\w+)\(", abi, re.M))
# Mark the generated binding only after checking the actual FFI return code.
observed = out / "observed.rs"
lines = ["std::thread_local! { pub(crate) static CALLS: std::cell::RefCell<Vec<&'static str>> = Default::default(); }"]
name = None
for line in abi.splitlines():
    lines.append(line)
    entry = re.match(r"pub fn (gc_\w+)\(", line)
    if entry:
        name = entry[1]
    if name and line.strip() == "LaserError::from_status(st)?;":
        lines.append(f'crate::gc::CALLS.with_borrow_mut(|v| v.push("{name}"));')
        name = None
observed.write_text("\n".join(lines) + "\n")


def probe(label):
    with (src / files[0]).open("ab") as f:
        f.write(b"\n" + (here / "calls.rs").read_bytes())
    log = out / f"calls-{label}.log"
    with log.open("w") as stream:
        result = subprocess.run(
            ["cargo", "test", "--offline", "--locked", "-p", "exact-game-core",
             "--lib", "--", "--nocapture", "pose_adapter_calls"],
            env=dict(os.environ, POSE_ABI=str(observed)),
            stdout=stream, stderr=subprocess.STDOUT)
    text = log.read_text()
    if result.returncode:
        raise SystemExit(text[-3000:])
    calls = re.findall(r"^pose-call (\S+) (gc_\w+) (true|false)$", text, re.M)
    assert {fn for _, fn, _ in calls} == exports and exports, text[-3000:]
    return calls


try:
    actual = probe("adapter")
    missing = [(entry, fn) for entry, fn, seen in actual if seen != "true"]
    assert not missing, f"adapter bypassed K in {missing}"
    for name in files:
        (src / name).write_bytes((original / name).read_bytes())
    fallback = probe("rust")
    assert fallback == [(entry, fn, "false") for entry, fn, _ in actual], fallback
    stats = dict(exports=len(exports), expectations=len(actual), fallback_rejected=len(fallback))
    print("Adapter calls", stats)
    (out / "calls.json").write_text(json.dumps(stats))
finally:
    for name, body in adapter.items():
        (src / name).write_bytes(body)
