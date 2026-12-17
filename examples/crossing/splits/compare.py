"""Run from examples/crossing with python3 -B splits/compare.py."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import random
from statistics import median
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from replay import LASER, build_controls, log, run, solve_input, timings

RUST = ["rustc", "+1.99.1", "--edition=2024", "-O"]
CLANG = ["clang", "-O3", "-std=c11", "-Wall", "-Wextra", "-Werror", "-Ipair"]
DIGEST = "03543da1e13f5af7163af2cc8c27986254c1d92e3cd3ef2be3551c6610ebc626"


def machine(work):
    run(*RUST, HERE/"oracle.rs", "-o", work/"oracle")
    data = run(work/"oracle")
    if hashlib.sha256(data.encode()).hexdigest() != DIGEST:
        raise ValueError("Rust fixture changed")
    cases = work/"pair.cases"
    cases.write_text(data)
    for stem, caller, size, bl in [("pair","paired",25,10), ("clipped","clipped",22,8)]:
        body = (HERE/(stem+".lsrm")).read_text()
        listing = work/(stem+".lsrm")
        for a,b in [(9,9), (9,12), (12,9)]:
            listing.write_text(body.replace("a = x9",f"a = x{a}").replace("b = x12",f"b = x{b}"))
            args = work/"pair.lsrk",listing
            q = json.loads(run(LASER,"query","region",*args,"--json",reject=a==b))
            if a==b:
                if "cannot mix" not in q["error"]:
                    raise ValueError(q)
                continue
            # Independently check the physical operands in the suggested call image.
            # test-region compares the final direct site against that image.
            image = q["proposed_call_image"]
            op = [0xca050000 | a<<5 | a, 0x8b060000 | b<<5 | b,
                  0x8b000000 | a<<16 | b<<5 | b, 0xd65f03c0]
            if (image[-4:] != op or image[bl] != (0x94000000 | (size-4-bl))
                    or image[bl+2:bl+4] != [0xf8008400 | b, 0xf8008420 | a]):
                raise ValueError(image)
            r = json.loads(run(LASER,"test-region",*args,"--replay",cases,
                               "--caller",caller,"--exact-body","--json"))
            if not (r["passed"] and r["test_only"] and not r["proved"] and not r["selectable"]
                    and r["cases"] == 9100 and r["region_calls"] == 8580
                    and r["direct_site_checked"] and r["direct_linked_words"] == size
                    and r["private_calls"] == [{"bl_word":bl,"pilot_visits":65040}]):
                raise ValueError(r)
            log(caller, a, b, size, r["steps"], r["direct_leaf_blake3"])


def isolated(work, prefix):
    source = (HERE.parent/"paired.lsrk").read_text()
    extras = ["indexed","clipped"]
    checks = ["manual","siblings","trimmed","rust_pair","called_pair"]
    flags = []
    if prefix:
        extras.append("prefix")
        checks.append("one_clip")
        flags.append("-DWITH_PREFIX")
    for extra in extras:
        source += "\n"+(HERE/(extra+".lsrk")).read_text()
    (work/"pair.lsrk").write_text(source)
    machine(work)
    report = json.loads(run(LASER, "build", "pair.lsrk", "--release", "--lean",
        "--emit-abi","pair","--static-lib","pair/pair.a","--symbol-prefix","laser_","--json",cwd=work))
    log("ordinary K", report["lean_approved"], "/", report["lean_total"], report["checks_emitted"], "emitted")
    run(*RUST,"--cfg","bench","-C","panic=abort","--crate-type","lib","--emit=obj",
        HERE/"oracle.rs","-o",work/"oracle.o")
    for name in checks:
        run(*CLANG, *flags, "-Dpaired="+name, HERE.parent/"paired.c", HERE/"run.c",
            "pair/pair.a","oracle.o","-o","check",cwd=work)
        log(name,run(work/"check").strip())
    run(*CLANG, *flags, "-DTIME_PAIRS", "-c", HERE/"run.c", "-o","driver.o",cwd=work)
    return [work/"pair/pair.a", work/"oracle.o"]


def linked(work, objects):
    for order in ["forward","reverse"]:
        exe = work/order
        run("clang",work/"driver.o",*objects,"-o",exe)
        names = ("_laser_solve","_rust_solve","_laser_joined","_expert_solve",
                 "_laser_paired","_laser_prefix","_laser_clipped","_laser_indexed","_rust_pair","_called_pair")
        log(order,*(s for s in run("llvm-nm","-n",exe).splitlines() if s.endswith(names)))
        yield order,exe
        objects.reverse()


def measure(entries, count, prefix):
    rng = random.Random(491)
    out = csv.writer(sys.stdout,lineterminator="\n")
    header = ["order","process","mode","K","rust","called","repeat","indexed","clipped"]
    out.writerow(header + (["prefix"] if prefix else []))
    for i in range(count):
        rng.shuffle(entries)
        for order, exe in entries:
            for row in csv.reader(run(exe,str(i)).splitlines()):
                out.writerow([order,i,*row])


def summary(path):
    rng = random.Random(492)
    groups = {}
    for r in csv.DictReader(path.open()):
        groups.setdefault((r["order"],r["mode"]),[]).append(r)
    for cell,rows in sorted(groups.items()):
        result = []
        ratios = [("K","indexed"),("K","rust"),("K","called"),("repeat","K"),
                  ("clipped","K"),("clipped","rust")]
        if "prefix" in rows[0]:
            ratios.extend([("prefix","clipped"),("prefix","rust")])
        for a,b in ratios:
            values = [int(r[a])/int(r[b]) for r in rows]
            boot = sorted(median(rng.choices(values,k=len(rows))) for _ in range(4000))
            result.append(f"{median(values):.3f} [{boot[99]:.3f}, {boot[3899]:.3f}]")
        print("|"," | ".join([*cell,*result]),"|")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--cases",type=Path,help="Run the packed Ibex3 comparison instead")
    p.add_argument("--pairs",type=int,default=0)
    p.add_argument("--summary",type=Path)
    p.add_argument("--with-prefix",action="store_true",help="Include the single-clip K caller")
    a = p.parse_args()
    if a.summary:
        return summary(a.summary)
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        if not a.cases:
            return measure(list(linked(work,isolated(work,a.with_prefix))),a.pairs,a.with_prefix)
        if a.with_prefix:
            p.error("the single-clip caller is a separate experiment")
        inputs = solve_input(a.cases)
        entrants = []
        for matched in [False,True]:
            tag = "matched" if matched else "original"
            folder = work/tag
            folder.mkdir()
            controls = build_controls(folder, matched, joined=True)
            for order,exe in linked(folder,controls):
                run(exe,data=inputs)
                log(tag,order,"765 ok")
                entrants.append((tag,order,exe))
        if a.pairs:
            timings(entrants,inputs,a.pairs)


if __name__=="__main__":
    main()
