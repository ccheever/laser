"""Darwin Arm64 replay of LLP 0049.009.000. Pass an empty scratch directory."""
import csv
import json
from pathlib import Path
import random
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from replay import LASER, run

ORACLE = HERE/"oracle"
OLD = "init give drop feed fast dump mix digest lookup take".split()
NEW = "merge merge_fast transfer revise handoff".split()
ARMS = {"k":"idx_", "same":"idx_", "raw":"raw_", "scan":"scan_", "checked":"checked_"}
TYPES = dict(zip(NEW, ["Merge", "Merge", "Transfer", "Revise", "Handoff"]))
TYPES.update(lookup="Lookup", take="__typeof__(idx_dump)")


def headers(work, arms):
    for names, path, table in [(OLD,"apis","Api arms"), (NEW,"changes","Changes changes")]:
        declarations = set()
        rows = []
        for label, prefix in arms.items():
            row = []
            for name in names:
                symbol = prefix+name
                ty = TYPES.get(name, f"__typeof__(idx_{name})")
                declarations.add(f"extern {ty} {symbol};")
                row.append(symbol)
            if names == OLD:
                row = [f'"{label}"', *row, "NULL"]
            rows.append("{"+",".join(row)+"}")
        (work/(path+".h")).write_text("\n".join(sorted(declarations))+
            "\nstatic const "+table+"[]={\n"+",\n".join(rows)+"\n};\n")


def controls(work, column):
    result = []
    for tag in ("raw", "scan", "checked"):
        src = work/(tag+".rs")
        src.write_text((ORACLE/"index.rs").read_text().replace("idx_", ARMS[tag]))
        obj = work/(tag+(".a" if tag=="checked" else ".o"))
        mode = ["--crate-type=staticlib", "--cfg", "checked"] if tag=="checked" else [
            "--crate-type=lib", "--emit=obj"]
        run("rustc", "+1.99.1", "--edition=2024", "-O", "-Cpanic=abort", "-Ccodegen-units=1",
            *mode, *(["--cfg","preflight"] if tag=="scan" else []),
            *(["--cfg","column"] if column else []), src, "-o", obj)
        result.append(obj)
    return result


def link(work, column, files, arms, label):
    headers(work, arms)
    exe = work/label
    run("clang", "-std=c11", "-O3", "-Wall", "-Wextra", "-Werror", "-I", work,
        f"-DCOLUMN={int(column)}", ORACLE/"trial.c", *files, "-Wl,-dead_strip", "-o", exe)
    subprocess.run([exe], check=True, timeout=90)
    return exe


def build(work, column):
    rust = controls(work, column)
    kernel = (HERE/"kernels.lsrk").read_text()
    (work/"kernels.lsrk").write_text(kernel.replace("bool=false","bool=true") if column else kernel)
    (work/"index.lsrk").write_bytes((HERE/"index.lsrk").read_bytes())
    for label, command in [("portable",["--portable-blocks","--force-all-checks"]),
                           ("selected",["--prove-asm","--asm-only","mix"])]:
        archive = work/label/"libtrial.a"
        report = json.loads(run(LASER, "build", "kernels.lsrk", "--release", *command,
            "--storage", "index.lsrk", "--emit-abi", archive.parent, "--static-lib", archive,
            "--json", cwd=work))
        assert report == json.loads((archive.parent/"selection.json").read_text())
        assert report["storage"]["verified_by_lean"] is False
        assert not report["caller_verified"] and not report["linked_verified"]
        if label == "portable":
            link(work, column, [archive], {"portable":"idx_"}, "forced")
        else:
            assert [s["function"] for s in report["assembly"]["selections"]] == ["mix"]
            assert len(report["storage"]["exports"]) == 15
    objects = [archive, *rust]
    return [link(work,column,objects[::d],ARMS,label) for d,label in [(1,"forward"),(-1,"reverse")]]


def analyze(data):
    rng = random.Random(117)
    for layout in ("row", "column"):
        for case in ("transfer","late","equal","larger"):
            sample = [r for r in data if r["layout"]==layout and r["case"]==case]
            def times(arm):
                return [float(row[arm]) for row in sample]
            k = times("k")
            print(layout,case,"ns",*[f"{median(times(a)):.2f}" for a in ARMS])
            for arm in list(ARMS)[1:]:
                ratios = [a/b for a,b in zip(k, times(arm))]
                boots = sorted(median(rng.choices(ratios,k=len(ratios))) for _ in range(5000))
                print(arm, *(f"{x:.3f}" for x in [median(ratios),boots[124],boots[4874],
                                                  median(ratios[::2]),median(ratios[1::2])]))


def main(root, pairs):
    root.mkdir()
    images = {}
    for layout in ("row","column"):
        work = root/layout
        work.mkdir()
        images[layout] = build(work,layout=="column")
    rows = []
    for i in range(pairs):
        for layout in list(images)[::1-2*(i%2)]:
            result = run(images[layout][i%2], str(i//2 + (i%2)*len(ARMS)))
            by_job = {}
            for case, arm, reps, elapsed in csv.reader(result.splitlines()):
                row = by_job.setdefault(case,dict(layout=layout,case=case,pair=i))
                row[arm] = int(elapsed)/int(reps)
            assert len(by_job)==4 and all(set(ARMS)<=r.keys() for r in by_job.values())
            rows.extend(by_job.values())
    if rows:
        with (root/"pairs.csv").open("w") as f:
            writer = csv.DictWriter(f, fieldnames=list(rows[0]))
            writer.writeheader()
            writer.writerows(rows)
        analyze(rows)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), int(sys.argv[2]) if len(sys.argv)>2 else 24)
