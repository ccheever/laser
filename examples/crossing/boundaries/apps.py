"""Run after replay.py. Use the original Ibex3 Rust engine for comparison."""
import csv
import hashlib
from pathlib import Path
import random
import shutil
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]/"ibex3/bytecode"))
from scan import engine

RUNS = 60


def trial(work, root, joint=(), order=None, runs=RUNS):
    source = root/"crates/ibex-aot/src/analyze.rs"
    assert hashlib.sha256(source.read_bytes()).hexdigest() == (
        "2e7d2b5ec8bf17b2fa10ca927d1e8c85dc5f0eb2e1c99fe9df9c0678fdb7c2d4")
    libs = engine(root)
    apps = []
    for name in ("mini-react-runtime", "sloppy-react-dashboard"):
        out = work/(name+".ibc")
        subprocess.run([libs["ibex3c"], root/f"bench/apps/{name}.tsx", "-o", out], check=True)
        apps.append(out)
    shutil.copyfile(HERE/"apps.rs", work/"apps.rs")
    exe = work/"apps"
    args = ["rustc", "+1.99.1", "--edition=2024", "-Copt-level=3", "-Ctarget-cpu=native",
            "-Cpanic=abort", "-Ccodegen-units=1", "-Clto=fat", "-L", f"dependency={libs['ibex_aot'].parent}"]
    for name in ("ibex_aot", "ibex_bc"):
        args += ["--extern", f"{name}={libs[name]}"]
    if joint:
        opaque = work/"opaque.o"
        subprocess.run(["rustc", "+1.99.1", "--edition=2024", "--crate-type=lib",
                        "-Copt-level=3", "-Ctarget-cpu=native", "-Cpanic=abort",
                        "--emit=obj", HERE/"joint/opaque.rs", "-o", opaque], check=True)
        bindings = (work/"root/out/words.rs").read_text().replace("root_", "opaque_")
        (work/"opaque.rs").write_text(bindings)
        (work/"hand.rs").write_text(bindings.replace("opaque_value_length", "hand_value_length"))
        args += ["--cfg", "joint", "-C", f"link-arg={opaque}"]
    for tag in (order or ("root", "relocated", *joint)):
        lib = work/tag/("round.a" if tag == "round" else "out/lib.a")
        args += ["-C", f"link-arg={lib}"]
    subprocess.run([*args, work/"apps.rs", "-o", exe], check=True)
    with (work/"apps.csv").open("w") as f:
        print("trial,app,sets,arm,ns", file=f)
        for i in range(runs):
            f.write(subprocess.check_output([exe,str(i),*apps], text=True))
    if not joint:
        summarize(work/"apps.csv")


def summarize(file):
    cells = {}
    with file.open() as f:
        for r in csv.DictReader(f):
            trial_id = int(r["trial"])
            cells.setdefault((r["app"],r["sets"]),{}).setdefault(r["arm"],{})[trial_id] = float(r["ns"])
    rng = random.Random(131)
    for label, times in cells.items():
        print(*label, "ns", {k: round(median(v.values()),1) for k,v in times.items()})
        for a,b in [("root","shipping"), ("root","separate"), ("root","provider"),
                    ("root","moved"), ("packed","rust_packed"), ("packed","rust_neon"),
                    ("fill","shipping"), ("fill","set_neon")]:
            pairs = [times[a][i]/times[b][i] for i in range(RUNS)]
            s = sorted(median(rng.choices(pairs,k=RUNS)) for _ in range(10000))
            print(f"  {a}/{b} {median(pairs):.3f} [{s[249]:.3f}, {s[9749]:.3f}]")


if __name__ == "__main__":
    path = Path(sys.argv[1]).resolve()
    if path.is_file():
        summarize(path)
    else:
        trial(path, Path(sys.argv[2]).resolve())
