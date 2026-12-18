"""Replay the audio policy comparison on Darwin Arm64. See README.md."""
import csv
import json
import os
from pathlib import Path
import random
import re
from statistics import median
import sys

HERE = Path(__file__).resolve().parent
AUDIO = HERE.parent
sys.path.insert(0, str(AUDIO))
import build
import linked
from measure import run, digest
import measure as m
import results as r

K = ("forward", "willow", "plain")
ARMS = ("forward", "natural", "tuned", "willow", "local", "stores", "tiles", "plain", "repeat")
OPS = ("clear", "push", "peek")
r.KINDS = ("full", "clear")
r.TRIALS = range(32)


def sources(w):
    willow = (AUDIO / "willow/history.lsrk").read_text()
    clear, suffix = willow.split("fn clip(", 1)
    for name in K:
        d = w / name
        d.mkdir()
        (d / "history.lsrk").write_text('''from "store.lsrk" import reset

@export_abi
pub fn clear(edit history:Slice[u32])->u32:
  facets no_gc, fuel
  certify no_alloc, no_trap
  return reset(edit history:)

fn clip(''' + suffix)
        body = clear.replace("fn clear(", "fn reset(") if name == "willow" else (HERE / "store.lsrk").read_text()
        (d / "store.lsrk").write_text(body)


def compile_k(w, name, exe=None):
    d = w / name
    out = "native" if exe is None else "check-" + exe.name
    flags = ["--codegen-group", "history,store", "--symbol-prefix", name + "_"]
    if name == "forward":
        flags += ["--group-no-builtins"]
    leaves = "history.push,history.peek"
    if name != "plain":
        leaves += ",history.clear"
    if exe is not None:
        flags += ["--require-linked-entries", exe]
        if name == "plain":
            flags += ["--require-linked-call", "history.clear=_bzero"]
    status = json.loads(run(d, os.environ["LASER"], "build", "history.lsrk", "--release",
                            "--portable-blocks", *flags, "--require-object-leaf", leaves,
                            "--emit-abi", out, "--static-lib", out + "/lib.a", "--json"))
    if exe is None:
        return
    assert digest(d / out / "lib.a") == digest(d / "native/lib.a")
    check = status["native"]["linked_entries"]
    assert not status["linked_verified"] and not status["caller_verified"]
    assert check["unchecked_public"] == ["store.reset"]
    calls = {row["function"]: [c["indirect_symbol"] for c in row["calls"]] for row in check["entries"]}
    assert calls == {"history.push": [], "history.peek": [],
                     "history.clear": ["_bzero"] if name == "plain" else []}
    return {"image": exe.name, "arm": name, "id": status["native_blake3"],
            "graph": status["graph_blake3"], "archive": status["archive_blake3"], **check}


def compile_controls(w):
    header = (AUDIO / "api.h").read_text().split("#ifdef ALTERNATE")[0]
    slots = []
    m.NAMES = []
    for a in ARMS:
        names = []
        for op in OPS:
            owner = build.entry(a, op, ARMS)
            name = owner + "_" + op
            names.append(name)
            if owner == a:
                m.NAMES.append("_" + name)
                header += f"extern {op.title()} {name};\n"
        slots.append('    {"' + a + '",' + ",".join(names) + "}")
    header += "static const Arm arms[] = {\n" + ",\n".join(slots) + "\n};\n"
    (w / "api.h").write_text(header + "enum { COUNT=sizeof arms/sizeof *arms };\nvoid check(void);\n")
    for src, obj in (("time", "driver"), ("oracle", "oracle")):
        (w / (src + ".c")).write_bytes((AUDIO / (src + ".c")).read_bytes())
        run(w, "clang", "-O3", "-mcpu=native", "-std=c11", "-Wall", "-Wextra", "-Werror",
            "-Iforward", "-DCROSS", "-DCLEAR_POLICY", "-c", src + ".c", "-o", obj + ".o")
    for src, obj in ((AUDIO / "rust/history.rs", "rust"), (AUDIO / "rust/local.rs", "local"),
                     (HERE / "tiles.rs", "tiles")):
        run(w, "rustc", "--edition=2024", "--crate-type=lib", "--emit=obj", "-Copt-level=3",
            "-Ctarget-cpu=native", "-Cpanic=abort", src, "-o", obj + ".o")
        if obj != "rust":
            assert not run(w, "llvm-nm", "-u", obj + ".o").strip()
    m.LIBS = ["oracle.o", "rust.o", "local.o", "tiles.o", *(a + "/native/lib.a" for a in K)]
    m.link(w)


def inspect_clears(w, exe):
    # Separate observation for the handoff matrix. Use LLVM's branch
    # target, ignoring its nearest-symbol annotation on Darwin.
    table = run(w, "llvm-objdump", "--macho", "--indirect-symbols", exe)
    stubs = table.split("Indirect symbols for (__TEXT,__stubs) ")[1].split("Indirect symbols for")[0]
    [target] = re.findall(r"(?m)^(0x\w+)\s+\d+\s+_bzero$", stubs)
    text = run(w, "llvm-objdump", "-d", exe)
    for arm in ("forward", "plain", "willow", "tiles", "local", "tuned", "natural"):
        body = text.split("<_" + arm + "_clear>:\n")[1].split("\n\n")[0]
        assert not re.search(r"\b(blr|br)\s", body)
        calls = [int(pc, 16) for pc in re.findall(r"\bbl\s+(0x\w+)", body)]
        assert calls == ([int(target, 16)] if arm in ("plain", "tuned", "natural") else [])
    print(exe.name, "plain, tuned, natural call", target, "_bzero")


def prepare(w):
    w.mkdir()
    sources(w)
    for a in K:
        compile_k(w, a)
    compile_controls(w)
    ids = {p: digest(w / p) for p in ["driver.o", *m.LIBS, "positions.csv"]}
    with (w / "positions.csv").open() as f, (w / "linked.csv").open("x") as out, \
            (w / "entries.jsonl").open("x") as reports:
        print("exe,symbol,address,bytes,sha256", file=out)
        for row in csv.DictReader(f):
            exe = w / (row.pop("order") + row.pop("link"))
            positions = {n: int(v, 16) for n, v in row.items()}
            ids[exe.name] = digest(exe)
            build.dispatch(w, exe, positions, ARMS)
            inspect_clears(w, exe)
            linked.inspect(exe, positions, out=out)
            matches = [compile_k(w, a, exe) for a in K]
            for fn in ("history.push", "history.peek"):
                assert len({entry["text_blake3"] for m in matches for entry in m["entries"]
                            if entry["function"] == fn}) == 1
            for match in matches:
                print(json.dumps(match), file=reports)
            assert digest(exe) == ids[exe.name]
            print(exe.name, run(w, exe).strip(), flush=True)
    for p in ("entries.jsonl", "linked.csv"):
        ids[p] = digest(w / p)
    (w / "objects.json").write_text(json.dumps(ids, indent=2) + "\n")


def measure(w):
    rng = random.Random(141)
    ids = json.loads((w / "objects.json").read_text())
    jobs = [(o, i) for o in r.ORDERS for i in r.LINKS]
    for name, expected in ids.items():
        assert digest(w / name) == expected
    with (w / "samples.csv").open("x") as out:
        print("order,link,trial,c,n,kind,start,pass,arm,ns,src,dst,elapsed,reps", file=out)
        for t in rng.sample(list(r.TRIALS), len(r.TRIALS)):
            for o, i in rng.sample(jobs, len(jobs)):
                rows = run(w, w / (o + str(i)), str(t)).splitlines()
                assert len(rows) == len(r.SHAPES) * len(r.KINDS) * 2 * len(ARMS)
                for line in rows:
                    print(o, i, t, line, sep=",", file=out)
    ids["samples.csv"] = digest(w / "samples.csv")
    (w / "objects.json").write_text(json.dumps(ids, indent=2) + "\n")


def report(w):
    ids = json.loads((w / "objects.json").read_text())
    for p in ("entries.jsonl", "linked.csv", "positions.csv", "samples.csv"):
        assert digest(w / p) == ids[p]
    data = r.paired(w / "samples.csv", ARMS, offsets=True)
    for kind in r.KINDS:
        for c, n in r.SHAPES:
            for o in r.ORDERS:
                rows = [[data[o, i, t, c, n, kind] for t in r.TRIALS] for i in r.LINKS]
                print(kind, c, o, "ns", *(a + "=%.3f" % median(x[a] for p in rows for x in p) for a in ARMS))
                for a in ARMS[1:]:
                    ratios = [[x["forward"] / x[a] for x in p] for p in rows]
                    mid, lo, hi = m.interval(ratios)
                    low, high = r.joint(ratios)
                    print(kind, c, o, "forward/" + a,
                          f"{mid:.4f} [{lo:.4f},{hi:.4f}] joint [{low:.4f},{high:.4f}]")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3 or sys.argv[1] not in ("prepare", "measure", "report"):
        raise SystemExit("python3 compare.py prepare|measure|report DIRECTORY (assertions required)")
    {"prepare": prepare, "measure": measure, "report": report}[sys.argv[1]](Path(sys.argv[2]).resolve())
