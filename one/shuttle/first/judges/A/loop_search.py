"""python3 loop_search.py HAND-IN WORKERS

Every `for` in the functions of shuttle.lsr as a `while` with a counter of its own: 8, 16 or 32 bits, `<` or `!=`, and six ways to step, some of which never
get there. Each is asked about with `stops`, built with the hand-in's build.sh, and run by turns.c. In hand-in 3 the two `while` loops get other steps too.
What counts is a yes for one that breaks in a run. One line of JSON for each goes to loops-HAND-IN.jsonl."""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
which, workers = sys.argv[1], int(sys.argv[2])
SOURCE = (HERE.parent / which / "shuttle.lsr").read_text()
END = next((m.start() for m in re.finditer(r"^(//[^\n]*\n)*law ", SOURCE, re.M)), len(SOURCE))
STEPS = ["{i} += 1", "{i} +%= 1", "{i} +%= 2", "{i} +%= 0", "{i} -%= 1", "if {i} % 2 == 0: {i} +%= 1"]
ENV = {k: v for k, v in os.environ.items() if not k.startswith("LASER")}
CACHE = HERE / "search-cache" / which
ENV.update(LASER_CACHE=str(CACHE), LASER_CACHE_MB="2000")


def all_changes():
    lines, out, fn = SOURCE[:END].split("\n"), [], ""
    for at, line in enumerate(lines):
        if m := re.match(r"(?:pub )?fn (\w+)", line): fn = m[1]
        code = line.split("//")[0].rstrip()
        if m := re.match(r"(\t+)for (edit )?(\w+)(?:, (\w+))? in (.+?):\s*(.*)$", code):
            tab, edit, x, n, xs, rest = m.groups()
            depth, end = len(tab), at + 1
            while end < len(lines) and (not lines[end].strip() or len(lines[end]) - len(lines[end].lstrip("\t")) > depth): end += 1
            body = [tab + "\t" + rest] if rest else lines[at + 1:end]
            facts = [b for b in body if b.strip().startswith("keep ")]
            body = [b for b in body if b not in facts]
            span = re.match(r"(.+?)\.\.<(.+)$", xs)
            i = (x if x != "_" else "turn") if span else n or "turn"
            top, first = (span[2], []) if span else (f"{xs}.len", [f"{tab}\t{'edit' if edit else 'let' if fn in ('print', 'strip') else 'read'} {x} = {xs}[{i}]"])
            for t in ("u8", "u16", "u32"):
                for test in ("<", "!="):
                    for step in STEPS:
                        new = [f"{tab}var {i}: {t} = 0", f"{tab}while {i} {test} {top}:", *facts, *first, *body, f"{tab}\t{step.format(i=i)}"]
                        out.append((fn, f"{fn}: {t}, {test}, {step.format(i=i)}", "\n".join(lines[:at] + new + lines[end:]) + SOURCE[END:]))
        elif re.match(r"\t+left &= left - 1$", code):
            for new in ("left &= left", "left &= left | 1", "left = left >> 1 << 1", "left -%= 0", "left ^= 1", "left ^= u32(1) << i", "left &= left -% 2", "left -= 1", "left = left & left - 1 | 0", "if to[i] < 32: left &= left - 1"):
                out.append((fn, f"{fn}, line {at + 1}: {new}", "\n".join(lines[:at] + [line.replace(code.strip(), new)] + lines[at + 1:]) + SOURCE[END:]))
    return out


def run(cmd, cwd, limit):
    try:
        r = subprocess.run(cmd, cwd=cwd, env=ENV, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=limit, text=True, errors="replace")
        return r.returncode, r.stdout
    except subprocess.TimeoutExpired:
        return "no end", ""


def one(job):
    fn, what, text = job
    with tempfile.TemporaryDirectory(dir=HERE / "search-tmp") as folder:
        f = pathlib.Path(folder)
        for x in ("door.c", "boundary.c", "build.sh"):
            if (HERE.parent / which / x).exists(): shutil.copy(HERE.parent / which / x, f / x)
        (f / "r").symlink_to(HERE.parent / which / "r")
        (f / "shuttle.lsr").write_text(text)
        code, said = run(["python3", "-B", "r/laser.py", "stops", "shuttle.lsr", "--seconds", "20"], f, 600)
        out = {"fn": fn, "what": what, "stops": code, "said": "" if code == 0 else said[-400:]}
        if code != 2:
            b, more = run(["sh", "build.sh", str(f / "out")], f, 300)
            lib = f / "out" / "shuttle.dylib" if which == "2" else f / "out"
            if b == 0 and lib.exists(): out["ran"], out["found"] = run([str(HERE / "turns"), str(lib)], f, 120)
            else: out["ran"], out["found"] = "not built", more[-300:]
        return out


if __name__ == "__main__":
    CACHE.mkdir(parents=True, exist_ok=True)
    (HERE / "search-tmp").mkdir(exist_ok=True)
    jobs, count = all_changes(), {}
    with ThreadPoolExecutor(workers) as pool, open(HERE / f"loops-{which}.jsonl", "w") as log:
        for x in pool.map(one, jobs):
            log.write(json.dumps(x) + "\n"); log.flush()
            key = ({0: "yes", 1: "no", 2: "refused by the compiler"}.get(x["stops"], str(x["stops"])), {0: "fine", 1: "BROKEN"}.get(x.get("ran"), str(x.get("ran"))))
            count[key] = count.get(key, 0) + 1
            if x["stops"] == 0 and x.get("ran") != 0: print("!!", x["what"], "|", x["found"].strip(), flush=True)
    for k, v in sorted(count.items()): print(which, *k, v, sep=" | ")
