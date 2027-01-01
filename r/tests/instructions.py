"""Arm64 instructions in the place of a block: LLP 0068.010. python3 -B tests/instructions.py [WORD …], and with words only what has one of them in its name. `arm.py` holds the model of each instruction against this processor."""
import ctypes
import os
import random
import re
import shutil
import subprocess as sp
import sys
import tempfile
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
SPACE = Path(os.environ.get("INSTRUCTIONS") or tempfile.mkdtemp(prefix="instructions-"))        # where nothing is known from before
os.environ.update(INSTRUCTIONS=str(SPACE), LASER_CACHE=str(SPACE / "cache"), LASER_BLOCKS=os.environ.get("LASER_BLOCKS", str(SPACE / "kept")))

import asm  # noqa: E402
import judge  # noqa: E402
import laser  # noqa: E402
from built import Fenced  # noqa: E402
from joins import NO_SLP  # noqa: E402
from program import Program  # noqa: E402

TEXT = (HERE / "instructions.lsr").read_text()
NAMES = ["find", "count", "sum", "blend", "add"]
FAST = r"(?m)^fast {} {}[ :].*\n(?:(?:\t.*)?\n)*"

# Each is a block, what stands in it, and what stands there instead. The first one that is found is changed.
WRONG = [
    ("find 64", "cmhi v4.16b, c.16b, v4.16b", "cmgt v4.16b, c.16b, v4.16b"),                      # signs
    ("find 64", "uabd v2.16b, a2.16b", "uabd v2.16b, a1.16b"),                                    # another register
    ("find 64", "movi d.16b, #29", "movi d.16b, #30"),
    ("find 64", "movi m.16b, #63", "movi m.16b, #62"),
    ("find 64", "add text, text, #64", "add text, text, #63"),                                    # one off
    ("find 64", "add i, i, #64", "add i, i, #63"),
    ("find 64", "ldp a2.q, a3.q, [text, #32]", "ldp a2.q, a3.q, [text, #48]"),                    # past the block
    ("find 64", "umin v5.16b, a2.16b, a3.16b", "umin v5.16b, a2.16b, a2.16b"),
    ("find 64", "orr v6.16b, v6.16b, v7.16b", "orr v6.16b, v6.16b, v6.16b"),
    ("find 64", "addp v0.16b, v0.16b, v1.16b", "addp v0.16b, v1.16b, v0.16b"),                    # the order of the lanes
    ("find 64", "rbit t.x, t.x", "mov t.x, t.x"),
    ("find 64", "fmov t.x, v6.d", "fmov t.x, v6.d\n\tmovi c.16b, #33"),                           # a constant is gone after the first block
    ("find 64", "umaxp v6.16b", "uminp v6.16b"),
    ("find 64", "fmov t.x, v6.d", "fmov t.w, v6.s"),                                              # half of it
    ("find 64", "return t.w", "return i.w"),
    ("find 64", "cbnz t.x, hit", "cbz t.x, hit"),
    ("find 64", "movk t.x, #0x2010", "movk t.x, #0x2011"),
    ("count 64", "sub a.16b, a.16b, v0.16b", "add a.16b, a.16b, v0.16b"),
    ("count 64", "cmeq v0.16b, v0.16b, nl.16b", "cmeq v0.8h, v0.8h, nl.8h"),                      # the width of the lanes
    ("count 64", "64 * 255", "64 * 256"),                                                         # one block too many for a byte
    ("count 64", "uaddlv v0.h, a.16b", "addv v0.b, a.16b"),
    ("count 64", "uaddlv v0.h, a.16b", "saddlv v0.h, a.16b"),
    ("count 64", "add text, text, #64", "add text, text, #32"),
    ("count 64", "ldp v2.q, v3.q, [text, #32]", "ldp v2.q, v3.q, [text, #16]"),
    ("count 64", "mov t.w, #0xfff00000", "mov t.w, #0xffffffff"),
    ("count 64", "\t\tmovi b.2d, #0\n", ""),                                                      # whatever was in there
    ("count 64", "add n.w, n.w, t.w", "add n.w, t.w, t.w"),
    ("count 64", "keep a.16b <= done", "keep a.16b < done"),                                      # not so at the start
    ("count 1", "cinc n.w, n.w, eq", "cinc n.w, n.w, ne"),
    ("count 1", "1 * 0xfffff", "1"),
    ("sum 64", "uadalp t5.2d, v1.4s", "sadalp t5.2d, v1.4s"),
    ("sum 64", "uadalp t5.2d, v1.4s", "uadalp t5.2d, v0.4s"),
    ("sum 64", "add xs, xs, #256", "add xs, xs, #252"),
    ("sum 64", "0x3ffffff", "0x7ffffff"),
    ("sum 1", "adds t.x, total.x, t.x", "add t.x, total.x, t.x"),                                 # nothing has set the flags
    ("sum 1", "\tb.cs out", "\tcmp wzr, t.w\n\tb.cs out"),                                         # another one has
    ("sum 1", "adds t.x, total.x, t.x", "adds t.w, total.w, t.w"),
    ("sum 1", "\tadds t.x, total.x, t.x\n\tb.cs out\n\tmov total.x, t.x\n", "\tadds total.x, total.x, t.x\n\tb.cs out\n"),      # it gives up too late
    ("sum 1", "[xs], #4", "[xs], #8"),
    ("blend 4", "mvn b.16b, a.16b", "neg b.16b, a.16b"),
    ("blend 4", "ursra v1.8h", "usra v1.8h"),                                                     # rounding
    ("blend 4", "rshrn v0.8b", "shrn v0.8b"),
    ("blend 4", "umlal2 v1.8h, y.16b, b.16b", "umlal2 v1.8h, y.16b, a.16b"),
    ("blend 4", "str v0.q, [to], #16", "str v0.q, [to], #12"),
    ("blend 4", "#0x0707, lsl #48", "#0x0607, lsl #48"),
    ("blend 4", "ldr y.q, [to]", "ldr y.q, [from]"),
    ("add 8", "adcs b.x, b.x, d.x", "adds b.x, b.x, d.x"),
    ("add 8", "cset carry.x, cs", "cset carry.x, cc"),
    ("add 8", "stp a.x, b.x, [to, #-48]", "stp a.x, b.x, [to, #-32]"),
    ("add 8", "ldp a.x, b.x, [to, #-48]", "ldp a.x, b.x, [to, #-48]\n\tcmp a.x, #0"),              # the carry is gone
    ("add 8", "cmp carry.x, #1", "cmp carry.x, #0"),
    ("add 8", "ldp c.x, d.x, [from], #64", "ldp c.x, x18, [from], #64\n\tmov d.x, x18"),            # a register of the system
    ("add 8", "ldp c.x, d.x, [from], #64", "ldp c.x, x30, [from], #64\n\tmov d.x, x30"),
    ("add 1", "str x0, [to], #8", "str x0, [to], #8\n\tcbz x0, out"),                              # it gives up after it wrote
]
# These change nothing, and have to be accepted.
SAME = [
    ("find 64", "\tadd i, i, #64\n", ""),                                                         # then the tool adds it
    ("find 64", "\tldp a0.q", "\tprfm pldl1keep, [text, #512]\n\tldp a0.q"),
    ("count 64", "\tadd text, text, #64\n", ""),
    ("count 64", "64 * 255", "64 * 100"),
    ("count 64", "cmeq v1.16b, v1.16b, nl.16b", "cmeq v1.16b, nl.16b, v1.16b"),
    ("count 1", "cmp t.w, #'\\n'\n\tcinc n.w, n.w, eq", "cmp t.w, #10\n\tcsinc n.w, n.w, n.w, ne"),
    ("sum 4", "movi a.2d, #0", "eor a.16b, a.16b, a.16b"),
    ("blend 1", "ldr x.s, [from], #4", "ldr x.d, [from], #4"),                                    # a look at the next pixel, so the last one is for the plain loop
    ("add 1", "ldr x0, [to]\n\tldr x1, [from], #8", "ldr x1, [from], #8\n\tldr x0, [to]"),
    ("add 1", "\tcmp carry.x, #1\n\t\tb.hi out", "\tcmp carry.x, #1\n\t\tb.hi out\n\t\tnop"),
]


def changed(text, head, old, new):
    """The program with this in one of its blocks, and no other block in it."""
    name, k = head.split()
    m = re.search(FAST.format(name, k), text)
    assert old in m[0], (head, old)
    return re.sub(FAST.format(r"\w+", r"\d+"), "", text) + "\n" + m[0].replace(old, new, 1)


def asked(what):
    """Does it ship? If not, why not."""
    head, old, new = what
    start = time.time()
    with tempfile.TemporaryDirectory(dir=SPACE) as d:
        p = Path(d, "p.lsr")
        p.write_text(changed(TEXT, head, old, new))
        g = Program(p)
        assert not g.errors, g.errors[0].what
        got, said = asm.judged(g, head.split()[0], [], judge.ask)
    return bool(got), "; ".join(w for _, w in said), time.time() - start


def mistakes():
    bad, unsure, slow = [], 0, 0
    with ProcessPoolExecutor(4) as pool:
        for (head, old, new), (ships, why, took) in zip([*WRONG, *SAME], pool.map(asked, [*WRONG, *SAME])):
            want, slow = (head, old, new) in SAME, max(slow, took)
            unsure += "no answer" in why
            if os.environ.get("LOUD"):
                print(f"{head}: {new.strip()!r}: {why or 'yes'} ({took:.1f} s)")
            if ships != want:
                bad.append(f"{head}: {old!r} became {new!r}, and it {'ships' if ships else 'does not ship: ' + why}")
    print(f"{len(WRONG)} mistakes and {len(SAME)} harmless changes, the slowest took {slow:.0f} s, {unsure} without an answer in time")
    return bad


def build(text, name, fails=False, env={}):
    """The library, and what was said about it."""
    (SPACE / f"{name}.lsr").write_text(text)
    out = SPACE / f"{name}.dylib"
    out.unlink(missing_ok=True)                             # another file, or the one that is loaded already would answer
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", SPACE / f"{name}.lsr", "-o", out], capture_output=True, text=True, env={**os.environ, **env})
    assert done.returncode == 0, done.stderr
    return out, done.stderr


def labels(path):
    return {m for m in re.findall(r" _asm_(\w+)\.\d+$", sp.run(["nm", path], capture_output=True, text=True).stdout, re.M)}


ALL = {"loop_find", *(f"{m}loop_{n}" for m in ("", "more1_") for n in ("count", "sum", "blend", "add")), "more2_loop_count", "more2_loop_sum"}


def plain():
    return re.sub(FAST.format(r"\w+", r"\d+"), "", TEXT)


def answers(lib, seed, many):
    """What the functions give and leave, for the same inputs with each library. Behind each array, or in front of it, is a page that nobody may touch."""
    r, out, to_, from_ = random.Random(seed), [], Fenced(), Fenced()
    u, lib = ctypes.c_uint32, ctypes.CDLL(str(lib))
    lib.sum.restype = lib.add.restype = ctypes.c_uint64
    edges = [0, 1, 0x7f, 0x80, 0xff, 0x1f, 0x20, 34, 92, 10]
    for turn in range(many):
        n, last = r.choice([r.randrange(40), r.randrange(300), r.choice([63, 64, 65, 127, 128, 129, 255, 256])]), turn % 2
        if turn % 50 == 0:
            n = r.choice([64 * 255, 64 * 256, 64 * 255 + 17, 16 * 255 + 1]) - r.randrange(3)
        way = r.randrange(4)
        x = bytes(r.choice(edges) for _ in range(n)) if way == 0 else bytes([r.choice(edges)]) * n if way == 1 else r.randbytes(n)
        y = bytes([255]) * n if r.random() < 0.2 else bytes(r.choice(edges) for _ in range(n)) if way == 0 else r.randbytes(n)
        text = bytearray(97 + b % 26 for b in x)
        if n and r.random() < 0.8:
            text[r.randrange(n)] = r.choice([34, 92, 10, 0, 31, 32, 33, 127, 128, 160, 255, 29])
        p, _ = from_.put(bytes(text), last)
        out.append(lib.find(p, u(n)))
        p, _ = from_.put(x, last)
        out.append(lib.count(p, u(n)))
        w = n & ~3
        p, _ = from_.put(x[:w], last)
        q, off = to_.put(y[:w], last)
        out.append(lib.sum(p, u(w // 4)))
        lib.blend(q, u(w // 4), p, u(w // 4))
        out.append(to_.get(off, w))
        w = n & ~7
        p, _ = from_.put(x[:w], last)
        q, off = to_.put(y[:w] if way else bytes(255 - b for b in x[:w]), last)      # a carry that runs through all of it, if there is one at the start
        out.append((lib.add(q, u(w // 8), p, u(w // 8)), to_.get(off, w)))
    return out


def runs(many=4000):
    """All instructions ship, also with a program in several units, and do what the plain loops do."""
    bad, want = [], answers(build(plain(), "plain")[0], 5, many)
    for name, env in (("one", {}), ("units", {"LASER_UNITS": "200,200,2000,0"})):
        out, said = build(TEXT, name, env=env)
        if said or labels(out) != ALL:
            bad.append(f"{name}: {said or 'some instructions are missing: ' + str(ALL ^ labels(out))}")
        got = answers(out, 5, many)
        bad += [f"{name}: another answer in call {k}"for k, (a, b) in enumerate(zip(got, want)) if a != b][:3]
    return bad


def stale():
    """After a good build something else is changed. Then a proof from before is worth nothing."""
    head = "fast count 64 * 255 arm64:"
    body = re.search(FAST.format("count", 64), TEXT)[0]
    loop = plain()[plain().index("pub fn count"):plain().index("pub fn sum")]
    good, bad = loop + body, []

    def look(what, text, want, char="\n", env={}, said=""):
        out, told = build(text, "stale", env=env)
        got = labels(out)
        if got != want or said not in told or bool(told) != bool(said):
            bad.append(f"{what}: it has {got or 'no instructions'}, and said: {told}")
        copy = SPACE / f"stale{random.random()}.dylib"      # a name that nobody has loaded yet
        shutil.copy(out, copy)
        n = ctypes.CDLL(str(copy)).count((char.encode() * 5 + b"xyz\0") * 100, ctypes.c_uint32(900))
        if n != 500:
            bad.append(f"{what}: it counts {n} and not 500")
    one, no = {"loop_count"}, "it ships without these instructions"
    look("a good one", good, one)
    look("the same again", good, one)
    look("the plain body looks for something else", good.replace("== '\\n'", "== '\\t'"), set(), "\t", said=no)
    look("both do", good.replace("== '\\n'", "== '\\t'").replace("#'\\n'", "#'\\t'"), one, "\t")
    look("only the block does", good.replace("#'\\n'", "#'\\t'"), set(), said=no)
    look("another block that is right", good.replace("cmeq v1.16b, v1.16b, nl.16b", "cmeq v1.16b, nl.16b, v1.16b"), one)
    look("a `keep` that says nothing", good.replace("and d.16b <= done", "a0 d.16b <= done"), set(), said=no)
    look("another number of blocks", good.replace(head, head.replace("255", "256")), set(), said=no)
    (SPACE / "more_n.lsr").write_text("const n = 1\n")      # `n` and `text` are called something else inside then
    look("a name that another file has as well", f"use more_n\n{good}", one)
    look("a message about one", f"use more_n\n{good.replace('cmp n.w, t.w', 'cmp n.16b, t.w', 1)}", set(), said=": n is a variable of the loop, and those are in n.w")
    look("no block at all", loop, set())                    # that takes the way of `kept.py`
    look("the good one again", good, one)
    # Another checker, that says no to everything, or cannot be read at all.
    copy = SPACE / "compiler"
    shutil.copytree(HERE.parent, copy, ignore=lambda d, names: [n for n in names if n in ("tests", "kept", "build", "ir", "lib", "__pycache__") and (n != "build" or Path(d).name != ".lake")])
    tool = copy / "blocks/.lake/build/bin/blocks"
    tool.parent.mkdir(parents=True, exist_ok=True)
    (SPACE / "stale.lsr").write_text(good)
    for what, script in (("a checker that says no", '#!/bin/sh\nif [ "$1" = ask ]; then echo 0; else echo no; fi\n'), ("a checker that is broken", "#!/bin/sh\nexit 3\n")):
        tool.unlink(missing_ok=True)
        tool.write_text(script)
        tool.chmod(0o755)
        out = SPACE / "other.dylib"
        done = sp.run([sys.executable, "-B", copy / "laser.py", "build", SPACE / "stale.lsr", "-o", out], capture_output=True, text=True)
        if done.returncode or labels(out) or no not in done.stderr:
            bad.append(f"{what}: {labels(out)}, {done.stderr}")
    return bad


def other_words():
    """A compiler that changes one of the words. Then the library is not what was judged, and the plain loop ships."""
    folder, bad = SPACE / "bin", []
    folder.mkdir(exist_ok=True)
    g = laser.ready(HERE / "instructions.lsr")
    word = g.code["sum"]["loop_sum"][20]
    (folder / "clang").write_text(f'#!/bin/sh\nfor f in "$@"; do case "$f" in *.c) sed -i "" "s/{asm_hex(word)}/{asm_hex(word ^ 1)}/" "$f";; esac; done\nexec /usr/bin/clang "$@"\n')
    (folder / "clang").chmod(0o755)
    out, said = build(TEXT, "words", env={"PATH": f"{folder}:{os.environ['PATH']}"})
    if "sum: this ships without its instructions" not in said or labels(out) != {x for x in ALL if "sum" not in x}:
        bad.append(f"a changed word: {labels(out)}, {said}")
    if answers(out, 6, 300) != answers(build(plain(), "plain")[0], 6, 300):
        bad.append("a changed word: another answer")
    for end in "dylib", "o":                                # `targets.py` has its own way to build, and there the words count as much
        out = SPACE / f"for.{end}"
        done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", SPACE / "words.lsr", "-o", out, "--target", "arm64-macos"], capture_output=True, text=True,
                      env={**os.environ, "PATH": f"{folder}:{os.environ['PATH']}"})
        if done.returncode or "sum: this ships without its instructions" not in done.stderr or labels(out) != {x for x in ALL if "sum" not in x}:
            bad.append(f"a changed word, with --target and .{end}: {labels(out)}, {done.stderr}")
    # Each word of each loop, one bit at a time.
    out, _ = build(TEXT, "bits")
    data, tried, r = bytearray(out.read_bytes()), 0, random.Random(3)
    for name, codes in g.code.items():
        for words in codes.values():
            code = b"".join(w.to_bytes(4, "little") for w in words)
            at = data.index(code)
            for k in range(0, len(words), 3):
                spot, bit = at + 4 * k + r.randrange(4), 1 << r.randrange(8)
                data[spot] ^= bit
                (SPACE / "flipped.dylib").write_bytes(data)
                data[spot] ^= bit
                tried += 1
                if asm.missing(g.code, SPACE / "flipped.dylib") != [name]:
                    bad.append(f"nobody saw that word {k} of {name} is another one")
    print(f"{tried} words with one bit changed")
    return bad


def asm_hex(w):
    return f"0x{w:08x}"


def elsewhere():
    """C for others: on another processor it has the plain loop."""
    (SPACE / "c.lsr").write_text(TEXT)
    sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", SPACE / "c.lsr", "-o", SPACE / "c.c"], check=True)
    done = sp.run(["clang", "-w", "-O1", *NO_SLP, "-arch", "x86_64", "-c", "-I", HERE.parent, "-o", SPACE / "c.o", SPACE / "c.c"], capture_output=True, text=True)
    return [done.stderr[:500]] if done.returncode else []


def guide():
    """The program in the guide ships as it stands."""
    text = (HERE.parent / "guide/blocks.md").read_text()
    out, said = build(re.search(r"(?s)## Instructions in the place of a block.*?```\w*\n(.*?)```", text)[1], "guide")
    return [] if labels(out) == {"loop_count"} and not said else [f"{labels(out)} {said}"]


def axioms():
    """What the proof stands on."""
    f = SPACE / "axioms.lean"
    f.write_text("import Blocks\n#print axioms Blocks.claim6\n")
    said = sp.run(["lake", "env", "lean", f], cwd=HERE.parent / "blocks", capture_output=True, text=True).stdout
    return [] if re.sub(r"\s+", " ", said).strip().endswith("depends on axioms: [propext, Classical.choice, Quot.sound]") else [said]


if __name__ == "__main__":
    tests = {"runs": runs, "mistakes": mistakes, "stale": stale, "other_words": other_words, "elsewhere": elsewhere, "guide": guide, "axioms": axioms}
    bad = 0
    try:
        for name, test in tests.items():
            if not sys.argv[1:] or any(w in name for w in sys.argv[1:]):
                start, got = time.time(), test()
                bad += len(got)
                print("\n".join([f"{name}: {'WRONG' if got else 'ok'} ({time.time() - start:.0f} s)", *got]), flush=True)
    finally:
        shutil.rmtree(SPACE, ignore_errors=True)
    sys.exit(bad > 0)
