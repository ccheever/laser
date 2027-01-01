"""Libraries for other machines: python3 -B tests/machines.py [--in FOLDER=THERE COMMAND…]

Without a machine to run them on, this builds for each of them, and looks into the version for any processor: there may be no instruction in there that some processor lacks.
With COMMAND, each a way to run a program for x86-64 Linux that lies in FOLDER, called THERE by that machine, the real thing runs: every operation on lanes, words and blocks against
what its plain loop gives here, the published answers for CRC-32C, SHA-256 and AES, and loops with several cores. A command may say what level it has to reach, as in
`2:qemu-x86_64 -cpu max`. This takes `zig cc`, for a C library to link with."""
import os, random, re, shlex, struct, subprocess as sp, sys, tempfile
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent)]
sys.path.append(str(HERE))
import ctypes
import importlib.util
import laser
import targets
from laws import library
from program import Program
spec = importlib.util.spec_from_file_location("lanes_test", HERE / "lanes.py")
ops = importlib.util.module_from_spec(spec)
sys.modules["lanes_test"] = ops
spec.loader.exec_module(ops)

# What came after the first x86-64 of 2003, by how the assembler calls it.
LATER = re.compile(r"\s(v[a-z]\w+|crc32\w*|popcnt\w*|lzcnt\w*|movbe\w*|aes\w+|sha256\w+|pclmul\w*|pshufb|phadd\w+|pabs\w+|palignr|pmaddubsw|pmulhrsw|pmul(ld|dq)|pblend\w+|blend\w+|round[ps][sd]|ptest|pminu[wd]|pmaxu[wd]|pmins[bd]|pmaxs[bd]|"
                   r"pmov[sz]x\w+|pext[bdq]|pinsr[bdq]|packusdw|pcmp(eqq|gtq)|movddup|haddp[sd]|andn[lq]?|bl[sz]\w+|bextr\w*|bzhi\w*|pdep\w*|pext[lq]|mulx\w*|rorx\w*|s[ah][rl]x\w*|xgetbv|cmpxchg16b)\s")
DRIVER = r"""
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <stdbool.h>
#include <stdint.h>
typedef uint64_t u64; typedef uint32_t u32; typedef uint8_t u8;
ASKS
void as_published(void);
void histogram(u32 *, u32, const u8 *, u32); u64 sum(const u32 *, u32); u32 highest(const u32 *, u32), find(const u8 *, u32, u8), find_fast(const u8 *, u32, u8);
typedef void F(void *, ...);
DECLARED
static F *const ops[] = { NAMES };
static u32 word(FILE *f) { u32 x; if (fread(&x, 4, 1, f) != 1) exit(9); return x; }
static void canon(u8 *p, u32 n, u32 real) {
    for (u32 i = 0; real && i < n; i += real) { double d; float s; if (real == 4) memcpy(&s, p + i, 4), d = s; else memcpy(&d, p + i, 8); if (d != d) memset(p + i, 0x7f, real); }
}
int main(int c, char **v) {
    printf("level %d\n", LEVEL_); fflush(stdout);
    as_published();
    u8 *data = malloc(3000001); u32 *words = malloc(12000004), a[256] = {0}, b[256] = {0}, most = 0, rng = 1; u64 all = 0;
    for (u32 i = 0; i < 3000001; i++) rng = rng * 1664525u + 1013904223u, data[i] = rng >> 24 | 1, words[i] = rng, all += rng, most = rng > most ? rng : most;
    data[2700007] = 0;
    for (u32 i = 0; i < 3000001; i++) a[data[i]]++;
    histogram(b, 256, data, 3000001);
    if (memcmp(a, b, sizeof a) || sum(words, 3000001) != all || highest(words, 3000001) != most || find(data, 3000001, 0) != 2700007 || find_fast(data, 3000001, 0) != 2700007) return puts("the loops with several cores differ"), 1;
    FILE *f = fopen(v[1], "rb"); u32 bad = 0, done = 0, count = word(f);
    u8 *page = mmap(0, 32768, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0); mprotect(page + 16384, 16384, PROT_NONE);
    for (u32 k = 0; k < count; k++) {
        u32 op = word(f), args = word(f), size = word(f), real = word(f), k_ = word(f); static u8 at[3][64] __attribute__((aligned(64))); u8 want[64], got[64] = {0}; void *p[3] = {at[0], at[1], at[2]};
        for (u32 j = 0; j < args; j++) { u32 n = word(f), back = word(f); if (back) p[j] = page + 16384 - n - (back - 1); if (n && fread(p[j], n, 1, f) != 1) return 9; }
        if (fread(want, size, 1, f) != 1) return 9;
        if (k_) ((void (*)(void *, u32, void *))ops[op])(p[0], k_ - 1, got); else if (args == 1) ops[op](p[0], got); else if (args == 2) ops[op](p[0], p[1], got); else ops[op](p[0], p[1], p[2], got);
        canon(got, size, real), canon(want, size, real); done++;
        if (memcmp(want, got, size) && bad++ < 20) { printf("op%u gives ", op); for (u32 i = 0; i < size; i++) printf("%02x", got[i]); printf(" and not "); for (u32 i = 0; i < size; i++) printf("%02x", want[i]); puts(""); }
    }
    printf("%u calls, %u differ\n", done, bad);
    return bad > 0;
}
"""


def cases(rows, plain, seed, turns):
    """What goes in, and what the plain loops give for it here."""
    r, out, base = random.Random(seed), [], ops.room()
    for i, (e, given, (w, n)) in enumerate(rows):
        size, f = ops.SIZE.get(w, 8) // 8 * max(n, 1), getattr(plain, f"op{i}")
        for turn in range(turns):
            k, args, sent = r.randrange(given[0][1] + 1), [], b""
            for j, x in enumerate(x for x in given if x != "k"):
                data = b"".join(ops.number(r, x[0]).to_bytes(ops.SIZE[x[0]] // 8, "little") for _ in range(x[1]))
                back = 0
                if "k" in given:
                    data, back = data[:k * ops.SIZE[x[0]] // 8], 1 + r.choice([0, 0, 1, 8, 64, r.randrange(80)])
                ctypes.memmove(base + 64 * j, data, len(data))
                args.append(ctypes.c_void_p(base + 64 * j))
                sent += struct.pack("<II", len(data), back) + data
            got = ctypes.create_string_buffer(size)
            f(*args, *([ctypes.c_uint32(k)] if "k" in given else []), got)
            out.append(struct.pack("<5I", i, len(args), size, {"f32": 4, "f64": 8}.get(w, 0), k + 1 if "k" in given else 0) + sent + got.raw)
    return struct.pack("<I", len(out)) + b"".join(out)


def build(name, target, out, *more):
    said = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", name, "--target", target, "-o", out, *more], capture_output=True, text=True)
    if said.returncode:
        raise SystemExit(f"{name} for {target}: {said.stderr[-1500:]}")
    return out


def looks(d, rows):
    """All that can be said without another machine."""
    bad = []
    at = Path(d, "ops.lsr")
    share = HERE.parent.parent / "one/control/share/share.lsr"
    for target, (kind, levels) in targets.TARGETS.items():
        if target == "arm64-bare":                          # that is no library: raw.py looks at it
            continue
        for name in (at, share) if target != "wasm32" else (share,):      # WebAssembly has no `fused`
            build(name, target, Path(d, "out" + {"wasm32": ".wasm"}.get(target, ".o" if "linux" in target else ".dylib")))
    g = Program(at)
    text = library(g)
    for target in ("x86_64-linux", "arm64-linux"):
        for n, h in targets.HEADERS.items():
            Path(d, n).parent.mkdir(exist_ok=True)
            Path(d, n).write_text(h)
        for k in range(len(targets.TARGETS[target][1]) + 1):
            c, s = Path(d, "level.c"), Path(d, "level.s")
            c.write_text(text)
            extra = targets.needs(target, targets.TARGETS[target][1][k - 1]) if k else []
            laser.compile_([f"--target={targets.TARGETS[target][0]}", "-nostdlibinc", "-isystem", d, "-O3", *extra, "-S", "-o", s, c])
            later = sorted({m[1] for line in s.read_text().splitlines() if not line.lstrip().startswith(".") and (m := LATER.search(line.split("#")[0] + " "))})
            if target[:3] == "x86" and bool(later) != bool(k):
                bad.append(f"level {k} of {target} has {', '.join(later[:9]) or 'nothing new'}")
            sha = "sha256rnds2" in later
            if target[:3] == "x86" and sha != (k == 2):
                bad.append(f"level {k} of {target} {'has' if sha else 'lacks'} SHA-256")
            if target[:3] == "arm" and not k:               # this assembler refuses what the processor lacks
                laser.compile_([f"--target={targets.TARGETS[target][0]}", "-march=armv8-a", "-c", "-o", Path(d, "level.o"), s])
    return bad


def one_after_the_other(d):
    """What is kept from a build for one machine is of no use to another."""
    share, was, bad = HERE.parent.parent / "one/control/share/share.lsr", os.environ.get("LASER_CACHE"), []
    os.environ["LASER_CACHE"] = str(Path(d, "cache"))
    mach = lambda p: {b"\x07\0\0\x01": "x86_64", b"\x0c\0\0\x01": "arm64"}.get(p.read_bytes()[4:8], "something else")

    def made(*more):
        out = Path(d, "turn.dylib")
        out.unlink(missing_ok=True)
        said = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", share, "-o", out, *more], capture_output=True, text=True)
        names = sp.run(["nm", "-gU", out], capture_output=True, text=True).stdout.split() if out.exists() else []
        return (mach(out), "_histogram" in names, out.read_bytes()) if out.exists() else (said.stderr[-300:], False, b"")
    first = made()
    for more, want in ((["--target", "x86_64-macos"], "x86_64"), (["--flags=-O2 --target=x86_64-apple-macos11"], "x86_64"), (["--flags=-O2 --target=arm64-apple-macos11"], "arm64"), (["--flags=-O1 -fsanitize=address"], first[0])):
        for turn in range(2):                               # the second time everything is known
            got = made(*more)
            if got[:2] != (want, True):
                bad.append(f"{' '.join(more)}, time {turn + 1}, gives a library for {got[0]}{'' if got[1] else ' without its functions'}")
        if made() != first:
            bad.append(f"after {' '.join(more)} the ordinary library is another one")
    os.environ.pop("LASER_CACHE")
    if was:
        os.environ["LASER_CACHE"] = was
    return bad


NAMED = ["record Row: xs: u32[+]\nrecord Row_at1: n: u64, xs: u32[+]\npub fn fill(edit r: Row, edit s: Row_at1):\n\tr.xs.add(1)\n\ts.xs.add(2)\n", "pub fn look_at1(x: u32) -> u32: return x + 2\n",
         "pub fn look(x: u32) -> u32: return x + 1\n", "pub fn look_at_1(x: u32) -> u32: return x + 3\n"]


def versions(d):
    """A function may be called like a version of another one. Asked on this machine, which gets the versions that a library for Linux has."""
    bad, was = [], (targets.TARGETS["arm64-macos"], targets.asks)
    targets.TARGETS["arm64-macos"], targets.asks = (was[0][0], targets.ARM), lambda *a: was[1](*a).replace("extern unsigned long getauxval(unsigned long);", "").replace("getauxval(16)", "~0ull")
    try:
        for k, parts in enumerate((NAMED, NAMED[::-1])):
            at, out = Path(d, f"named{k}.lsr"), Path(d, f"named{k}.dylib")
            at.write_text("".join(parts))
            try:
                targets.build_for(laser, at, out, [], "arm64-macos")
            except laser.Mistakes as e:
                bad.append(f"names that end like versions: {str(e)[:300]}")
                continue
            for level in "01":
                code = f"import ctypes\nl = ctypes.CDLL({str(out)!r}); r, s = (ctypes.c_uint64 * 2)(), (ctypes.c_uint64 * 3)()\nl.fill(r, s); l.end_Row(r); l.end_Row_at1(s)\nprint(l.look(100), l.look_at1(100), l.look_at_1(100))"
                said = sp.run([sys.executable, "-c", code], capture_output=True, text=True, env={**os.environ, "LASER_LEVEL": level})
                if said.stdout != "101 102 103\n":
                    bad.append(f"names that end like versions, level {level}: {said.stdout.strip()} {said.stderr[-200:]} (exit {said.returncode})")
    finally:
        targets.TARGETS["arm64-macos"], targets.asks = was
    return bad


def main():
    rows = [*ops.programs(), *ops.special()]
    with tempfile.TemporaryDirectory() as d:
        at = Path(d, "ops.lsr")
        at.write_text(ops.text(rows))
        if "--in" not in sys.argv:
            bad = looks(d, rows) + (one_after_the_other(d) if sys.platform == "darwin" else []) + (versions(d) if (sys.platform, os.uname().machine) == ("darwin", "arm64") else [])
            print("\n".join(bad) or f"{len(targets.TARGETS) - 1} machines, and no processor meets an instruction that it lacks")
            return bool(bad)
        here, there = sys.argv[sys.argv.index("--in") + 1].split("=")
        g = Program(at)
        plain = ops.built(d, "plain", "#define PLAIN 1\n" + library(g))
        Path(here, "cases").write_bytes(cases(rows, plain, 1, 40))
        bad = 0
        for target, zig in (("x86_64-linux", "x86_64-linux-musl"), ("arm64-linux", "aarch64-linux-musl")):
            ways = [w for w in sys.argv[sys.argv.index("--in") + 2:] if w.startswith("arm:") == (target[:3] == "arm")]
            if not ways:
                continue
            made = [build(at, target, Path(d, "ops.o")), build(HERE / "machines.lsr", target, Path(d, "known.o")), build(HERE.parent.parent / "one/control/share/share.lsr", target, Path(d, "share.o"))]
            c = Path(d, "driver.c")
            c.write_text(DRIVER.replace("ASKS", targets.asks(target, targets.TARGETS[target][1])).replace("DECLARED", "\n".join(f"F op{i};" for i in range(len(rows)))).replace("NAMES", ", ".join(f"op{i}" for i in range(len(rows)))))
            sp.run(["zig", "cc", "-w", "-target", zig, "-O1", "-static", "-fno-sanitize=all", "-Wl,-z,norelro", "-o", Path(here, "run-" + target), c, *made], check=True)
            for way in ways:
                level, command = way.split(":", 1) if ":" in way and not way.startswith("arm:") else way.split(":", 2)[1:]
                got = sp.run([*shlex.split(command.replace("PROGRAM", f"{there}/run-{target} {there}/cases"))], capture_output=True, text=True)
                right = not got.returncode and f"level {level}\n" in got.stdout
                bad += not right
                print(f"{'ok   ' if right else 'WRONG'} {target}, level {level}: {got.stdout.strip().replace(chr(10), ', ')[-900:]} {got.stderr[-300:]}")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
