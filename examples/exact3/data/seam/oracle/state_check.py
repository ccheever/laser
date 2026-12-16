"""Copy the runner interface and its data dependency into a K caller."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile

from shared_check import d, laser, log, run, stock
import report


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(root, mode):
    vectors = Path("oracle/state.txt")
    text = vectors.read_text()
    if not mode:
        assert stock("runner_state") == text, "stock Store or DataSource changed"
    rows = text.splitlines()
    assert len(rows) == 81
    modules = [Path("shared/data.lsrk"), Path("shared/state.lsrk")]
    for src in modules:
        (root / src.name).write_bytes(src.read_bytes())
    client = root / "client.lsrk"
    body = Path("oracle/state_client.lsrk").read_text()
    for i, row in enumerate(rows):
        body += f"\npub fn test_runner_{i}() -> bool:\n\tfacets fuel\n\treturn {row}\n"
    client.write_text(body)
    # Run exactly the same caller and vectors in a mutant's copied tree.
    # Wasm rejects most edits without a second native compilation.
    def wasm_replay(caller):
        binary = caller.with_suffix(".wasm")
        run(laser, "build", caller, "--release", "--lean", "--target=wasm32", "-o", binary)
        count = int(run("node", "oracle/wasm.js", binary))
        assert count == caller.read_text().count("pub fn test_")
        return count

    wasm = wasm_replay(client)
    limited = root / "limited"
    limited.mkdir(exist_ok=True)
    # Separate fault injection build. Reduce the byte ceiling, refuse
    # byte 0xfe and fail the second journal allocation. Leave the
    # production guard, ordinary replay and both published files intact.
    (limited / "data.lsrk").write_text(
        modules[0].read_text().replace("4294967295-pool.len", "16-pool.len"))
    bounded = modules[1].read_text().replace("let limit: u32=4294967295", "let limit: u32=16")
    bounded = bounded.replace("pool.push(text[i])", "(text[i]!=254 and pool.push(text[i]))")
    bounded = bounded.replace("writes.push(change)", "(writes.len!=1 and writes.push(change))")
    (limited / "state.lsrk").write_text(bounded)
    guard = limited / "client.lsrk"
    guard.write_bytes(Path("oracle/state_limit.lsrk").read_bytes())
    guard_wasm = wasm_replay(guard)
    if mode == "fast":
        return
    tests = report.tests(run(laser, "test", client, "--json"), client)
    assert tests["passed"] == wasm
    capacity = report.tests(run(laser, "test", guard, "--json"), guard)
    assert capacity["passed"] == guard_wasm
    if mode == "shared/state":
        return
    proof = {}
    for target in ("native64", "wasm32"):
        data = json.loads(run(laser, "verify", client, "--lean", "--target=" + target, "--json"))
        assert data["ok"] and data["lean_certify_ok"]
        a, t = data["lean_approved_sites"], data["lean_total_sites"]
        proof[target] = dict(approved=a, residual=t-a, functions=data["total_fns"])
    print("Runner state", len(rows), "vectors", tests, "Wasm", wasm, proof)
    if not mode:
        out = d / "evidence.json"
        evidence = json.loads(out.read_text())
        assert evidence["binary_sha256"] == digest(Path(laser))
        evidence["commands"].extend(log)
        evidence["runner_state"] = dict(
            modules={str(src): digest(src) for src in modules}, vectors=len(rows),
            vectors_sha256=digest(vectors), caller_sha256=digest(client),
            tests=tests, wasm=wasm, lean=proof, capacity_16=capacity, capacity_wasm=guard_wasm)
        out.write_text(json.dumps(evidence, indent=2) + "\n")


if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    if mode in ("fast", "shared/state"):
        with tempfile.TemporaryDirectory(dir=d) as root:
            check(Path(root), mode)
    else:
        root = d / "runner"
        root.mkdir(exist_ok=True)
        check(root, mode)
