"""python3 search.py HAND-IN HOW-MANY SEED [WORKERS]

Many random small changes to shuttle.lsr, one at a time. Each is asked about with `stops` as in verify.sh, built with the hand-in's own build.sh, and
run by stress.c for some seconds. What counts is a change that `stops` accepts and that breaks (a), (b) or (c) in a run. Answers of the prover are kept
between these (not in the 13 official runs), because most functions stay as they are. One line of JSON for each change goes to search-HAND-IN.jsonl."""
import json
import os
import pathlib
import random
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
which, many, seed = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
workers = int(sys.argv[4]) if len(sys.argv) > 4 else 6
SOURCE = (HERE.parent / which / "shuttle.lsr").read_text()
END = next((m.start() for m in re.finditer(r"^(//[^\n]*\n)*law ", SOURCE, re.M)), len(SOURCE))
SWAPS = {"<=": ["<"], ">=": [">"], "<": ["<=", ">"], ">": [">=", "<"], "==": ["!="], "!=": ["=="], "+%=": ["+=", "-%="], "+=": ["+%=", "-="], "+%": ["+", "-%"], "+": ["+%", "-", "*"], "-": ["+", "-%"],
         "*": ["+", "*%"], "&": ["|", "^"], "|": ["&", "^"], "^": ["&", "|"], "<<": [">>", "<<%"], ">>": ["<<%"], "..+": ["..<"], "..<": ["..+"], "~": [""], "and": ["or"], "or": ["and"]}
TOKEN = re.compile(r"\+%=|-%=|<<%|\.\.\+|\.\.<|<=|>=|==|!=|\+=|-=|\+%|-%|\*%|<<|>>|->|[A-Za-z_]\w*|0x[0-9a-fA-F]+|\d+|[^\s\w]")
TYPES = ["u8", "u16", "u32", "u64"]
WORDS = {"fn", "pub", "if", "for", "in", "return", "keep", "gives", "needs", "each", "let", "var", "read", "edit", "else", "as", "while", "ships", "no", "memory", "extern", "record", "const", "result", "not", "and", "or",
         "continue", "match", "sum", "len", "law", "assert"}


def tokens(line):
    code = line.split("//")[0]
    return [(m.start(), m.end(), m[0]) for m in TOKEN.finditer(code)]


def change(r):
    """One small change, and what it is."""
    lines = SOURCE[:END].split("\n")
    first = next(i for i, x in enumerate(lines) if re.match(r"(pub )?fn ", x))
    where = [i for i, x in enumerate(lines) if i >= first and x.split("//")[0].strip()]
    kind = r.choice(["token"] * 8 + ["name"] * 3 + ["type"] * 2 + ["drop"] * 2 + ["mask"] * 2 + ["else", "double", "exchange", "not", "loop"])
    i = r.choice(where)
    line = lines[i]
    if kind == "token":
        found = [(a, b, t) for a, b, t in tokens(line) if t in SWAPS or re.fullmatch(r"\d+|0x[0-9a-f]+", t)]
        if not found: return None
        a, b, t = r.choice(found)
        if t in SWAPS: new = r.choice(SWAPS[t])
        else:
            n = int(t, 0)
            new = str(r.choice([n + 1, max(0, n - 1), 2 * n, 0, n + 2]))
        lines[i] = line[:a] + new + line[b:]
    elif kind == "name":
        top = max(j for j in range(i + 1) if re.match(r"(pub )?fn ", lines[j]))
        end = next((j for j in range(i + 1, len(lines)) if re.match(r"\S", lines[j]) and not lines[j].startswith("//")), len(lines))
        names = sorted({t for x in lines[top:end] for _, _, t in tokens(x) if re.match(r"[a-z_]\w*$", t) and t not in WORDS and t not in TYPES + ["i32"]})
        found = [(a, b, t) for a, b, t in tokens(line) if t in names]
        if not found or len(names) < 2: return None
        a, b, t = r.choice(found)
        lines[i] = line[:a] + r.choice([n for n in names if n != t]) + line[b:]
    elif kind == "type":
        found = [(a, b, t) for a, b, t in tokens(line) if t in TYPES]
        if not found: return None
        a, b, t = r.choice(found)
        lines[i] = line[:a] + r.choice([n for n in TYPES if n != t]) + line[b:]
    elif kind == "drop":
        if re.match(r"(pub )?fn ", line) or line.split("//")[0].rstrip().endswith(":"): return None
        lines[i] = None
    elif kind == "mask":
        found = list(re.finditer(r" & (31|15|7)\b| \| 0", line.split("//")[0]))
        if not found: return None
        m = r.choice(found)
        lines[i] = line[:m.start()] + r.choice(["", " & 63", " & 32", " & 255", " % 33"]) + line[m.end():]
    elif kind == "else":
        m = re.search(r" else: return [\w-]+", line)
        if not m: return None
        lines[i] = line[:m.start()] + line[m.end():]
    elif kind == "double":
        if re.match(r"(pub )?fn ", line) or line.split("//")[0].rstrip().endswith(":") or re.match(r"\s*(let|var|read|edit|return)\b", line): return None
        lines[i] = line + "\n" + line
    elif kind == "exchange":
        if i + 1 >= len(lines) or not lines[i + 1].strip(): return None
        depth = lambda x: len(x) - len(x.lstrip("\t"))
        if depth(line) != depth(lines[i + 1]) or depth(line) == 0 or line.split("//")[0].rstrip().endswith(":"): return None
        lines[i], lines[i + 1] = lines[i + 1], line
    elif kind == "not":
        m = re.match(r"(\s*if )(.*?)(: .*|:)$", line.split("//")[0].rstrip())
        if not m: return None
        lines[i] = f"{m[1]}not ({m[2]}){m[3]}"
    elif kind == "loop":                                    # a `for` over numbers or a list becomes a `while` with a number that may stand still, wrap or be too small
        m = re.match(r"(\s*)for (?:edit )?(\w+)(?:, (\w+))? in (.+?):(.*)$", line.split("//")[0].rstrip())
        if not m: return None
        tab, x, n, xs, rest = m[1], m[2], m[3] or "turn_", m[4], m[5]
        t, step = r.choice(["u8", "u16", "u32"]), r.choice([" += 1", " +%= 1", " +%= 2", " +%= 0"])
        span = re.match(r"(.+?)\.\.<(.+)$", xs)
        if span and "[" not in xs:
            new = [f"{tab}var {x}: {t} = {span[1]}", f"{tab}while {x} < {span[2]}:"] + ([f"{tab}\t{x}{step}", f"{tab}\t{rest.strip()}"] if rest.strip() else [f"{tab}\t{x}{step}"])
        elif re.fullmatch(r"\w+", xs):
            new = [f"{tab}var {n}: {t} = 0", f"{tab}while {n} < {xs}.len:", f"{tab}\tread {x} = {xs}[{n}]"] + ([f"{tab}\t{rest.strip()}"] if rest.strip() else []) + [f"{tab}\t{n}{step}"]
        else: return None
        j = i + 1
        if not rest.strip():                                # the facts of the loop have to come first
            facts = []
            while re.match(r"\s*keep ", lines[j] or ""):
                facts.append(lines[j]); j += 1
            at = 2
            new = new[:at] + facts + new[at:]
        lines[i:j] = new
    text = "\n".join(x for x in lines if x is not None) + SOURCE[END:]
    if text == SOURCE: return None
    was, now = SOURCE.split("\n"), text.split("\n")
    import difflib
    diff = [x for x in difflib.unified_diff(was, now, n=0, lineterm="") if x[:1] in "+-" and x[:3] not in ("+++", "---")]
    return kind, text, " / ".join(re.sub(r"\s+", " ", x) for x in diff)


ENV = {k: v for k, v in os.environ.items() if not k.startswith("LASER")}
CACHE = HERE / "search-cache" / which
ENV.update(LASER_CACHE=str(CACHE), LASER_CACHE_MB="2000")


def run(cmd, cwd, limit):
    try:
        r = subprocess.run(cmd, cwd=cwd, env=ENV, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=limit, text=True, errors="replace")
        return r.returncode, r.stdout
    except subprocess.TimeoutExpired:
        return "no end", ""


def one(job):
    n, (kind, text, what) = job
    with tempfile.TemporaryDirectory(dir=HERE / "search-tmp") as folder:
        f = pathlib.Path(folder)
        for x in ("door.c", "boundary.c", "build.sh"):
            if (HERE.parent / which / x).exists(): shutil.copy(HERE.parent / which / x, f / x)
        (f / "r").symlink_to(HERE.parent / which / "r")
        (f / "shuttle.lsr").write_text(text)
        code, said = run(["python3", "-B", "r/laser.py", "stops", "shuttle.lsr", "--seconds", "20"], f, 400)
        out = {"n": n, "kind": kind, "what": what, "stops": code, "said": "" if code == 0 else said[-300:]}
        if code != 2:                                       # 2: refused, and then there is no library either
            b, more = run(["sh", "build.sh", str(f / "out")], f, 300)
            lib = f / "out" / "shuttle.dylib" if which == "2" else f / "out"
            if b == 0 and lib.exists():
                out["ran"], out["found"] = run([str(HERE / "stress"), str(lib), "6" if code == 0 else "1.5", str(n + 1), "any"], f, 60)
            else: out["ran"], out["found"] = "not built", more[-300:]
        return out


def main():
    (HERE / "search-tmp").mkdir(exist_ok=True)
    CACHE.mkdir(parents=True, exist_ok=True)
    r, jobs, seen = random.Random(seed), [], set()
    while len(jobs) < many:
        c = change(r)
        if c and c[1] not in seen:
            seen.add(c[1]); jobs.append((seed * 100000 + len(jobs), c))
    count = {}
    with ThreadPoolExecutor(workers) as pool, open(HERE / f"search-{which}.jsonl", "a") as log:
        for x in pool.map(one, jobs):
            log.write(json.dumps(x) + "\n"); log.flush()
            key = ("yes" if x["stops"] == 0 else "refused by the compiler" if x["stops"] == 2 else "no", {0: "fine", 1: "BROKEN", 2: "fine, but wrong answers"}.get(x.get("ran"), str(x.get("ran"))))
            count[key] = count.get(key, 0) + 1
            if x["stops"] == 0 and x.get("ran") == 1:
                print("!!", x["what"], "|", x["found"].strip(), flush=True)
    for k, v in sorted(count.items()): print(which, *k, v, sep=" | ")


main()
