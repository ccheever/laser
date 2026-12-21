"""Build and check two-region K callers with two independently placed reader bodies."""
# @ref LLP 0049.017.014#chunk-contracts
import argparse
import json
from pathlib import Path
import shutil
import subprocess as sp
import sys
import tempfile
from time import perf_counter

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from induction import replay as staging
from installed import replay as installed
from installed.replay import retained

BODIES = {"indexed": "fetch", "unfolded": "extra", "swap": "swap", "forked": "branch", "relay": "relay"}


def entries(name):
    return (name, "fetch") if name in ("indexed", "unfolded") else ("unfolded", name)


def compose(tmp, laser, name, exe=None, *, missing=False):
    prefix, root = entries(name)
    spec = tmp/("both.lsrk" if root == "fetch" else root+".lsrk")
    source = (HERE/"fetch.lsrk").read_text()
    assert source.count("fn fetch(") == 1
    callee = "forked" if name == "relay" else root
    source = (retained.HERE/"peek.lsrk").read_text() + "\n" + source.replace("fn fetch(", f"fn {callee}(")
    bodies = ["--body", HERE/("fetch.lsrm" if missing else BODIES[name]+".lsrm")]
    if name == "relay":
        source += "\n" + (HERE/"relay.lsrk").read_text()
        bodies.extend(["--body", HERE/"branch.lsrm"])
    spec.write_text(source)
    leaf = "indexed" if name == "indexed" else "unfolded"
    linked = ["--require-linked-entries", exe] if exe else []
    return [laser, "query", "entry", spec, "--compose", root, "--providers", "peek",
            *bodies, "--body", retained.HERE/(leaf+".lsrm"), "--symbol-prefix",
            prefix+"_", "--json", *linked]


def emit(tmp, laser, name, f, *, before):
    if name == "unfolded" and before:
        caller(tmp, laser, "swap", f)
    if before == (name == "indexed"):
        caller(tmp, laser, name, f)
    if name == "unfolded" and not before:
        caller(tmp, laser, "forked", f)
        caller(tmp, laser, "relay", f)


def caller(tmp, laser, name, f):
    prefix, entry = entries(name)
    root = f"_{prefix}_{entry}"
    row = json.loads(sp.check_output(compose(tmp, laser, name)))
    assert row["root"] == root and not row["selectable"] and not row["proved"]
    [proc] = [p for p in row["procedures"] if p["symbol"] == root]
    target = "_"+prefix+("_forked" if name == "relay" else "_peek")
    last = len(proc["words"]) - 1
    assert last > 0
    assert proc["calls"] == [{"index": last, "link": False, "target": target}]
    assert proc["words"][last] == 0x14000000
    print(f".p2align 4\n.globl {root}\n{root}:", file=f)
    for word in proc["words"][:-1]:
        print(f".long {word}", file=f)
    print(f"b {target}", file=f)


def extra(tmp, laser, owned):
    miss = sp.run(compose(tmp, laser, "unfolded", missing=True), capture_output=True, text=True)
    assert miss.returncode and "expected caller clobbers" in miss.stderr and "x9" in miss.stderr
    info = json.loads(sp.check_output([
        laser, "build", tmp/"both.lsrk", "--release", "--lean", "--symbol-prefix", "spec_",
        "--emit-abi", tmp/"spec", "--static-lib", tmp/"spec/both.a", "--json"]))
    assert info["ok"] and not info["checks_emitted"]
    assert info["verification_mode"] == "lean4" and info["lean_total"] == info["lean_approved"] == 4
    other = json.loads(sp.check_output([
        laser, "build", tmp/"relay.lsrk", "--release", "--lean", "--symbol-prefix", "chain_",
        "--emit-abi", tmp/"chain", "--static-lib", tmp/"chain/relay.a", "--json"]))
    assert other["ok"] and not other["checks_emitted"] and other["verification_mode"] == "lean4"
    assert other["lean_total"] == other["lean_approved"] > 0
    print("relay source checks", other["lean_approved"])
    shutil.copyfile(HERE/"split.rs", owned/"split.rs")
    return ("spec/both.a",)


def inspect(tmp, laser, exe, readers, nm, start, offset, text):
    # The portable control is the final body in this two-export archive.
    # The linker can fold spec_peek into portable_peek or discard it.
    obj = tmp/"spec/both.a"
    symbols = sp.check_output(["nm", "-n", obj], text=True).splitlines()
    exports = [s for s in symbols if " T " in s]
    assert [s.split()[-1] for s in exports] == ["_spec_peek", "_spec_fetch"]
    index, remain = divmod(int(exports[1].split()[0], 16), 4)
    control = retained.object_words(obj, exports)[index:]
    assert not remain and control
    [pc] = [int(line.split()[0], 16) for line in nm if line.endswith(" T _spec_fetch")]
    retained.validate(start, offset, text, offset+pc-start, pc, control)
    print("spec_fetch", hex(pc), len(control), "words")
    lines, checked = [], {}
    for name in BODIES:
        leaf = "indexed" if name == "indexed" else "unfolded"
        prefix, entry = entries(name)
        graph = json.loads(sp.check_output(compose(tmp, laser, name, exe)))
        assert graph["image_blake3"] and not graph["selectable"] and not graph["proved"]
        [proc] = [p for p in graph["procedures"] if p["symbol"] == graph["root"]]
        pc = proc["address"]
        assert f"{pc:016x} T _{prefix}_{entry}" in nm
        [peer] = [p for p in graph["procedures"] if p["symbol"] == "_"+prefix+"_peek"]
        assert (peer["address"], peer["words"]) == readers[leaf]
        target = readers[leaf][0]
        if name == "relay":
            [mid] = [p for p in graph["procedures"] if p["symbol"] == "_unfolded_forked"]
            assert mid == checked["forked"]
            target = mid["address"]
        checked[name] = proc
        branch = target - (pc + 4*(len(proc["words"])-1))
        assert (branch > 0) == (name in ("indexed", "swap")) and branch and branch % 4 == 0
        assert -(1<<27) <= branch < 1<<27
        bits = 0x14000000 | ((branch // 4) & 0x3ffffff)
        words = [*proc["words"][:-1], bits]
        assert words == proc["words"]
        retained.validate(start, offset, text, proc["file_offset"], pc, words)
        retained.controls(start, offset, text, proc["file_offset"], pc, words)
        lines.append(f"def {name} : Caller := ⟨{pc},{words}⟩")
        print("linked tail", name, hex(pc), branch, words)
    (tmp/"SplitSites.lean").write_text("import SplitTail\nnamespace Split\n"+"\n".join(lines)+"\nend Split\n")


def verify(lib, lean, o2, model):
    installed.verify(lib, lean, o2, model, revision=staging.O2)
    start = perf_counter()
    for name, src in (("Source", "Core"), ("Induction", "isa/Induction")):
        path = lib/"O2"/(name+".lean")
        path.write_bytes(installed.committed(o2, staging.O2, f"o2/lean/{src}.lean"))
        lean("-o", path.with_suffix(".olean"), path)
    for folder, names in [(HERE.parent/"cells", "Twin Attempt DeliveredPair OneRow"),
                          (staging.HERE, "StageEntry Chunks Cycle StageCall Represent StagePair SupplyISA")]:
        for name in names.split():
            assert not (lib/(name+".olean")).exists()
            lean("-R", folder, "-o", lib/(name+".olean"), folder/(name+".lean"))
    print(f"Supplier dependencies {perf_counter()-start:.3f}s")
    from cuts import audit
    record = ""
    start = perf_counter()
    for name in ("WireValues", "WireOps", "WireFlow", "WireCheck", "SplitTail",
                 "SplitSites", "SplitRead", "InPlacePolicy", "PageRead",
                 "InPlaceLayout", "InPlaceLoan", "SharedPages",
                 "InPlaceRelay", "InPlaceSteps", "SplitProbes"):
        obj = lib/(name+".olean")
        assert not obj.exists()
        folder = HERE.parent/"routing" if name.startswith("Wire") else HERE
        src = (lib.parent/"bin" if name == "SplitSites" else folder)/(name+".lean")
        record += lean("-R", src.parent, "-o", obj, src)
    claims = ("Wires.sound Wires.projection Wires.checked Split.compose Split.meaning Split.refuse Split.fetch "
              "Split.stale InPlace.recover InPlace.Relay.refused "
              "InPlace.publication InPlace.supplier InPlace.rescheduledRead "
              "InPlace.Relay.link InPlace.Relay.site InPlace.Relay.enter InPlace.Relay.loan "
              "InPlace.Relay.through InPlace.Relay.stale "
              "InPlace.Relay.linked InPlace.Relay.retained "
              "InPlace.stop InPlace.held InPlace.access InPlace.preserve InPlace.forward "
              "InPlace.backward InPlace.present InPlace.carry InPlace.linked "
              "InPlace.rescheduled InPlace.branched InPlace.alternatives InPlace.chain "
              "InPlace.pinned InPlace.branchedRead InPlace.consecutive InPlace.Probes.distinct "
              "InPlace.Probes.overlap InPlace.noAttempt").split()
    audit(record, len(claims))
    for name in claims:
        assert f"'{name}'" in record
    assert (HERE/"SplitProbes.lean").read_text().count("#guard ") == 37
    print(record.strip())
    print(len(claims), "audits and 37 guard groups on two-region callers")
    print(f"Two-region proofs and controls {perf_counter()-start:.3f}s")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires Python assertions")
    cli = argparse.ArgumentParser(description=__doc__)
    for name in ("laser", "p", "ultra", "bundle", "o2", "model"):
        cli.add_argument(name, type=Path)
    args = {k: v.resolve() for k, v in vars(cli.parse_args()).items()}
    o2, model = args.pop("o2"), args.pop("model")
    with tempfile.TemporaryDirectory() as folder:
        retained.run(Path(folder).resolve(), **args, adapter=sys.modules[__name__],
                     independent=lambda lib, lean: verify(lib, lean, o2, model))
