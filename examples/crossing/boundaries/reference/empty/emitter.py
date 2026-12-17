"""Run the actual Ibex3 emitter with a verified replacement for the empty-set query."""
import csv
import json
import os
from pathlib import Path
from statistics import median
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from measure import inspect, study
import summary


def prepare(w):
    study.build(w)
    # Retain the full project and change just the registers and load order.
    old = (w/"words.lsrk").read_text()
    replacement = (HERE/"words.lsrk").read_text().strip()
    start = old.index("fn joined(")
    end = old.index("\n\nfn fits", start)
    assert old[start:end].splitlines()[2:] == replacement.splitlines()[2:]
    (w/"words.lsrk").write_text(old[:start] + replacement + old[end:])
    (w/"fast").rename(w/"prior")
    request = [os.environ["LASER"], "build", "read.lsrk", "--release", "--json",
               "--symbol-prefix", "fast_", "--prove-asm", "--asm-only", "words.count,words.joined",
               "--codegen-group", "read,words", "--value-result", study.PAIRS, "--value-calls",
               "--require-loop-words", "read.value_batch=words.count@11",
               "--require-object-leaf", "read.value_cleared,words.value_local"]
    for out, proof in [("alone", []), ("fast", ["--model-reference", str(study.HERE/"read.lsrk"),
                         "--emit-caller", "read.cleared,ref.read.cleared",
                         "--require-model-eq", "read.cleared=ref.read.cleared"])]:
        receipt = json.loads(study.command(request + proof + ["--emit-abi", out,
                                          "--static-lib", out+"/lib.a"], w))
        assert ("caller_model" in receipt) == bool(proof)
    assert (w/"alone/lib.a").read_bytes() == (w/"fast/lib.a").read_bytes()
    joined = w/"Check.lean"
    joined.write_bytes((w/"fast/caller.lean").read_bytes()+(HERE/"Emitter.lean").read_bytes())
    report = study.command(["lean", "-DwarningAsError=true", joined], HERE.parents[4]/"lean/LaserCheck")
    assert "exactly_empty" in report and "sorryAx" not in report
    print("checked", receipt["caller_model"]["reference"]["id"])


def link(w):
    original = (study.HERE/"driver.rs").read_text()
    before = original[:original.index("    let pooled: Vec<_>")]
    after = original[original.index("    let text = ibex_aot::emit_c_module"):]
    trial = before+(HERE/"consumer.rs").read_text()+"    let data = || black_box(bytes);\n"+after
    for memory in (True, False):
        args, apps = study.applications(w, Path(os.environ["IBEX3"]).resolve(), memory)
        # applications() installs its original driver on each pass.
        (w/"driver.rs").write_text(trial)
        if memory:
            exe = study.link(w, args, study.ARMS, "memory")
            study.command([exe, "check"], w)
            report = study.command([exe, "0", *apps], w)
            assert len(report.splitlines()) == 16 and "queries" in report
            (w/"memory.txt").write_text(report)
        else:
            study.link(w, args+["-Clinker="+str(study.HERE/"relink.py")], study.ARMS, "order0")


def measure(w):
    apps = [w/(name+".ibc") for name in ("mini-react-runtime", "sloppy-react-dashboard")]
    exes = [w/f"order{i}" for i in range(4)]
    _, words = inspect(w, "fast/lib.a", "fast_value_cleared")
    positions = set()
    for exe in exes:
        address, linked = inspect(w, exe, "fast_value_cleared")
        assert words == linked
        positions.add(address)
        study.command([exe, "check"], w)
    assert len(positions) > 1
    print("linked query", words, sorted(positions))
    with (w/"samples.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial in range(36):
            for j in range(4):
                i = (trial+j) % 4
                rows = study.command([exes[i], str(trial), *apps], w).splitlines()
                assert len(rows) == 16
                for row in rows:
                    print(i, row, sep=",", file=out)
            out.flush()


def results(path):
    cells = {}
    with path.open() as f:
        for row in csv.DictReader(f):
            group = cells.setdefault((row["app"], row["case"]), {})
            link = group.setdefault(int(row["link"]), {})
            process = link.setdefault(int(row["trial"]), {})
            assert row["arm"] not in process and float(row["ns"]) > 0
            process[row["arm"]] = float(row["ns"])
    assert len(cells) == 4
    for (app, case), group in sorted(cells.items()):
        print(app, case)
        controls = ("layout", "ship", "control" if case == "emit" else "outside")
        assert set(group) == set(range(4))
        for link in group.values():
            assert set(link) == set(range(36))
            assert all(set(p) == {"fast", *controls} for p in link.values())
        print("ns", {k: round(median(median(p[k] for p in link.values())
                                    for link in group.values()), 2) for k in ("fast", *controls)})
        for control in controls:
            summary.joint.compare(group, "fast/"+control)


if __name__ == "__main__":
    assert __debug__
    if len(sys.argv) == 1:
        results(HERE/"samples.csv")
    else:
        w = Path(sys.argv[1]).resolve()
        prepare(w)
        link(w)
        measure(w)
        results(w/"samples.csv")
