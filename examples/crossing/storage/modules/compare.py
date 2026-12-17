"""Replay LLP 0049.009.001–2 on Darwin Arm64. Supply LASER and a new directory."""
import csv
import json
import os
from pathlib import Path
import random
import re
import runpy
from statistics import median
from subprocess import check_output
import sys

HERE = Path(__file__).resolve().parent
IBEX = HERE.parents[2]/"ibex3/bytecode/scan_checks"
LASER = Path(os.environ["LASER"]).resolve()
# Complete forward and reverse rotations across both eight and ten arms.
TRIALS = 80
FORCED = ["--portable-blocks", "--force-all-checks"]
PLAIN = ["--portable-blocks"]
EXACT = ["--prove-asm"]


def call(*args):
    return check_output(args, text=True)


def sources(work):
    checks = runpy.run_path(str(IBEX/"compare.py"))
    linear, = (s for name, s, _ in checks["programs"]() if name == "linear")
    block, entry = linear.split("@export_abi")
    (work/"block.lsrk").write_text(block.replace("fn part(", "pub fn part("))
    (work/"entry.lsrk").write_text('from "block.lsrk" import part\n\n@export_abi' + entry)
    (work/"joined.lsrk").write_text(linear)
    start = entry.index("  let hi=part(")
    whole = entry[:start] + "  return part(defs:,uses:,edit incoming:,edit after:,high:n,low:0,edit state:)\n"
    (work/"whole.lsrk").write_text('from "block.lsrk" import part\n\n@export_abi'+whole)
    for name in ["keys", "counts", "batch", "low", "bytekeys"]:
        (work/f"{name}.lsrk").write_text((HERE/f"{name}.lsrk").read_text())
    # Always recheck before sample, including the no-edit path.
    batch = (work/"batch.lsrk").read_text()
    guard = "    if not fits(keys:): return 0"
    assert batch.count(guard) == 1
    (work/"repeat.lsrk").write_text(batch.replace(guard, guard[2:]))
    before = "  for i in 0..<keys.len:\n    if keys[i]>=256: return false\n  return true"
    after = "  var bits:u32=0\n  for i in 0..<keys.len:\n    bits=bits|keys[i]\n  return bits<256"
    assert batch.count(before) == 1
    (work/"fold.lsrk").write_text(batch.replace(before,after))
    return checks


def build(work, label, name, flags):
    out = work/label
    lib = out/"lib.a"
    report = json.loads(call(LASER, "build", work/f"{name}.lsrk", "--release",
                             "--symbol-prefix", label+"_", "--emit-abi", out,
                             "--static-lib", lib, "--json", *flags))
    assert report == json.loads((out/"selection.json").read_text())
    modules = report.get("modules", [report])
    selected = [s for m in modules for s in m["assembly"]["selections"]]
    if flags == EXACT or "--asm-only" in flags:
        assert len(selected) == 1
    else:
        assert not selected
    print(label, round(report["elapsed_ms"]), "ms", lib.stat().st_size, "B archive",
          sum(m["checks_emitted"] for m in modules), "ordinary checks", flush=True)
    return lib, selected


def bindings(work, programs):
    # Keep the pre-existing independent oracle and its entire input domain.
    raw = (IBEX/"scan.rs").read_text()
    test = raw[raw.index("fn main() {"):].replace("fn main()", "fn check_scan(scan:Scan)")
    start = test.index("            let mut result = 5;")
    end = test.index("            if valid {", start)
    output = [test[:start] + """            let valid = cut as usize <= n && n % 4 == 0 && cut % 4 == 0;
            let result=scan(&d,&u,&mut live[1..=n],&mut after[1..=n],cut,&mut state[1..5]);
            assert_eq!(result,valid as u64);
""" + test[end:]]
    scans, batches = [], []
    for label, name, _ in programs:
        output.append(f'#[path="{label}/{name}.rs"] mod {label};')
        if name in ["entry", "joined", "whole"]:
            scans.append(f'("{label}", |d,u,l,a,m,s|{label}::split_scan(d,u,l,a,m,s).unwrap())')
        else:
            batches.append(f'("{label}", |k,t,v,r|{label}::batch(k,t,v,r).unwrap())')
    scans += ['("rust",split::<false>)', '("fused",split::<true>)', '("neon",neon)']
    batches += ['("rust",buckets::<false>)', '("rescan",buckets::<true>)', '("narrow",narrow)']
    output += ['const SCANS:&[(&str, Scan)]=&['+",".join(scans)+'];',
               'const BATCHES:&[(&str,Batch)]=&['+",".join(batches)+'];']
    (work/"bindings.rs").write_text("\n".join(output))
    (work/"measure.rs").write_text((HERE/"measure.rs").read_text())


def inspect(exe, checks, words):
    # Use pinned offsets and all one-word record mismatches from the Ibex study.
    checks["SITES"]["graph"] = [("part", 0x88)]
    checks["inspect"](exe, "graph", words)
    text = call("llvm-objdump", "-d", exe)
    section = text.split("<_study_split_scan>:\n")[1].split("\n\n")[0]
    sites = re.findall(r"^([a-f0-9]+):.*\bbl\s.*<_study_part>$", section, re.M)
    assert len(sites) == 2, sites
    print("linked study_part +0x88 and two split_scan calls")


def run(work):
    work.mkdir()
    checks = sources(work)
    demand = EXACT + ["--asm-only", "counts.advance"]
    scan = EXACT + ["--asm-only", "block.step"]
    programs = [
        ("study", "entry", scan), ("single", "whole", scan),
        ("joined", "joined", EXACT), ("portable", "entry", PLAIN),
        ("forced", "entry", FORCED), ("once", "batch", demand),
        ("twice", "repeat", demand), ("plain", "batch", PLAIN),
        ("again", "repeat", PLAIN), ("checked", "batch", FORCED),
        ("folded", "fold", PLAIN), ("byte", "bytekeys", PLAIN),
    ]
    linked = []
    for label, name, flags in programs:
        lib, selection = build(work, label, name, flags)
        if label == "study":
            words = selection[0]["words"]
            assert len(words) == 6
        if label in ["joined", "single"]:
            assert words == selection[0]["words"]
        linked += ["-C", f"link-arg={lib}"]
    bindings(work, programs)
    exe = work/"measure"
    call("rustc", "+1.99.1", "--edition=2024", "-Copt-level=3", "-Ctarget-cpu=native",
         "-Cpanic=abort", "-Clto=fat", *linked, work/"measure.rs", "-o", exe)
    inspect(exe, checks, words)
    print(call(exe), flush=True)
    with (work/"pairs.csv").open("w") as f:
        print("id,workload,n,arm,ns", file=f)
        for i in range(TRIALS):
            f.write(call(exe, str(i)))
    summarize(work/"pairs.csv")


def summarize(file):
    series = {}
    with file.open() as f:
        for r in csv.DictReader(f):
            k = (r["workload"], int(r["n"]))
            series.setdefault(k, {}).setdefault(r["arm"], {})[int(r["id"])] = float(r["ns"])
    rng = random.Random(912)
    for (job, n), times in series.items():
        print(job, n, "median ns", {a:round(median(b.values()), 2) for a,b in times.items()})
        ratios = ([("study", a) for a in ("joined","rust","fused","neon","portable","forced","single")] + [("single","neon"),("single","fused")]
                  if job == "scan" else [("once",a) for a in ("twice","rust","plain","checked")]
                  + [("plain","again"),("plain","rust"),("rust","rescan"),("folded","plain"),("folded","narrow"),("once","narrow"),("byte","folded"),("byte","narrow")])
        for a,b in ratios:
            assert times[a].keys() == times[b].keys() == set(range(TRIALS))
            pairs = [times[a][i]/times[b][i] for i in times[a]]
            samples = sorted(median(rng.choices(pairs, k=TRIALS)) for _ in range(10000))
            print(f"  {a}/{b} {median(pairs):.3f} [{samples[249]:.3f}, {samples[9749]:.3f}]")


if __name__ == "__main__":
    target = Path(sys.argv[1]).resolve()
    if target.is_file():
        summarize(target)
    else:
        run(target)
