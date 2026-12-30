"""Do `copy_` and `alike_` of rt.h what memmove and memcmp do? python3 -B tests/short.py: every length up to 80, every distance up to 40 either way, and every single byte that differs."""
import pathlib, subprocess as sp, sys, tempfile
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
with tempfile.TemporaryDirectory() as d:
    c, exe = pathlib.Path(d, "s.c"), pathlib.Path(d, "s")
    for old, new in [("", "")] + ([("a + n - sizeof(T), &y", "a + n - sizeof(T) - (n > sizeof(T)), &y"), ("(a[n / 2] ^ b[n / 2]) | ", ""), ("n - 1 <= 15 &&", "n - 1 <= 16 &&"), ("n - 1 <= 15 &&", "n <= 16 &&"), ("room >= 16 &&", "room >= 15 &&"), ("&& ((u64)from & 4095) <= 4080", "")] if "--plant" in sys.argv else []):
        rt = pathlib.Path(__file__).parent.parent.joinpath("rt.h").read_text()
        assert old in rt
        pathlib.Path(d, "rt.h").write_text(rt.replace(old, new) if old else rt)
        c.write_text(C)
        sp.run([*CLANG[:-2], "-I", d, "-I", CLANG[-1], "-O2", "-fsanitize=address,undefined", "-o", str(exe), str(c)], check=True)
        got = sp.run([str(exe)], capture_output=True, text=True)
        print(old or "as it is", "->", got.stdout.strip() or got.returncode, got.stderr[:600] if not old else '')
        bad = (got.returncode == 0) == bool(old)
        if bad: sys.exit(1)
