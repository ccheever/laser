"""Do `copy_`, `append_` and `alike_` of rt.h what memmove and memcmp do, and is a short piece in lanes what it says? python3 -B tests/short.py: every length up to 80, every distance up to 40 either way, and every single byte that differs.

What reads 16 bytes at once may only read units of 16 bytes that begin at a multiple of 16 and have some of the piece in them. No page ends inside of such a unit, and no memory tag, so each address is looked at.
On a Mac whose processor has memory tags it all runs once more in a process that asks for them. There a look at one byte beside what `malloc` gave ends the process."""
import os, pathlib, re, subprocess as sp, sys, tempfile
sys.path.insert(0, str(pathlib.Path(__file__).parent.parent))
from laser import CLANG
C = """#define SHIP
static const char *const kinds[] = {0}, *const files[] = {0};
#include "rt.h"
#include <sys/mman.h>
int main(void) {
    static u8 a[200], b[200], c[200];
    for (int n = 0; n <= 80; n++) for (int d = -40; d <= 40; d++) {
        for (int i = 0; i < 200; i++) a[i] = b[i] = (u8)(i * 37 + n);
        copy_(a + 60 + d, a + 60, (u64)n), memmove(b + 60 + d, b + 60, (u64)n);
        if (memcmp(a, b, 200)) return printf("copy of %d bytes, %d away\\n", n, d), 1;
    }
    u8 *end = mmap(0, 32768, 3, MAP_ANON | MAP_PRIVATE, -1, 0); mprotect(end + 16384, 16384, 0); end += 16384;      // nothing may be read behind this
    for (int n = 0; n <= 80; n++) for (int back = 0; back < 40; back++) for (int room = n; room < n + 20; room++) {
        u8 *from = end - n - back; for (int i = 0; i < n + back; i++) from[i] = (u8)(i * 37 + n);
        memset(a, 9, 200), append_(a, from, (u64)n, (u64)room);
        if (memcmp(a, from, (u64)n)) return printf("%d bytes added\\n", n), 1;
        for (int i = room; i < 200; i++) if (a[i] != 9) return printf("%d bytes added, and more written than there is room for\\n", n), 1;
    }
    for (int n = 0; n <= 80; n++) for (int k = -1; k <= n; k++) for (int bit = 0; bit < 8; bit++) {
        for (int i = 0; i < 200; i++) a[i] = c[i] = (u8)(i * 91 + n);
        c[50 + k] ^= 1 << bit;
        if (alike_(a + 50, c + 50, (u64)n) != (k < 0 || k == n)) return printf("%d bytes, and byte %d is another\\n", n, k), 1;
    }
    return 0;
}"""
KINDS = [(w, n) for w, bits in (("u8", 8), ("i8", 8), ("u16", 16), ("i16", 16), ("u32", 32), ("i32", 32), ("f32", 32), ("u64", 64), ("i64", 64), ("f64", 64)) for n in (2, 4, 8, 16, 32, 64) if n * bits in (64, 128, 256, 512)]
UNIT = """#include <stdio.h>
#include <stdlib.h>
static void unit_(unsigned long long at, const void *p, unsigned long long n) {
    if (at & 15 || at + 16 <= (unsigned long long)p || at >= (unsigned long long)p + n) printf("16 bytes are read %lld from the start of a piece of %llu\\n", (long long)(at - (unsigned long long)p), n), exit(1);
}
"""
LANES = """#include "lanes.c"
#include <sys/mman.h>
#define TRY(w, k) for (int n = 0; n <= k; n++) for (int at = 0; at < 17; at++) { \\
        u8 *all = TAGS ? malloc((size_t)n * sizeof(w) + 1) : at == 16 ? end - n * (int)sizeof(w) : begin + at * (int)sizeof(w); w to[k], as[k] = {0}; \\
        if (TAGS && at) { free(all); break; } \\
        for (int i = 0; i < n * (int)sizeof(w); i++) all[i] = (u8)(i * 37 + n + 1); \\
        memcpy(as, all, (size_t)n * sizeof(w)); DOOR(w##x##k##_of)((const void *)all, (size_t)n, (void *)to); \\
        if (memcmp(to, as, sizeof to)) return printf(#w "x" #k " of %d\\n", n), 1; \\
        if (TAGS) free(all); }
int main(void) {
    if (TAGS && !((unsigned long long)malloc(24) >> 56)) return puts("no tags"), 0;
    u8 *begin = mmap(0, 49152, 3, MAP_ANON | MAP_PRIVATE, -1, 0), *end = begin + 32768; mprotect(begin, 16384, 0), mprotect(end, 16384, 0), begin += 16384;    // nothing may be read before `begin`, or from `end` on
    static u8 room[200];
    if (TAGS) for (int n = 1; n <= 80; n++) for (int at = 0; at < n; at++) { u8 *p = malloc((size_t)n); memset(p, n, (size_t)n); append_(room, p + at, (u64)(n - at), 200); if (room[n - at - 1] != n) return printf("%d bytes added\\n", n), 1; free(p); }
    TRIES
    return 0;
}
"""
TAGS = """<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>""" + "".join(f"<key>com.apple.security.hardened-process{x}</key>{y}" for x, y in (
    ("", "<true/>"), (".enhanced-security-version-string", "<string>1</string>"), (".hardened-heap", "<true/>"), (".checked-allocations", "<true/>"))) + "</dict></plist>"
LOAD = re.compile(r'__asm__\("ldr %q0, \[%1\]" : "=w"\(\w+\) : "r"\(([^()]*)\)')


PLANTS = [('"r"(last)', '"r"(first + 16)'), ("first + 16 < last ? first + 16 : last", "first + 16"), ("(I8)(up >= ", "(I8)(up > "), ("(u8)((u64)p & 15)", "(u8)((u64)p & 7)")]


def lanes(d, old="", new="", run=lambda *a: sp.run(a, capture_output=True, text=True)):
    """A short piece for every kind of lanes, at every place in a unit and at both ends of a page. What is wrong, or None."""
    here, name = pathlib.Path(__file__).parent.parent, pathlib.Path(d, "lanes")
    name.with_suffix(".lsr").write_text("".join(f"pub fn {w}x{n}_of(xs: {w}[], edit to: {w}[{n}]): to[0..+{n}] = {w}x{n}(xs, 0)\n" for w, n in KINDS))
    made = run(sys.executable, "-B", str(here / "laser.py"), "build", str(name.with_suffix(".lsr")), "-o", str(name.with_suffix(".c")))
    if made.returncode: return made.stderr
    text = name.with_suffix(".c").read_text()
    assert old in text
    text, seen = LOAD.subn(r"unit_(\1, p, n * sizeof *p); \g<0>", text.replace(old, new) if old else text)
    tries = " ".join(f"TRY({w}, {n})" for w, n in KINDS)
    for tags in 0, 1:
        if tags and (sys.platform != "darwin" or run("sysctl", "-n", "hw.optional.arm.FEAT_MTE").stdout.strip() != "1"): continue
        if not tags: name.with_suffix(".c").write_text(UNIT + text)
        else: name.with_suffix(".c").write_text(re.sub(r"unit_\([^;]*\); ", "", text))
        pathlib.Path(d, "tries.c").write_text(f"#define TAGS {tags}\n" + ("" if not tags else "#include <stdio.h>\n#include <stdlib.h>\n") + LANES.replace("TRIES", tries))
        got = run(*CLANG[:-2], "-w", "-I", str(here), "-I", CLANG[-1], "-O2", "-o", str(name), str(pathlib.Path(d, "tries.c")))
        if got.returncode: return got.stderr
        if tags:
            pathlib.Path(d, "tags.plist").write_text(TAGS)
            if (got := run("codesign", "-s", "-", "-f", "--entitlements", str(pathlib.Path(d, "tags.plist")), str(name))).returncode: return got.stderr
        got = run(str(name))
        print(old or "lanes", "with memory tags" if tags else f"{seen} loads looked at", "->", got.stdout.strip() or got.returncode)
        if got.returncode: return "as above"


with tempfile.TemporaryDirectory() as d:
    c, exe = pathlib.Path(d, "s.c"), pathlib.Path(d, "s")
    for old, new in [("", "")] + ([("a + n - sizeof(T), &y", "a + n - sizeof(T) - (n > sizeof(T)), &y"), ("(a[n / 2] ^ b[n / 2]) | ", ""), ("n - 1 <= 15 &&", "n - 1 <= 16 &&"), ("n - 1 <= 15 &&", "n <= 16 &&"), ("room >= 16) {", "room >= 15) {"), ("(last & ~15ull)", "((first & ~15ull) + 16)"), ("(first & ~15ull)", "(first)")] if "--plant" in sys.argv else []):
        rt = pathlib.Path(__file__).parent.parent.joinpath("rt.h").read_text()
        assert old in rt
        pathlib.Path(d, "rt.h").write_text(UNIT + LOAD.sub(r"unit_(\1, from, n); \g<0>", rt.replace(old, new) if old else rt))
        c.write_text(C)
        sp.run([*CLANG[:-2], "-I", d, "-I", CLANG[-1], "-O2", "-fsanitize=address,undefined", "-DKEEP_SHORT", "-o", str(exe), str(c)], check=True)
        got = sp.run([str(exe)], capture_output=True, text=True, env={**os.environ, "ASAN_OPTIONS": "symbolize=0"})      # which can hang on a Mac
        print(old or "as it is", "->", got.stdout.strip() or got.returncode, got.stderr[:600] if not old else '')
        bad = (got.returncode == 0) == bool(old)
        if bad: sys.exit(1)
    if bad := lanes(d): sys.exit(bad)
    for old, new in PLANTS if "--plant" in sys.argv else []:
        if not lanes(d, old, new): sys.exit(1)
