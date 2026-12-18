"""Require the selected block inside the measured score and replay the client proof."""
import json
import os
import re
from pathlib import Path
import subprocess
import sys

from prove import here, proof
from trial import replay as triples

laser = os.environ["LASER"]
lean_dir = here.parents[2]/"lean/LaserCheck"


def check(cwd, *args):
    return subprocess.check_output(args, cwd=cwd, text=True)


def measured(bench, name, archive):
    # Rebind the complete value entry at each measured address. Its text
    # is relocation-free even if a pointer wrapper elsewhere has a call.
    ids = json.loads((bench/"objects.json").read_text())
    assert all(triples.digest(bench/key) == h for key, h in ids.items())
    start, data = triples.section(bench/(name+".o"))
    symbols = triples.symbols(bench, name+".o")
    member = subprocess.check_output(["llvm-ar", "p", archive, "laser.group.o"])
    assert member == (bench/(name+".o")).read_bytes()
    for fn in ("value_score", "value_plain"):
        sym = "_"+name+"_"+fn
        offset = symbols[sym]
        end = min((a for a in symbols.values() if a > offset), default=start+len(data))
        body = data[offset-start:end-start]
        assert body
        for order in triples.ORDERS:
            for link in triples.LINKS:
                image = order+str(link)
                assert image in ids
                base, code = triples.section(bench/image)
                addr = triples.symbols(bench, image)[sym] - base
                assert addr >= 0 and code[addr:addr+len(body)] == body


def replay(d, bench, name, root, provider="acc"):
    target = d/name
    policy = "patch.acc,patch.extra" if root.name=="staged" else "patch.acc"
    image = bench/"first0"
    data = json.loads(check(d, laser, "build", root/"client.lsrk", "--release", "--prove-asm",
        "--asm-only", policy, "--emit-caller", "client.score,patch.plain", "--open-calls",
        "--codegen-group", "patch,client", "--value-result", "patch.plain,client.score",
        "--value-calls", "--inline-edge", "value:client.score=value:patch.plain",
        "--require-object-leaf", "patch.value_plain,client.value_score",
        "--require-loop-words", "client.value_score=patch."+provider, "--require-linked-entries", image,
        "--symbol-prefix", name+"_", "--emit-abi", name, "--static-lib", name+"/lib.a", "--json"))
    assert not data["caller_verified"] and not data["linked_verified"]
    assert (target/"lib.a").read_bytes() == (bench/name/"lib.a").read_bytes()
    measured(bench, name, target/"lib.a")
    native = data["native"]
    packets = {s["function"]:s for s in data["modules"][0]["assembly"]["selections"]}
    assert {"patch."+s for s in packets} == set(policy.split(","))
    packet = packets[provider]
    words = packet["words"]
    assert len(packet["guarded_sites"])*4 == packet["prefix_bytes"]
    assert all(v["element_bytes"] == 4 for v in packet["views"])
    cycles = native["loop_words"]
    score, = (e for e in native["linked_entries"]["entries"] if e["function"]=="client.value_score")
    assert score["policy"] == "call_free"
    print(root.name, name, provider, "score bytes", score["bytes"], "packet", len(words),
          "cycle", cycles["instructions"], "reads", len(packet["guarded_sites"]))
    (d/(name+".json")).write_text(json.dumps(data, indent=2)+"\n")
    script = (target/"caller.lean").read_text() + proof(root)
    if (root/"Checks.lean.in").is_file():
        script += (root/"Checks.lean.in").read_text()
    model = d/(name+".lean")
    model.write_text(script)
    log = check(lean_dir, "lean", "-DwarningAsError=true", model)
    assert "sorryAx" not in log
    if root == here/"wide":
        print("wide Lean checks passed: omit and duplicate last read on either view,",
              "four signed forms, either short view")
    for thm in ("worker", "correct"):
        line, = (s for s in log.splitlines() if "Triples."+thm+"'" in s)
        print(line)


def direct(d):
    wide = (here/"wide/patch.lsrk").read_text().split("pub fn plain")[0]
    leaf = wide.replace("fn acc", "pub fn acc").replace("block inline", "block")
    (d/"probes.lsrk").write_text(leaf+(here/"probes.lsrk").read_text())
    check(d, laser, "build", "probes.lsrk", "--release", "--prove-asm",
          "--emit-abi", "out", "--static-lib", "out/lib.a", "--json")
    check(d, "clang", "-O3", "-fno-strict-aliasing", "-Wall", "-Wextra", "-Werror", "-Iout",
          here/"probes.c", "out/lib.a", "-o", "probe")
    selected = json.loads((d/"out/selection.json").read_text())["assembly"]
    assert selected["mode"] == "model_equivalence"
    packets = {p["function"]:p["words"] for p in selected["selections"]}
    assert packets.keys() == {"acc", "mixed", "twice", "tied", "added"}
    for symbol, provider in (("acc","acc"), ("mixed","mixed"), ("twice","twice"),
            ("low","tied"), ("high","tied"), ("left","added"), ("right","added")):
        listing = check(d, "llvm-objdump", "--disassemble-symbols=_laser_"+symbol, "probe")
        words = re.findall(r"(?m)^[ \t]*[0-9a-f]+: ([0-9a-f]{8})\s", listing)
        expected = [w[2:] for w in packets[provider]]
        assert expected and any(words[i:i+len(expected)] == expected for i in range(len(words)))
    check(d, d/"probe")
    print("direct guards, overlaps, tied inputs and counted capture passed")
    # A legal opcode with the wrong operands must not pass result equivalence.
    wrong = leaf.replace("umull2 v1.2d, v16.4s, v20.4s", "umull v1.2d, v16.2s, v20.2s")
    assert wrong != leaf
    (d/"wrong.lsrk").write_text(wrong)
    check(d, laser, "query", "machine", "wrong.lsrk", "acc", "--proof-input")
    result = subprocess.run([laser, "build", "wrong.lsrk", "--release", "--prove-asm",
        "--emit-abi", "bad", "--static-lib", "bad/lib.a"], cwd=d, text=True, capture_output=True)
    assert result.returncode and "Lean did not prove" in result.stderr, result.stderr
    assert not (d/"bad").exists()
    print("wrong half refused before publication")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("run with assertions")
    bench, second, third, dest = (Path(p).resolve() for p in sys.argv[1:])
    dest.mkdir()
    direct(dest)
    replay(dest, bench, "fused", here)
    replay(dest, bench, "short", here/"wide")
    more = dest/"variants"
    more.mkdir()
    replay(more, second, "fused", second.parent/"carry")
    replay(more, second, "short", second.parent/"double")
    chained = dest/"staged"
    chained.mkdir()
    replay(chained, third, "short", third.parent/"double")
    replay(chained, third, "fused", third.parent/"staged")
    (chained/"tail").mkdir()
    replay(chained/"tail", third, "fused", third.parent/"staged", "extra")
