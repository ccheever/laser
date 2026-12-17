"""Darwin Arm64 experiment. Run ignored compact tests before timing."""
import csv
import hashlib
import json
from pathlib import Path
import random
import re
from statistics import median
import struct
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from replay import LASER, log, run

RUST = ["rustc", "+1.99.1", "--edition=2024", "-O", HERE/"oracle.rs"]
ARMS = ["direct", "helper", "shared", "rust_compact", "narrow", "tuned", "expert", "repeat"]
ENTRY = [0xaa0003e2, 0xaa0003e3]  # mov x2,x0 / mov x3,x0


def examples(work):
    run(*RUST, "-o", work/"oracle")
    text = run(work/"oracle")
    if hashlib.sha256(text.encode()).hexdigest() != "3cd866d06f2c54aba433a31396c2733bf46b4b10bf8537e9e9f1d36bd7aa0939":
        raise ValueError("unexpected reference data")
    rows = bytearray()
    for line in text.splitlines():
        before, _, count, after = line.split()
        x, y = json.loads(before), json.loads(after)
        rows.extend(struct.pack(f"<{2+len(x)+len(y)}Q", len(x), int(count), *x, *y))
    return rows


def build(work):
    if run("sysctl", "-n", "hw.optional.arm.FEAT_CSSC").strip() != "1":
        raise ValueError("the independent assembly requires CSSC")
    if hashlib.sha256((HERE/"expert.S").read_bytes()).hexdigest() != "ca524bd1c51cfb3150811abb40266ec5742868ec0926eec7d683bc15c4ed8e71":
        raise ValueError("unfrozen assembly")
    run(*RUST, "--cfg", "bench", "-C", "target-cpu=native", "-Cllvm-args=-align-all-functions=6",
        "-C", "panic=abort", "--crate-type", "staticlib", "-o", work/"librs.a")
    run("clang", "-O3", "-Wall", "-Wextra", "-Werror", "-std=c11", "-c",
        HERE/"run.c", "-o", work/"driver.o")
    run("clang", "-c", "-march=armv8.5-a+cssc", HERE/"expert.S", "-o", work/"expert.o")
    for name, listing, n in [("direct", "compact", 10), ("helper", "helper", 14), ("shared", "shared", 22)]:
        args = [LASER, "query", "region", HERE/"compact.lsrk", HERE/(listing+".lsrm")]
        q = json.loads(run(*args, "--json"))
        expected = ["place count = x0", "place left = x1", "place src = x2", "place dst = x3",
                    "place word = x4", "bind x.src = base(data)", "bind x.dst = base(data)",
                    "bind w.left = len(data)", "returns x.count"]
        if q["diagnostics"] or q["entry"] != expected:
            raise ValueError(q["entry"])
        words = q.get("proposed_call_image") or [int(op["word"], 16) for op in q["code"]]
        unit = run(*args, "--value-input", "--caller", "run_compact")
        if len(words) != n or f"words := {words}\n" not in unit:
            raise ValueError("image differs from the proof question")
        # Preserve the entire compiler image including the private call targets.
        asm = f".text\n.p2align 6\n.globl _{name}\n_{name}:\n mov x2,x0\n mov x3,x0\n"
        asm += "".join(f" .long {w}\n" for w in words)
        asm += f".globl _{name}_end\n_{name}_end:\n"
        src = work/(name+".S")
        src.write_text(asm)
        run("clang", "-c", src, "-o", work/(name+".o"))
        yield name, ENTRY + words


def matches(actual, wanted):
    return len(actual) == len(wanted) and all(x == y for x, y in zip(actual, wanted))


def inspect(exe, expected):
    symbols = {r[2]:int(r[0],16) for line in run("llvm-nm","-n",exe).splitlines()
               if len(r:=line.split()) == 3 and r[1] in ("T","t")}
    asm = run("llvm-objdump", "-d", exe)
    words = {int(pc,16):int(word,16) for pc,word in
             re.findall(r"(?m)^\s*([\da-f]+):\s+([\da-f]{8})\s", asm)}
    rejected = 0
    for name, body in expected.items():
        first, end = symbols["_"+name], symbols["_"+name+"_end"]
        actual = [words[i] for i in range(first, end, 4)]
        if first % 64 or not matches(actual, body):
            raise ValueError((name, actual, body))
        # Refusal controls only in the extracted data. No altered code runs.
        for i in range(len(actual)):
            if matches(actual[:i]+[actual[i] ^ 1]+actual[i+1:], body):
                raise ValueError((name, i))
            rejected += 1
        if matches(actual[1:], body) or matches(actual+[0], body):
            raise ValueError(name)
        rejected += 2
    log(exe.name, rejected, "refusals", "entry residues",
        [symbols["_"+name] % 64 for name in ARMS[:-1]])
    if any(symbols["_"+name] % 64 for name in ARMS[3:6]):
        raise ValueError("Rust alignment")
    if "--inspect" in sys.argv:
        print(asm, file=sys.stderr)


def collect(work, trials):
    cases = examples(work)
    expected = dict(build(work))
    objs = ["direct.o","helper.o","shared.o","expert.o","librs.a"]
    exes = []
    for order in range(2):
        exe = work/f"order{order}"
        run("clang", "-Wl,-dead_strip", work/"driver.o", *(work/o for o in objs), "-o", exe)
        inspect(exe, expected)
        run(exe, data=cases)
        exes.append(exe)
        objs.reverse()
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["order","trial","n","eighths","calls",*ARMS])
    for trial in range(trials):
        for order in [trial % 2, 1 - trial % 2]:
            lines = run(exes[order], str(trial)).splitlines()
            if len(lines) != 9:
                raise ValueError("incomplete result")
            for line in lines:
                out.writerow([order,trial,*line.split(",")])
        sys.stdout.flush()


def report(path):
    groups = {}
    with open(path) as f:
        for row in csv.DictReader(f):
            key = tuple(int(row[k]) for k in ["order","n","eighths"])
            groups.setdefault(key, []).append(row)
    rng = random.Random(115)
    for key, rows in sorted(groups.items()):
        indices = [rng.choices(range(len(rows)), k=len(rows)) for _ in range(4000)]
        for arm in ARMS:
            ratios = [int(r["direct"])/int(r[arm]) for r in rows]
            resampled = sorted(median(ratios[i] for i in sample) for sample in indices)
            ns = median(int(r[arm])/int(r["calls"]) for r in rows)
            print(*key, arm, f"{ns:.2f}", *(f"{v:.3f}" for v in
                  (median(ratios),resampled[99],resampled[3899])))


if __name__ == "__main__":
    if sys.argv[1:2] == ["--report"]:
        report(sys.argv[2])
    else:
        with tempfile.TemporaryDirectory() as tmp:
            collect(Path(tmp), int(sys.argv[1]) if len(sys.argv)>1 else 30)
