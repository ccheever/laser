"""Lead checks for borrowed stack and public, mutable, full-width edge queries."""
import json
import shutil
import struct

from refusals import Replays, digest, environment, reused
from run import commands, here, laser, literal, oracle, pin, release, run, rust_pin, scratch
from test_report import checked
from workspace import dependency_paths, prepare


def record():
    deps = dependency_paths(run, prepare("stock"))
    for file in ("queries.rs", "edges.rs", "inline.rs"):
        shutil.copyfile(oracle / file, scratch / file)
    run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1",
        *deps, "--extern", f"exact_text={release}/libexact_text.rlib",
        "--extern", f"exact_layout={release}/libexact_layout.rlib", "queries.rs", "-o", "queries")
    run("./queries")


def inline_suite(source):
    data = (scratch / "inline.bin").read_bytes()
    p = 0
    suite = source + "\n" + (oracle/"inline.lsrk").read_text()
    for i in range(24):
        start = p
        for _ in range(4):
            n, = struct.unpack_from("<I", data, p)
            p += 4 + n * 24
        suite += (f"\n@export_abi\nfn test_te_inline_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                  f"\treturn te_inline_replay({literal(data[start:p])})\n")
    assert p == len(data)
    return suite


def edges_suite():
    data = (scratch / "edges.bin").read_bytes()
    p = 0
    suite = (here/"core/edges.lsrk").read_text() + "\n" + (oracle/"edges.lsrk").read_text()
    for i in range(20):
        start = p
        for _ in range(8):
            p += 19 + data[p+8]*10 + data[p+18]
        suite += (f"\n@export_abi\nfn test_te_edges_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                  f"\treturn te_edge_replay({literal(data[start:p])})\n")
    assert p == len(data)
    return suite


def check():
    env = environment(pin, rust_pin, here)
    ledger = here / "mutation-checks.json"
    previous = json.loads(ledger.read_text()) if ledger.exists() else {}
    prior = Replays("queries", env, previous.get("checks", {}).get("queries", {}))
    start = len(commands)
    record()
    inline = inline_suite((here / "core/inline.lsrk").read_text())
    cases = {}
    for name, unit, suite, n in [("inline", "inline_cases.lsrk", inline, 96),
                                 ("edges", "edge_cases.lsrk", edges_suite(), 160)]:
        (scratch / unit).write_text(suite)
        passed = checked(run, laser, unit)["passed"]
        prior.control(unit, suite.encode())
        run(laser, "build", unit, "--target=wasm32", "--lean", "--release", "-o", "replay.wasm")
        wasm = int(run("node", oracle / "wasm.mjs"))
        assert wasm == passed and passed > 0
        cases[name] = dict(vectors=n, sha256=digest((scratch / (name+".bin")).read_bytes()),
                           suite=digest(suite.encode()), passed_per_arm=passed, wasm=wasm)
    refused = {}
    for key, old, new in [
        ("inline_epoch", "row.generation==generation", "true"),
        ("inline_decoration", "rows[depth-1].decorated!=0", "false"),
        ("inline_drain", "return as_i64(at)", "return as_i64(at)+1"),
        ("inline_neighbor", "row.position==position-1", "row.position<position"),
        ("inline_place", "kind==4 and outside", "kind==4 or outside"),
    ]:
        assert inline.count(old) == 1, key
        filename = key + ".lsrk"
        source = inline.replace(old, new).encode()
        (scratch / filename).write_bytes(source)
        row = prior.previous(filename, source)
        if row is None:
            count = checked(run, laser, filename, failure=True)["failed"]
            row = [count, prior.key(filename, source, count)]
        else:
            commands.append(f"{reused}{filename} {row[1]}")
        refused[key] = row
    result = dict(compiler_pin=pin, rust_pin=rust_pin, cases=cases, commands=commands[start:],
                  mutations_refused={key: row[0] for key, row in refused.items()})
    (here / "queries.json").write_text(json.dumps(result, indent=2)+"\n")
    print("Borrowed queries", cases, flush=True)
    return refused


if __name__ == "__main__":
    check()
