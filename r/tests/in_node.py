"""Node, for tests that run what Clang makes for WebAssembly. `Module` stands for `ctypes.CDLL`, and `linked` makes one module of several C files, where `tried` calls a function and says if it stopped."""
import re
import shutil
import subprocess as sp
import sys
from pathlib import Path

R = Path(__file__).resolve().parent.parent

HEADERS = {
    "stdio.h": "#include <stdarg.h>\n#include <stddef.h>\ntypedef struct File FILE;\n#define stderr ((FILE *)0)\n#define stdout stderr\n#define fflush(f) 0\nint printf(const char *, ...), snprintf(char *, size_t, const char *, ...), vsnprintf(char *, size_t, const char *, va_list), "
               "fprintf(FILE *, const char *, ...), fputc(int, FILE *), putchar(int);\n",
    "stdlib.h": "#include <stddef.h>\nvoid *malloc(size_t), *realloc(void *, size_t), free(void *);\n_Noreturn void abort(void);\nfloat strtof(const char *, char **); double strtod(const char *, char **);\n",
    "string.h": "#include <stddef.h>\nvoid *memcpy(void *, const void *, size_t), *memset(void *, int, size_t), *memmove(void *, const void *, size_t);\nint memcmp(const void *, const void *, size_t), strcmp(const char *, const char *);\n"
                "size_t strlen(const char *); char *strrchr(const char *, int);\n"}
HOME = r"""
#include <stdarg.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint32_t u32; typedef uint64_t u64; typedef int64_t i64; typedef u64 __attribute__((aligned(1), may_alias)) u64_; typedef float f32; typedef double f64;
#include "bare.h"
#define AS_IS __attribute__((no_builtin))
AS_IS size_t strlen(const char *a) { size_t n = 0; while (a[n]) n++; return n; }
AS_IS int strcmp(const char *a, const char *b) { while (*a && *a == *b) a++, b++; return (u8)*a - (u8)*b; }
AS_IS void *memset(void *a, int x, size_t n) { for (u8 *at = a; n--;) *at++ = (u8)x; return a; }
AS_IS char *strrchr(const char *a, int c) { const char *at = 0; for (;; a++) { if (*a == (char)c) at = a; if (!*a) return (char *)at; } }
"""
# Whoever writes something hands over how, and where the rest lies: each thing at a place that its size divides.
JS = r"""
const fs = require("fs"); Error.stackTraceLimit = 0;
let e, said = ""; const all = () => new Uint8Array(e.memory.buffer);
const text = (p, most = 1 << 30) => { const m = all(); let q = p; while (m[q] && q - p < most) q++; return Buffer.from(m.slice(p, q)).toString("latin1"); };
const written = (how, at) => {
    const d = new DataView(e.memory.buffer), small = () => (at += 4, d.getUint32(at - 4, true)), large = () => (at = (at + 7 & ~7) + 8, d.getBigUint64(at - 8, true));
    return text(how).replace(/%(0?)(\d*)(?:\.(\*|\d+))?(ll|l|z)?([dusxcg%])/g, (_, zero, wide, part, long, kind) => {
        if (kind == "%") return "%";
        const most = part == "*" ? small() : +part, x = kind == "g" ? (large(), d.getFloat64(at - 8, true)) : long == "ll" ? large() : small();
        const s = kind == "s" ? text(x, most || undefined) : kind == "c" ? String.fromCharCode(x) : kind == "x" ? x.toString(16) : kind == "d" ? (long == "ll" ? BigInt.asIntN(64, x) : x | 0).toString() : x.toString();
        return s.padStart(+wide, zero || " ");
    });
};
const env = {
    printf: (how, at) => (said += written(how, at), 0), putchar: c => (said += String.fromCharCode(c), c), vsnprintf: (to, n, how, at) => { const s = written(how, at), m = all(); m.set(Buffer.from(s.slice(0, n - 1), "latin1"), to); m[to + Math.min(s.length, n - 1)] = 0; return s.length; },
    tried: f => { const sp = e.__stack_pointer.value; try { e.__indirect_function_table.get(f)(); return 0; } catch (x) { if (!(x instanceof WebAssembly.RuntimeError)) throw x; e.__stack_pointer.value = sp; return x.message == "unreachable" ? 1 : 2; } }};
const made = at => { const m = new WebAssembly.Module(fs.readFileSync(at)), all = {env}; for (const i of WebAssembly.Module.imports(m)) if (!(i.name in env)) env[i.name] = () => { throw new Error(i.name + " is not there"); }; e = new WebAssembly.Instance(m, {env}).exports; };
"""
CALLS = JS + r"""
made(process.argv[1]); e.memory.grow(1);
const at = e.memory.buffer.byteLength - 65536, some = Buffer.alloc(1 << 16); let rest = "";
for (;;) {
    let n = 0; try { n = fs.readSync(0, some); } catch (x) { if (x.code == "EAGAIN") continue; if (x.code != "EOF") throw x; }
    if (!n) break;
    rest += some.toString("latin1", 0, n);
    for (let k; (k = rest.indexOf("\n")) >= 0; rest = rest.slice(k + 1)) {
        const [name, size, ...given] = rest.slice(0, k).split(" "), sp = e.__stack_pointer?.value; let gives;
        all().fill(0, at, at + 4096);
        try { e[name](...given.map((x, i) => x[0] == "w" ? +x.slice(1) : (all().set(Buffer.from(x.slice(1), "hex"), at + 128 * i + 512), at + 128 * i + 512)), at); gives = Buffer.from(all().slice(at, at + +size)).toString("hex"); }
        catch (x) { gives = "! " + x.message; if (sp !== undefined) e.__stack_pointer.value = sp; }
        fs.writeSync(1, gives + "\n");
    }
}
"""
WHOLE = JS + r"""
made(process.argv[1]); let gives = 9; try { gives = e.whole(+process.argv[2], +process.argv[3]); } finally { fs.writeSync(1, said); } process.exit(gives);
"""


def tools():
    """Clang and its linker, as a build for WebAssembly finds them."""
    sys.path[:0] = [] if str(R) in sys.path else [str(R)]
    import js_wasm
    import laser
    return js_wasm.tools(laser)


def there():
    """Is there all that it takes? If not, this says which tool is missing. Any other mistake is one of ours, and stops the test."""
    sys.path[:0] = [] if str(R) in sys.path else [str(R)]
    from laser import Mistakes
    try:
        return bool(tools()) if shutil.which("node") else bool(print("nothing was tried: no node"))
    except Mistakes as e:
        print(f"nothing was tried: {e}")
        return False


class Module:
    """Its functions take pointers into a page, words, and last a buffer that they write."""
    def __init__(self, path, page=16384):
        self.page, self.node = page, sp.Popen(["node", "-e", CALLS, str(path)], stdin=sp.PIPE, stdout=sp.PIPE, text=True, bufsize=1)

    def __getattr__(self, name):
        import ctypes

        def call(*args):
            *given, out = args
            there = lambda at: ctypes.string_at(at, min(64, self.page - at % self.page)).hex()
            self.node.stdin.write(" ".join([name, str(len(out)), *(f"p{there(x.value)}" if isinstance(x, ctypes.c_void_p) else f"w{x.value}" for x in given)]) + "\n")
            if (said := self.node.stdout.readline().strip())[:1] in ("", "!"):
                raise RuntimeError(f"{name} ended: {said}")
            ctypes.memmove(out, bytes.fromhex(said), len(out))
        return call

    def close(self):
        self.node.stdin.close()
        self.node.wait()


def linked(folder, files, out):
    """One module of these C files, each with its flags. Says what Clang doesn't like, or nothing."""
    from js_wasm import FLAGS
    (clang, ld), folder = tools(), Path(folder)
    for n, text in {**HEADERS, "home.c": HOME}.items():
        (folder / n).write_text(text)
    for at, how in [*files.items(), (folder / "home.c", ["-O1"])]:
        done = sp.run([clang, *FLAGS, *how, "-I", str(folder), "-I", str(R / "wasm"), "-I", str(R), "-c", str(at), "-o", f"{at}.o"], capture_output=True, text=True)
        if done.returncode:
            return f"{Path(at).name}: " + "\n".join(x for x in done.stderr.split("\n") if "error" in x)[:1500]
    done = sp.run([ld, "--no-entry", "--export=whole", "--export=__stack_pointer", "--export-table", "--allow-undefined", "-z", "stack-size=1048576", "--stack-first", *(f"{at}.o" for at in [*files, folder / "home.c"]), "-o", str(out)], capture_output=True, text=True)
    return done.stderr[:1500] if done.returncode else ""


def moved(folder, at, how):
    """The functions in which Clang moves lanes below 32 bits to the right one by one. It keeps what was cut off above them, and only some numbers show that: see UNSTEADY in rt.h."""
    from js_wasm import FLAGS
    text = sp.run([tools()[0], *FLAGS, *how, "-I", str(folder), "-I", str(R / "wasm"), "-I", str(R), "-S", str(at), "-o", "-"], capture_output=True, text=True).stdout
    alone = re.compile(r"\bi32\.shr_u\b[^\n]*\n(?:[^\n]*\n){0,2}[^\n]*\bi(?:8x16|16x8)\.replace_lane\s+[1-9]")      # a number from outside, moved before it goes into all lanes, begins with the first
    return [m[1] for m in re.finditer(r"^([\w.$]+):[^\n]*\n\s*\.functype.*?^\s*end_function", text, re.M | re.S) if alone.search(m[0])]


def whole(path):
    """How to call the function `whole` in there: with two numbers more. What it writes comes out, and what it gives is how it ends."""
    return ["node", "-e", WHOLE, str(path)]
