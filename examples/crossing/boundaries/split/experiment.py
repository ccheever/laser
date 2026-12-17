"""Replay the Ibex3 extraction with the original controls and four link orders."""
from pathlib import Path
import json
import os
import re
import shutil
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "lanes"))
import bench
from bench import study

ROOTS = "read.pair,lanes.checksum,read.run,read.by_batch,read.by_record"
VALUES = ("read.run,lanes.delayed,read.pair,lanes.paired,read.by_batch,read.by_record,"
          "variants.count_batch,variants.count_record,reduce.batch,reduce.widen")


def build(w):
    for f in ("read", "reduce", "variants"):
        shutil.copyfile(HERE/(f+".lsrk"), w/(f+".lsrk"))
    request = [os.environ["LASER"], "build", "read.lsrk", "--release", "--prove-asm",
               "--value-result", VALUES, "--value-calls", "--codegen-group", "lanes,read,reduce,variants",
               "--symbol-prefix", "carry_", "--emit-caller", ROOTS,
               "--require-model-eq", "read.by_batch=read.pair,read.by_record=read.pair",
               "--require-loop-words", "read.value_by_record=reduce.duo@34",
               "--emit-abi", "carry", "--static-lib", "carry/lib.a", "--json"]
    data = json.loads(study.command(request, w))
    assert data["caller_model"]["substitution"] == "lean4"
    model = (w/"carry/caller.lean").read_text() + "\nopen Laser.Machine.P0\n"
    for proof in [bench.HERE/"Carry.lean", HERE.parent/"folds/Folds.lean", HERE/"Compare.lean"]:
        model += proof.read_text()
    proof = w/"Extract.lean"
    proof.write_text(model)
    report = study.command(["lean", "-DwarningAsError=true", proof], HERE.parents[3]/"lean/LaserCheck")
    assert "extracted_counts" in report and "sorryAx" not in report
    print(report)


def reordered(w):
    # Reverse the dependencies, public definitions and requested roots.
    w.mkdir()
    shutil.copyfile(bench.HERE/"lanes.lsrk", w/"zlanes.lsrk")
    for stem in ("variants", "reduce"):
        shutil.copyfile(HERE/(stem+".lsrk"), w/(stem+".lsrk"))
    source = (HERE/"read.lsrk").read_text().replace("lanes.lsrk", "zlanes.lsrk")
    imports, run, pair, batch, record = source.split("\n\n")
    imports = "\n".join(reversed(imports.splitlines()))
    (w/"read.lsrk").write_text("\n\n".join([imports, batch, record.strip(), run, pair])+"\n")
    request = [os.environ["LASER"], "build", "read.lsrk", "--release", "--prove-asm",
               "--emit-caller", "read.by_record,read.by_batch,read.pair",
               "--require-model-eq", "read.by_batch=read.pair,read.by_record=read.pair",
               "--emit-abi", "new", "--static-lib", "new/lib.a", "--json"]
    model = json.loads(study.command(request, w))["caller_model"]
    assert model["bindings"][0]["name"] == "reduce.duo"
    assert len(model["model_equalities"]) == 2


def counterexamples(w):
    # Record two observable counterexamples independently of proof search.
    # Reverse the imports to avoid relying on the positive provider order.
    w.mkdir()
    shutil.copyfile(bench.HERE/"lanes.lsrk", w/"lanes.lsrk")
    shutil.copyfile(HERE/"reduce.lsrk", w/"reduce.lsrk")
    imports = (HERE/"read.lsrk").read_text().splitlines(keepends=True)
    imports[:2] = reversed(imports[:2])
    (w/"read.lsrk").write_text("".join(imports))
    source = (HERE/"variants.lsrk").read_text()
    for before, after in [("d=s.d\n", "d=s.c\n"), ("data.len%4==0", "data.len%8==0")]:
        assert before in source
        source = source.replace(before, after, 1)
    (w/"variants.lsrk").write_text(source)
    request = [os.environ["LASER"], "build", "read.lsrk", "--release", "--prove-asm",
               "--emit-caller", "read.pair,read.by_batch,read.by_record",
               "--emit-abi", "bad", "--static-lib", "bad/lib.a", "--json"]
    receipt = json.loads(study.command(request, w))
    assert "model_equalities" not in receipt["caller_model"]
    proof = w/"Failures.lean"
    proof.write_bytes((w/"bad/caller.lean").read_bytes() + (HERE/"Failures.lean").read_bytes())
    study.command(["lean", "-DwarningAsError=true", proof], HERE.parents[3]/"lean/LaserCheck")


def trial_source():
    # Keep the rotation length and all Rust arms. Replace two less
    # relevant boundary controls, and extend the independent oracle.
    source = (bench.HERE/"trial.rs").read_text()
    for name, old, export in [("by_batch", "out_split", "run"), ("by_record", "out_pair", "pair")]:
        marker = f'("{old}", &mut || {{\n                        apply!($apply, |s| edge::value_{export}('
        assert source.count(marker) == 1
        source = source.replace(marker, marker.replace(old, name).replace("edge::value_"+export, "carry::value_"+name))
    probe = """    if rem.is_empty() {
        let want = truth(input);
        assert_eq!(carry::value_by_record(input).unwrap(), want);
        assert_eq!(carry::value_by_batch(input).unwrap(), want);
    } else {
        assert!(carry::value_by_record(input).is_err());
        assert!(carry::value_by_batch(input).is_err());
    }
"""
    source = source.replace("    seeded(input,", probe+"    seeded(input,")
    probe = """    let product = extracted::update(a,b,c,d,input);
    if input.len() >= 8 {
        let row = product.unwrap();
        for (i, got) in [row.a, row.b, row.c, row.d].into_iter().enumerate() {
            let mut bytes = seed[i].to_le_bytes();
            for v in [input[i],input[4+i]] {
                for (x,y) in bytes.iter_mut().zip(v.to_le_bytes()) {
                    *x=x.wrapping_add(y.count_ones() as u8);
                }
            }
            assert_eq!(got,u64::from_le_bytes(bytes));
        }
    } else {
        assert!(product.is_err());
    }
"""
    source = source.replace("    let [a, b, c, d] = seed;", "    let [a, b, c, d] = seed;\n"+probe)
    assert source.count("extracted::update") == source.count("value_by_record(input).unwrap()") == 1
    return '#[path = "carry/reduce.rs"] mod extracted;\n' + source


def inspect(w, exe, name):
    listing = study.command(["llvm-objdump", "--disassemble-symbols=_carry_value_"+name, exe], w)
    rows = re.findall(r"^\s*([a-f0-9]+):\s+([a-f0-9]{8})\s", listing, re.M)
    expected = (HERE/(name+".words")).read_text().split()
    start = int(rows[0][0], 16)
    assert [int(a,16) for a,_ in rows] == [start+4*i for i in range(len(expected))]
    assert [word for _,word in rows] == expected
    assert not re.search(r"\b(bl|blr|sp)\b", listing)
    return start


def measure(w, apps):
    exes = [w/f"order{i}" for i in range(4)]
    for name in ("pair","by_batch","by_record"):
        inspect(w, "carry/lib.a", name)
        assert len(set(inspect(w, p, name) for p in exes)) > 1
    for p in exes:
        study.command([p, "check"], w)
    with (w/"samples.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial in range(32):
            for j in range(4):
                i = (trial+j) % 4
                data = study.command([exes[i], str(trial), *apps], w)
                assert len(data.splitlines()) == 96
                for line in data.splitlines():
                    print(i, line, sep=",", file=out)
            out.flush()


if __name__ == "__main__":
    assert __debug__
    w = Path(sys.argv[1]).resolve()
    study.build(w)
    bench.build(w)
    (w/"carry").rename(w/"original")
    build(w)
    reordered(w/"reordered")
    counterexamples(w/"changed")
    for memory in (True, False):
        args, apps = study.applications(w, Path(os.environ["IBEX3"]).resolve(), memory)
        bench.link(w, args, apps, memory, trial_source())
    measure(w, apps)
