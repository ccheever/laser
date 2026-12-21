"""Build and check a two-region K caller with two independently placed reader bodies."""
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


def compose(tmp, laser, name, exe=None, *, extra=None):
    (tmp/"both.lsrk").write_text((retained.HERE/"peek.lsrk").read_text() + "\n" +
                                 (HERE/"fetch.lsrk").read_text())
    if extra is None:
        extra = name == "unfolded"
    body = HERE/("extra.lsrm" if extra else "fetch.lsrm")
    linked = ["--require-linked-entries", exe] if exe else []
    return [laser, "query", "entry", tmp/"both.lsrk", "--compose", "fetch", "--providers", "peek",
            "--body", body, "--body", retained.HERE/(name+".lsrm"), "--symbol-prefix",
            name+"_", "--json", *linked]


def emit(tmp, laser, name, f, *, before):
    if before != (name == "indexed"):
        return
    root = "_"+name+"_fetch"
    row = json.loads(sp.check_output(compose(tmp, laser, name)))
    assert row["root"] == root and not row["selectable"] and not row["proved"]
    [proc] = [p for p in row["procedures"] if p["symbol"] == root]
    target = "_"+name+"_peek"
    assert proc["calls"] == [{"index": 7, "link": False, "target": target}]
    assert len(proc["words"]) == 8 and proc["words"][7] == 0x14000000
    print(f".p2align 4\n.globl {root}\n{root}:", file=f)
    for word in proc["words"][:7]:
        print(f".long {word}", file=f)
    print(f"b {target}", file=f)


def extra(tmp, laser, owned):
    miss = sp.run(compose(tmp, laser, "unfolded", extra=False), capture_output=True, text=True)
    assert miss.returncode and "expected caller clobbers" in miss.stderr and "x9" in miss.stderr
    info = json.loads(sp.check_output([
        laser, "build", tmp/"both.lsrk", "--release", "--lean", "--symbol-prefix", "spec_",
        "--emit-abi", tmp/"spec", "--static-lib", tmp/"spec/both.a", "--json"]))
    assert info["ok"] and not info["checks_emitted"]
    assert info["verification_mode"] == "lean4" and info["lean_total"] == info["lean_approved"] == 4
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
    lines = []
    for name in retained.NAMES:
        graph = json.loads(sp.check_output(compose(tmp, laser, name, exe)))
        assert graph["image_blake3"] and not graph["selectable"] and not graph["proved"]
        [proc] = [p for p in graph["procedures"] if p["symbol"] == graph["root"]]
        pc = proc["address"]
        assert f"{pc:016x} T _{name}_fetch" in nm
        branch = readers[name][0] - (pc + 28)
        assert (branch > 0) == (name == "indexed") and branch and branch % 4 == 0
        assert -(1<<27) <= branch < 1<<27
        bits = 0x14000000 | ((branch // 4) & 0x3ffffff)
        words = [*proc["words"][:7], bits]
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
    for name in ("SplitTail", "SplitSites", "SplitRead", "InPlacePolicy", "PageRead",
                 "InPlaceLayout", "InPlaceLoan", "SharedPages", "InPlaceSteps", "SplitProbes"):
        obj = lib/(name+".olean")
        assert not obj.exists()
        src = (lib.parent/"bin" if name == "SplitSites" else HERE)/(name+".lean")
        record += lean("-R", src.parent, "-o", obj, src)
    claims = ("Split.compose Split.meaning Split.refuse Split.fetch Split.stale InPlace.publication InPlace.supplier "
              "InPlace.stop InPlace.held InPlace.access InPlace.preserve InPlace.forward "
              "InPlace.backward InPlace.present InPlace.carry InPlace.linked "
              "InPlace.pinned InPlace.consecutive InPlace.Probes.distinct "
              "InPlace.Probes.overlap InPlace.noAttempt").split()
    audit(record, len(claims))
    for name in claims:
        assert f"'{name}'" in record
    assert (HERE/"SplitProbes.lean").read_text().count("#guard ") == 7
    print(record.strip())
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
