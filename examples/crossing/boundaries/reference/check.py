"""Rebuild a frozen K model and check two standalone replacements against it."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
OLD = HERE.parent / "lanes"
VALUES = "read.pair,variants.count_record,variants.count_batch,reduce.batch,reduce.widen"
FROZEN = "ref.read.pair,ref.lanes.checksum,ref.read.run"
COUNT = "read.pair=ref.read.pair"
SUM = "read.checksum=ref.lanes.checksum"


def stage(w, arm):
    work = w/arm
    work.mkdir()
    for name in ("reduce", "variants"):
        shutil.copyfile(HERE.parent/"split"/(name+".lsrk"), work/(name+".lsrk"))
    shutil.copyfile(HERE/"lanes.lsrk", work/"lanes.lsrk")
    live = (HERE/"read.lsrk").read_text()
    if arm == "batch":
        live = live.replace("count_record", "count_batch")
    (work/"read.lsrk").write_text(live)
    return work


def build(work, output, flags, ok=True):
    args = [os.environ["LASER"], "build", "read.lsrk", "--release", "--prove-asm",
            "--codegen-group", "lanes,read,reduce,variants", "--value-result", VALUES,
            "--value-calls", "--require-loop-words", "read.value_pair=reduce.duo@34",
            "--symbol-prefix", work.name+"_", "--json", *flags,
            "--emit-abi", output, "--static-lib", output+"/lib.a"]
    proc = subprocess.run(args, cwd=work, text=True, capture_output=True)
    assert (proc.returncode == 0) == ok, proc.stderr + proc.stdout[:500]
    assert (work/output).exists() == ok
    if not ok:
        assert "replay inconclusive" in proc.stderr, proc.stderr
        return
    data = json.loads(proc.stdout)
    assert json.loads((work/output/"selection.json").read_text()) == data
    return data


def replace(work, pin):
    batch = work.name == "batch"
    roots = ("read.pair,"+FROZEN+",read.checksum" if batch else FROZEN+",read.checksum,read.pair")
    pairs = SUM+","+COUNT if batch else COUNT+","+SUM
    flags = ["--model-reference", str(OLD/"read.lsrk"), "--emit-caller", roots,
             "--require-model-eq", pairs]
    if pin:
        flags += ["--require-model-reference-id", pin]
    ordinary = build(work, "plain", [])
    proof = build(work, "next", flags)
    for key in ("selected", "native_blake3", "graph_blake3", "archive_blake3"):
        assert proof[key] == ordinary[key]
    assert (work/"plain/lib.a").read_bytes() == (work/"next/lib.a").read_bytes()
    model = proof["caller_model"]
    ref = model["reference"]
    assert ref["pinned"] == bool(pin) and (not pin or ref["id"] == pin)
    assert not ref["native"] and not proof["caller_verified"] and not proof["linked_verified"]
    assert len(model["model_equalities"]) == 2
    assert all(not m["success_proved"] for m in model["model_equalities"])
    print(work.name, ref["id"], "ms plain, comparison, reference preparation",
          ordinary["elapsed_ms"], proof["elapsed_ms"], ref["build_ms"])
    # User proofs run separately and do not participate in the compiler build.
    files = [work/"next/caller.lean", OLD/"Carry.lean", HERE.parent/"folds/Folds.lean", HERE/"Success.lean"]
    joined = work/"Success.lean"
    joined.write_bytes(b"".join(f.read_bytes() for f in files))
    report = subprocess.check_output(["lean", "-DwarningAsError=true", joined],
                                     cwd=HERE.parents[3]/"lean/LaserCheck", text=True)
    assert "replaced_count" in report and "replaced_checksum" in report and "sorryAx" not in report
    return ref["id"]


def negatives(w, pin):
    work = stage(w, "wrong")
    source = (work/"read.lsrk").read_text()
    flags = ["--model-reference", str(OLD/"read.lsrk"), "--require-model-reference-id", pin,
             "--emit-caller", FROZEN+",read.checksum", "--require-model-eq", SUM]
    for before, after in (("b=s.hi", "b=s.lo"), ("len%2==0", "len%4==0")):
        assert source.count(before) == 1
        (work/"read.lsrk").write_text(source.replace(before, after))
        build(work, "refused", flags, ok=False)


if __name__ == "__main__":
    assert __debug__
    parser = argparse.ArgumentParser()
    parser.add_argument("work", type=Path)
    parser.add_argument("--pin")
    parser.add_argument("--negative", action="store_true")
    parser.add_argument("--measure", action="store_true")
    args = parser.parse_args()
    w = args.work.resolve()
    if args.measure:
        import measure
        measure.study.build(w)
        measure.bench.build(w)
    else:
        w.mkdir()
    pin = replace(stage(w, "record"), args.pin)
    assert replace(stage(w, "batch"), pin) == pin
    if args.negative:
        negatives(w, pin)
    if args.measure:
        measure.run(w)
