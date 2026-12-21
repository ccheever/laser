"""Replay K's retained reader and its independent Arm64 proof in one build."""
# @ref LLP 0049.017.014#chunk-contracts
import argparse
from pathlib import Path
import subprocess as sp
import sys
import tempfile
from time import perf_counter

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"retained"))
import check as retained

O2 = "ef7747f757f2e513a5b0f6f304e7ec5dc28bf9f6"
MODEL = "af5086ea93b3b41e989462d01991333ff78d5553"


def committed(root, revision, name):
    return sp.check_output(["git", "cat-file", "blob", f"{revision}:{name}"], cwd=root)


def dependencies(lib, lean, o2, model, *, revision=O2):
    # Import O2's dependency finder without running its checkout builder.
    tmp = lib.parent/"independent"
    tmp.mkdir()
    (tmp/"armkit.py").write_bytes(committed(o2, revision, "o2/lean/armkit.py"))
    sys.path.insert(0, str(tmp))
    import armkit
    assert armkit.MODEL == MODEL
    armkit.SRC = tmp/"arm64-semantics"
    spec = committed(model, MODEL, "arm64-semantics/lean-toolchain")
    assert spec.strip() == b"leanprover/lean4:v4.36.0"
    # Only the dependency closure of the pure step semantics enters the proof.
    paths = ["AsmCore/Memory.lean", "AsmCore/ExecStatus.lean", "AsmCore/Pure", "Arm64/Trusted/ISA"]
    entries = sp.check_output(["git", "ls-tree", "-r", "--name-only", MODEL, "--",
                               *("arm64-semantics/"+p for p in paths)], cwd=model, text=True)
    for path in entries.splitlines():
        if path.endswith(".lean"):
            (tmp/path).parent.mkdir(exist_ok=True, parents=True)
            (tmp/path).write_bytes(committed(model, MODEL, path))
    start = perf_counter()
    seen = set()
    for path in armkit.closure(armkit.TARGET, seen):
        obj = (lib/path).with_suffix(".olean")
        obj.parent.mkdir(exist_ok=True, parents=True)
        assert not obj.exists()
        lean("-DautoImplicit=false", "-DrelaxedAutoImplicit=false",
             "-R", armkit.SRC, "-o", obj, armkit.SRC/path)
    built = perf_counter()
    (lib/"O2").mkdir()
    # Cells and Save import Effects, which imports the decoder Image.
    # The reader proofs do not use any Ibex decoder theorem.
    for name in ("Path", "Edges", "Image", "Effects", "Cells", "Save"):
        path = lib/"O2"/(name+".lean")
        path.write_bytes(committed(o2, revision, "o2/lean/isa/"+path.name))
        lean("-o", path.with_suffix(".olean"), path)
    print(f"{len(seen)} Arm64 modules {built-start:.3f}s, O2 {perf_counter()-built:.3f}s")


def verify(lib, lean, o2, model, *, revision=O2):
    from cuts import audit
    dependencies(lib, lean, o2, model, revision=revision)
    start = perf_counter()
    record = ""
    for name in ("GateISA", "ReplyISA", "PathsISA", "InstallISA", "Physical", "ResidentISA",
                 "Acquired", "LayoutISA", "Images", "Sensitivity", "Visits", "Coexist"):
        obj = lib/(name+".olean")
        assert not obj.exists()
        record += lean("-R", HERE, "-o", obj, HERE/(name+".lean"))
    audit(record, 16)
    for name in ("Images.scaled", "Images.separate", "Images.generated", "Images.allImages",
                 "ReaderISA.retain", "ReaderISA.refused", "ReaderISA.physical",
                 "ReaderISA.installed", "ReaderISA.Sample.absent", "ReaderISA.Sample.exampleRead",
                 "ReaderISA.safe", "ReaderISA.refusedSafe", "ReaderISA.Sample.acceptedPair",
                 "ReaderISA.Sample.during", "Sensitivity.distinction", "Sensitivity.noTruncation"):
        assert f"'{name}'" in record
    print(record.strip())
    print(f"Independent reader checks {perf_counter()-start:.3f}s")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires Python assertions")
    cli = argparse.ArgumentParser(description=__doc__)
    for name in ("laser", "p", "ultra", "bundle", "o2", "model"):
        cli.add_argument(name, type=Path)
    args = {k: v.resolve() for k, v in vars(cli.parse_args()).items()}
    o2, model = args.pop("o2"), args.pop("model")
    with tempfile.TemporaryDirectory() as folder:
        retained.run(Path(folder).resolve(), **args,
                     independent=lambda lib, lean: verify(lib, lean, o2, model))
