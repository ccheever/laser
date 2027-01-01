"""Where the time goes. A program as it ships is stopped some thousand times a second, and each time it tells at which line of R it is and through which calls it got
there. A second run counts exactly how many bytes each line copies and asks memory for, because the time of a copy is spent where nobody wrote anything (LLP 0068.019).
Which line an instruction is for is read from the text that Clang writes, as in show.py: so no other tool is needed, and nothing about the code changes."""
import os
import re
import struct
import subprocess as sp
import sys
import tempfile
from collections import Counter
from pathlib import Path

from disk import outside

HERE = Path(__file__).parent
MOST = 40                                                   # lines that are told


def table(text, files):
    """The assembly text with a table of its parts behind it, and for each part the lines that it is for: the innermost first, then those that it was taken into."""
    ours = {Path(f).name: f for f in files}
    chains, of, out, parts, where, inside, code = [], {}, [], [], (), 0, False
    for line in text.splitlines():
        if line.startswith("\t.subsections_via_symbols"):   # the parts are counted from the first one, over all functions
            continue
        now = where
        if m := re.match(r'_[\w.$]+:|"[^"]+":', line):
            inside, now, code = inside + 1, (), code or "@" in line
        elif line.startswith("\t.loc"):
            now = tuple(f"{ours[f]}:{n}" for f, n in re.findall(r"([\w.]+):(\d+):\d+", line.partition(";")[2]) if f in ours and n != "0") or where
        out.append(line)
        if re.match(r"\s*\.section|\s*\.\w*data|\s*\.const|\s*\.zerofill|\s*\.text", line):
            code = "__text" in line or ".text" in line
        elif code and (now != where or line.startswith("_")):
            if now not in of:
                of[now] = len(chains)
                chains.append(now)
            out.append(f"Lwhere{len(parts)}:")
            parts.append((of[now], inside))
        where = now
    names = "".join(f"\t.globl _{n}\n\t.private_extern _{n}\n" for n in ("where_at", "where_in", "where_many", "where_from"))
    longs = lambda xs: "".join(f"\t.long {x}\n" for x in xs)
    out.append("\t.section __TEXT,__text,regular,pure_instructions\nLwhere_end:\n" + names + "\t.section __TEXT,__const\n\t.p2align 2\n_where_at:\n" +
               longs([*(f"Lwhere{i}-Lwhere0" for i in range(len(parts))), "Lwhere_end-Lwhere0"]) + f"_where_in:\n{longs(x for _, x in parts)}_where_many:\n\t.long {len(parts)}\n"
               "\t.section __DATA,__const\n\t.p2align 3\n_where_from:\n\t.quad Lwhere0\n")
    return "\n".join(out) + "\n", [chains[c] for c, _ in parts]


def told(path, chains):
    """What a run wrote down: for each kind how much each line had by itself, and with all that it called."""
    raw, at, mine, all_, whole, lost = path.read_bytes(), 0, [Counter() for _ in range(3)], [Counter() for _ in range(3)], [0] * 3, 0
    while at < len(raw):
        kind, much, _, n = struct.unpack_from("4Q", raw, at)
        ids = struct.unpack_from(f"{n}I", raw, at + 32)
        at += 32 + 4 * n
        if kind == 3:
            lost += much
            continue
        lines = [x for i in ids for x in chains[i - 1]]
        whole[kind] += much
        mine[kind][lines[0] if lines else None] += much
        for x in set(lines):
            all_[kind][x] += much
    return mine, all_, whole, lost


def much(n):
    for unit in ("B", "KB", "MB", "GB"):
        if n < 1000:
            return f"{n:.0f} {unit}" if n >= 10 or unit == "B" else f"{n:.1f} {unit}"
        n /= 1000
    return f"{n:,.1f} TB"


def report(time, bytes_, texts):
    """The lines that matter for one of the four numbers."""
    (mine, _, _), (all_, _, _), (whole, _, _), _ = time
    (_, copied, asked), _, (_, copies, asks), lost = bytes_
    share = lambda c, n, k: c[k] / n if n else 0
    heavy = lambda n: 0.05 if n > 10e6 else 2               # a few copies are nothing to tell
    keys = {k for c, n, least in ((mine, whole, 0.01), (all_, whole, 0.1), (copied, copies, heavy(copies)), (asked, asks, heavy(asks))) for k in c if k and share(c, n, k) >= least}
    rank = lambda k: (-mine[k], -all_[k], -copied[k] - asked[k], k)
    first = sorted(keys, key=lambda k: -max(share(mine, whole, k), share(all_, whole, k) / 5, share(copied, copies, k) / 3, share(asked, asks, k) / 3))[:MOST]
    print(f"{whole:,} looks. Copied: {much(copies)}. Asked for: {much(asks)}. {100 * share(mine, whole, None):.0f} % of the time is in no line of this program")
    print("    here  with calls    copied  asked for")
    for k in sorted(first, key=rank):
        f, n = k.rsplit(":", 1)
        text = texts.get(f, [])
        print(f"{100 * share(mine, whole, k):6.1f} % {100 * share(all_, whole, k):8.1f} % {much(copied[k]) if copied[k] else '–':>10} {much(asked[k]) if asked[k] else '–':>10}  {k}  {text[int(n) - 1].strip()[:110] if int(n) <= len(text) else ''}".rstrip())
    if lost or time[3]:
        print("Some of it is missing here: there were too many ways to get to these lines")


def where(tool, path, flags, ran):
    if sys.platform != "darwin" or os.uname().machine != "arm64":
        raise tool.Mistakes("this looks at a program from outside, and so far only on a Mac with Arm64. Elsewhere `perf record` does, on what `build` makes")
    g = tool.ready(path)
    if ran:
        text = tool.library(g, marks=True)
    else:
        text = tool.with_main(g, True)
    tool.check(g)
    texts = {f: t.split("\n") for f, t in zip(g.files, g.texts)}
    with tempfile.TemporaryDirectory() as d:
        c, s = Path(d, "where.c"), Path(d, "where.s")
        c.write_text(text)
        tool.compile_([*(flags or tool.SHIPPED), *tool.apart(text), "-fPIC", *tool.LINES, "-S", "-o", s, c])
        more, chains = table(s.read_text(errors="surrogateescape"), g.files)
        s.write_text(more, errors="surrogateescape")
        got = []
        for how in ([], ["-DCOUNT", "-fno-builtin"]):
            out, to = Path(d, f"told{len(got)}"), Path(d, path.stem + (".dylib" if ran else ""))
            tool.compile_([*(["-shared", "-fPIC", "-Wl,-undefined,dynamic_lookup"] if ran else []), "-O2", *how, "-o", to, s, HERE / "where.c", *tool.objects(path)])
            done = sp.run(ran.replace("{}", str(to)) if ran else [str(to)], shell=bool(ran), stdout=sys.stderr, env=outside(WHERE_TO=str(out)))
            if not out.exists():
                raise tool.Mistakes(f"the program ended with {done.returncode} before it could tell anything" if done.returncode else "the command did not use the library {}")
            got.append(told(out, chains))
        report(*got, texts)
    return 0
