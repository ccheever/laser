"""Replay checked K variants. Only positive inspection data reach Lean."""
# @ref LLP 0049.017.011#checking-the-k-caller
from pathlib import Path
import os
import subprocess
import sys
from blake3 import blake3
import imports

laser, output, templates = sys.argv[1:]
work, library = Path(output), Path(templates)
here = Path(__file__).resolve().parent
baseline = (work / "trial.lsrk").read_text()
model = (library / "portable.lean").read_bytes() + b"\n" + (library / "compose.lean").read_bytes()


def check(text, program):
    seen = text.splitlines()[:2]
    expected = ["-- source BLAKE3 " + blake3(program.encode()).hexdigest(),
                "-- semantics BLAKE3 " + blake3(model).hexdigest()]
    if seen != expected:
        raise ValueError("wrong K source or semantics")
    return text.split("\n", 2)[2]


if (work / "../open/source/Image.lean").read_bytes().count((library / "portable.lean").read_bytes()) != 1:
    raise ValueError("shared image has different portable semantics")
original = check((work / "terms").read_text(), baseline)
print("Verified K source and semantics digests")


def run(name, program, claim):
    folder = work / name
    folder.mkdir()
    (folder / "trial.lsrk").write_text(program)
    text = subprocess.check_output([
        laser, "query", "entry", "trial.lsrk", "--compose", "settle",
        "--providers", "feed,fare,refill", "--proof-input"], cwd=folder, text=True)
    graph = check(text, program)
    if (name in ("baseline", "unrelated")) != (graph == original):
        raise ValueError("unexpected change to graph in " + name)
    (folder / "Export.lean").write_text("import Compose\n" + text)
    probe = (here / "Probe.lean.in").read_text()
    (folder / "Probe.lean").write_text(probe + "\nexample : " + claim + " := by decide +kernel\n")
    def compile_module(mod, *deps, search=".:../shared:../core"):
        subprocess.run(["lean", "-j2", "-M2400", "-DwarningAsError=true", "-o", mod + ".olean",
                        mod + ".lean"], cwd=folder, check=True,
                       env=dict(os.environ, LEAN_PATH=search))
        imports.check(folder, search, mod, *deps)

    compile_module("Export", "../shared/Compose")
    compile_module("Probe", "Export", "../core/Sample")
    if name == "extracted":
        # Recompile the identical universal client proof against the
        # refactored program. The provider proofs stay compiled.
        for mod in ("Connect", "SourceCall", "Use", "ImageCheck"):
            (folder / (mod + ".lean")).write_bytes((here / (mod + ".lean")).read_bytes())
        compile_module("Connect", "Export", "../core/Application")
        compile_module("SourceCall", "Connect")
        compile_module("Use", "SourceCall", "../core/Sample")
        compile_module("ImageCheck", "Use", "../../open/x7/Bound",
                       search=".:../shared:../core:../../open/x7")
    print(name, "checked", claim, flush=True)


positive = 'good 0 "feed" ∧ good 2 "refill" ∧ good 4294967295 "refill"'
run("baseline", baseline, positive)
unused = """fn unused(n:u32)->u32:
  facets no_gc, fuel
  certify no_alloc
  return n

"""
run("unrelated", unused + baseline, positive)
helper = """fn live(packet:u64)->u32:
  facets no_gc, fuel
  certify no_alloc
  return as_u32(packet)

"""
run("extracted", helper + baseline.replace("as_u32(packet)", "live(packet:)"), positive)
run("reversed", baseline.replace("if cached!=0:", "if cached==0:"),
    'good 0 "refill" ∧ good 2 "feed" ∧ ¬ good 2 "refill"')
run("stale", baseline.replace("used:as_u32(packet)", "used:used", 1),
    'probe 0 = some ([3],events "feed" 0 0,some 7) ∧ ¬ good 0 "feed"')
run("half", baseline.replace("as_u32(packet)", "as_u32(packet>>32)", 1),
    'probe 0 = some ([18446744069414584323],events "feed" 5 4294967295,some 7) ∧ ¬ good 0 "feed"')
run("fallthrough", baseline.replace("    return (as_u64(next.price)",
                                   "    if next.price==0: return (as_u64(next.price)"),
    '((probe 2).map fun r => r.2.1.length) = some 4 ∧ ¬ good 2 "refill"')
run("reordered", baseline.replace("  let packet=feed(edges:,edit trail:,used:)\n"
                                  "  let price=fare(trail:,used:as_u32(packet))",
                                  "  let price=fare(trail:,used:used)\n"
                                  "  let packet=feed(edges:,edit trail:,used:)"),
    '((probe 0).map fun r => r.1) = some [3] ∧ ¬ good 0 "feed"')
run("moved", baseline.replace("packet: u64 at 0\n  price: u32 at 8",
                              "price: u32 at 0\n  packet: u64 at 8"),
    'good 0 "feed" ∧ proc_charge.layout = .record (spelling "Receipt") 16 8 '
    '[⟨spelling "price",0,4⟩,⟨spelling "packet",8,8⟩]')
