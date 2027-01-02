"""A name changes nothing: python3 -B tests/names.py [NAME …, or --c [N [FROM]]]. One program with loops, pieces, several cores, texts, maps and facts is built again and again, and each time its function, or its words, have
another name: those that the language brings along, like `min`, and those that the compiler uses itself. It has to give the same numbers each time, built and in `ask`."""
import re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from joins import NO_SLP
from keys import KEYED
from lanes import LANEWISE
from reals import MATH
from special import SPECIAL

PROGRAM = """use map
use sort
record Row:
	WORD: u32
	kids: u32[4]
fn FUNCTION(a1, b1: u32) -> u32: return a1 *% 3 +% b1
fn far(x1: i32) -> i32: return abs(x1)
fn pieces(WORD: u32[]) -> u32:
	var got: u32 = 0
	for p1, at1 in WORD by 7: got = got *% 31 +% p1.len +% at1
	return got
fn add_up(edit WORD: u32, some1: u32[]):
	for x1 in some1: WORD = FUNCTION(WORD, x1)
fn lines(edit to1: u32[], WORD: u32):
	for edit row1, at1 in to1 by 100 at once:
		for edit x1, i1 in row1: x1 = (at1 + i1) ^ WORD
fn single(edit to1: u32[], WORD: u32):
	for edit x1, i1 in to1 at once: x1 = x1 *% WORD +% i1
fn both(WORD: u32[]) -> u32:
	at once:
		let l1 = pieces(WORD)
		let r1 = pieces(WORD[0..<WORD.len / 2])
	return FUNCTION(l1, r1)
fn counted(some1: u32[], WORD: u32) -> u32:
	var sum1: u32 = 0
	var top1: u32 = 0
	for x1 in some1 at once:
		sum1 +%= x1 ^ WORD
	for x1, i1 in some1: top1 = FUNCTION(top1, x1 +% i1)
	for i1 in WORD..<some1.len at once: sum1 +%= some1[i1] *% i1
	return sum1 ^ top1
fn parts(some1: u32[], WORD: u32) -> u32:
	var sum1: u32 = 0
	for p1, at1 in some1 by 64 at once:
		for x1 in p1: sum1 +%= x1 *% (at1 +% WORD)
	return sum1
fn first(some1: u32[], WORD: u32) -> u32:
	for x1, i1 in some1 at once:
		if x1 % 40009 == WORD: return i1
	return some1.len
fn walks(rows1: Row[], from1: u32) -> u32:
	var WORD = from1
	for k1 in rows1[WORD].kids: WORD = k1
	return FUNCTION(WORD, rows1[WORD].WORD)
fn keyed(WORD: u32[]) -> u32:
	var m1: Map[u32, u32]
	for x1 in WORD: m1.set(x1 % 97, FUNCTION(x1, 1))
	var got1: u32 = 0
	for e1 in m1.entries: got1 = got1 *% 7 +% e1.key +% e1.value
	return got1
pub fn all_(n1: u32) -> u64:
	var WORD: u32[+]
	WORD.add_many(n1, 0)
	lines(edit WORD, 12345)
	single(edit WORD, 2654435761)
	let rows1 = [Row(WORD: 5, kids: [1, 1, 0, 1]), Row(WORD: 9, kids: [0, 0, 0, 0])]
	var out1 = u64(walks(rows1, 0))
	out1 = out1 *% 1000003 +% u64(far(-3) as u32)
	var one1: u32 = 1
	add_up(edit one1, WORD)
	for x1 in [pieces(WORD), one1, both(WORD), counted(WORD, 3), parts(WORD, 11), first(WORD, 77), keyed(WORD)]: out1 = out1 *% 1000003 +% x1
	sort(edit WORD)
	return out1 *% 1000003 +% WORD[n1 / 2]
law same_as_ever(): assert all_(1000) == ANSWER
"""
CALL = "import ctypes as c, sys; f = c.CDLL(sys.argv[1]).all_; f.restype = c.c_uint64; print(f(1000), f(300000))"
# What the compiler calls something in the C that it writes, or in what it makes of a loop.
INSIDE = """once_lo once_hi once_xs once_from once_k once_one once_a0 lo hi xs from_ to turn piece list1 turn1 piece1 by1 start stop n i j k v p r s x at_ c len_ room why own_word me g ret stops HIT AT SHORT INDEX main memory
memcpy copy_ drop door stdin NULL true_ bool_ u8_ int_ typedef struct static_ register volatile inline_ restrict errno abs_ f_x l1_x p_x n_x assert_ choose question ANY1 PROVE NAN""".split()
WORDS = ["min", "max", "rotl", "clear", "fine", "odd", "any", "guess", "take", "old", "copy", "alike", "count", "same_items", *KEYED, *MATH, *SPECIAL, *LANEWISE]


def tried(job):
    """What this program gives, or in a tuple what the compiler says if it doesn't want the name."""
    function, word, answer = job
    text = PROGRAM.replace("FUNCTION", function).replace("WORD", word).replace("ANSWER", str(answer))
    with tempfile.TemporaryDirectory() as d:
        Path(d, "p.lsr").write_text(text)
        laser = lambda *a: sp.run([sys.executable, "-B", HERE.parent / "laser.py", *a], cwd=d, capture_output=True, text=True)
        done = laser("build", "p.lsr", "-o", "p.dylib")
        if done.returncode:
            said = done.stdout + done.stderr
            fine = said.startswith("p.lsr:") and "Traceback" not in said and "error:" not in said
            return (said.splitlines()[0],) if fine else said[-600:]
        ran = sp.run([sys.executable, "-c", CALL, Path(d, "p.dylib")], capture_output=True, text=True)      # a stop ends the whole process
        if ran.returncode:
            return f"it ended with {ran.returncode}: {ran.stderr[-300:]}"
        got = [int(x) for x in ran.stdout.split()]
        return got if not answer or (said := laser("--seconds", "0.1", "ask", "p.lsr", "same_as_ever").stdout).startswith(("same_as_ever: always", "same_as_ever: not found")) else said[-600:]


def made_c():
    with tempfile.TemporaryDirectory() as d:
        Path(d, "p.lsr").write_text(PROGRAM.replace("FUNCTION", "zebra").replace("WORD", "yellow").replace("ANSWER", "0"))
        sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", "--cores", "p.lsr", "-o", "p.c"], cwd=d, check=True, capture_output=True)
        return re.sub(r'"[^"\n]*"|//.*', "", Path(d, "p.c").read_text())


def outside():
    """Each word of our own C as the name of an `extern fn`: it is refused in a sentence, or it is the one from outside that is called, in `ask` and in what ships."""
    from names import own_in_c
    ours = {n for h in HERE.parent.glob("*.h") for n in re.findall(r"[A-Za-z_]\w*", re.sub(r"//.*", "", h.read_text()))}
    system = sp.run(["clang", "-E", "-P", "-"], input="".join(f"#include <{h}.h>\n" for h in "math pthread setjmp stdbool stddef stdint stdio stdlib string time unistd sys/mman malloc/malloc arm_neon".split()), capture_output=True, text=True).stdout
    from program import C_WORDS
    rest = sorted(n for n in ours - set(re.findall(r"\w+", system)) - C_WORDS if not own_in_c().fullmatch(n) and not n.startswith("__") and n not in WORDS)
    with tempfile.TemporaryDirectory() as d:
        law = "\n".join(f"\tassert {n}(x) == x ^ {k}" for k, n in enumerate(rest))
        Path(d, "p.lsr").write_text("".join(f"extern fn {n}(x: u32) -> u32\n" for n in rest) + f"pub fn all_there(x: u32):\n{law}\nlaw right(x: u32): all_there(x)\n")
        Path(d, "p.c").write_text("".join(f"unsigned {n}(unsigned x) {{ return x ^ {k}; }}\n" for k, n in enumerate(rest)))
        laser = lambda *a: sp.run([sys.executable, "-B", HERE.parent / "laser.py", *a], cwd=d, capture_output=True, text=True)
        said = laser("--seconds", "0.1", "ask", "p.lsr", "right")
        built = laser("build", "p.lsr", "-o", "p.dylib")
        ran = sp.run([sys.executable, "-c", "import ctypes, sys; ctypes.CDLL(sys.argv[1]).all_there(7)", Path(d, "p.dylib")], capture_output=True, text=True)
        good = not said.returncode and not built.returncode and not ran.returncode
        print(f"{len(rest)} words of our C are the names of functions from outside, and {len(ours) - len(rest)} aren't tried" if good else (said.stdout + said.stderr + built.stderr + ran.stderr)[-3000:])
        return not good


def headers(write=False):
    """Names that the headers of this Mac have and that r/c_names.txt doesn't. A `pub` function of such a name needs a label in our C, or Clang doesn't take it."""
    if sys.platform != "darwin":
        print("only a Mac has these headers")
        return 0
    import json
    from names import c_names
    text = "".join(f"#include <{h}.h>\n" for h in "ctype errno execinfo fcntl math pthread sched setjmp stdatomic stdbool stddef stdint stdio stdlib string time unistd dlfcn sys/file sys/mman os/lock malloc/malloc".split())
    clang = lambda *a: sp.run(["clang", *a, "-x", "c", "-"], input=text, capture_output=True, text=True, check=True).stdout
    names = set(re.findall(r"^#define (\w+)", clang("-E", "-dM"), re.M))
    for d in json.loads(clang("-Xclang", "-ast-dump=json", "-fsyntax-only"))["inner"]:
        names |= {x["name"] for x in [d, *d.get("inner", ())] if x.get("name") and x["kind"] in ("FunctionDecl", "VarDecl", "TypedefDecl", "EnumConstantDecl")}
    names = {n for n in names if re.match("[A-Za-z]", n)}       # those that begin with `_` no `pub` function can have
    if write:
        import textwrap
        Path(HERE.parent, "c_names.txt").write_text("Names in the headers of a Mac, written by `tests/names.py --headers write`\n" + textwrap.fill(" ".join(sorted(names)), 180, break_on_hyphens=False) + "\n")
        return 0
    missing = sorted(names - c_names())
    print(f"these names are missing in c_names.txt: {' '.join(missing)}" if missing else f"{len(names)} names of this Mac's headers are known")
    return bool(missing)


def taken_in():
    """Clang takes a `pub` function into C that calls it, with either kind of LTO, whether that C has the header or says itself what it calls."""
    if sys.platform != "darwin":
        print("elsewhere a label changes no name")
        return 0
    bad = 0
    with tempfile.TemporaryDirectory() as d:
        at = lambda n: str(Path(d, n))
        Path(d, "p.lsr").write_text("extern fn help(x: u32) -> u32\npub fn two(x: u32) -> u32: return help(x) *% 3\npub fn next_one(x: u32) -> u32: return x +% 1\npub fn rows(xs: u32[]) -> u32: return xs[0]\n")
        for out in "p.c", "p.h":
            sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", at("p.lsr"), "-o", at(out)], check=True, capture_output=True)
        rest = '__attribute__((visibility("hidden"))) unsigned help(unsigned x) { return x + 5; }\nint main(int n, char **v) { unsigned a[3] = {n, 2, 3}; return two(n) + rows(a, 3); }\n'
        Path(d, "said.c").write_text("#include <stddef.h>\nunsigned two(unsigned), rows(const unsigned *, size_t);\n" + rest)
        Path(d, "read.c").write_text('#include "p.h"\n' + rest)
        for who in "said", "read":
            for how in "thin", "full":
                clang = lambda *a: sp.run(["clang", "-O3", "-w", *NO_SLP, "-Wl,-mllvm,-vectorize-slp=false", "-fvisibility=hidden", f"-flto={how}", *a], cwd=d, capture_output=True, text=True)
                made = [clang("-c", "p.c"), clang("-c", f"{who}.c"), clang("p.o", f"{who}.o", "-o", "p")]
                code = sp.run(["xcrun", "llvm-objdump", "-d", "--no-show-raw-insn", at("p")], capture_output=True, text=True).stdout.partition("<_main>:")[2].partition("\n\n")[0]
                if any(x.returncode for x in made) or sp.run([at("p")]).returncode != 19 or not code or re.search(r"\sbl?\s", code):
                    bad += 1
                    print(f"{who}, {how}: " + ("".join(x.stderr for x in made)[-600:] or f"a call is left, or the answer is wrong\n{code}"))
    print("something is wrong" if bad else "each is taken in where it is called, four times")
    return bool(bad)


def main():
    if sys.argv[1:] == ["--lto"]:
        return taken_in()
    if sys.argv[1:] == ["--extern"]:
        return outside()
    if sys.argv[1:2] == ["--headers"]:
        return headers(sys.argv[2:] == ["write"])
    plain = tried(("zebra", "yellow", 0))
    if not isinstance(plain, list):
        print(plain)
        return 1
    names = [x for x in sys.argv[1:] if x != "--why"]
    if names[:1] == ["--c"]:                                # every word of the C that is made for this program, or each so-many-th
        seen = sorted({n for n in re.findall(r"[A-Za-z_]\w*", made_c()) if not n.startswith(("zebra", "yellow"))})
        names = seen[int(names[2]) if names[2:] else 0::int(names[1]) if names[1:] else 1]
    names = names or dict.fromkeys([*WORDS, *INSIDE])
    jobs = [("zebra", "yellow", plain[0]), *((n, "yellow", plain[0]) for n in names), *(("zebra", n, plain[0]) for n in names)]
    with ThreadPoolExecutor(8) as pool:
        got = list(zip(jobs, pool.map(tried, jobs)))
    bad = [(f, w, x) for (f, w, _), x in got if not isinstance(x, tuple) and x != plain]
    if "--why" in sys.argv:
        print("\n".join(sorted({x[0] for _, x in got if isinstance(x, tuple)})))
    for f, w, x in bad[:12]:
        print(f"{f if f != 'zebra' else w} as the name of a {'function' if f != 'zebra' else 'word'}: {x if isinstance(x, str) else f'{x} and not {plain}'}")
    print(f"{sum(x == plain for _, x in got)} programs give the same, {sum(isinstance(x, tuple) for _, x in got)} names are refused, {len(bad)} are wrong")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
