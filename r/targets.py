"""Libraries for other machines than this one, and for all processors of one kind: `build FILE --target x86_64-linux -o x.so`. LLP 0068.011.

No instruction may ever run that a processor doesn't have. So where not all have the same, a library has several versions of everything: one for any processor of that kind, and
one more for each LEVEL, all of whose features Clang may use anywhere. Each door asks once what this processor has, and what the system lets it use, and takes the best version
that needs nothing else. What Clang is told to use and what is asked for are one table. Within a version nothing is asked any more, so loops are as fast as if there were no other.

LASER_LEVEL=0 takes the version for any processor. It can only ask for less than there is.

Clang can write code for all of these, and what it lacks here are the headers and the linker of the other system. So there are a few lines of headers of our own, with room
enough for what glibc and musl keep in there, and `ld.lld` links."""
import platform
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

from joins import PROBED, SLP, linked
from leads import soon
from syntax import Wrong

HERE = Path(__file__).resolve().parent
# For each feature: what Clang calls it, and where the processor says that it is there: cpuid 1, 7 or 0x80000001, the register, and the bit.
V3 = {"sse3": (1, "c", 0), "ssse3": (1, "c", 9), "fma": (1, "c", 12), "cx16": (1, "c", 13), "sse4.1": (1, "c", 19), "sse4.2": (1, "c", 20), "movbe": (1, "c", 22), "popcnt": (1, "c", 23), "aes": (1, "c", 25),
      "pclmul": (1, "c", 1), "avx": (1, "c", 28), "f16c": (1, "c", 29), "bmi": (7, "b", 3), "avx2": (7, "b", 5), "bmi2": (7, "b", 8), "lzcnt": (0x80000001, "c", 5)}
X86 = [V3, {**V3, "sha": (7, "b", 29)}]
# On Linux the system says it, as one bit each in getauxval(AT_HWCAP).
ARM = [{"aes": (3, 4), "sha2": (6,), "crc": (7,), "lse": (8,), "dotprod": (20,)}]
TARGETS = {"x86_64-linux": ("x86_64-linux-gnu", X86), "arm64-linux": ("aarch64-linux-gnu", ARM), "x86_64-macos": ("x86_64-apple-macos11", X86), "arm64-macos": ("arm64-apple-macos11", []), "wasm32": ("wasm32", []), "arm64-bare": ("aarch64-none-elf", [])}
HEADERS = {
    "stdio.h": "#pragma once\n#include <stddef.h>\ntypedef struct FILE FILE; extern FILE *stderr, *stdout; int printf(const char *, ...), fprintf(FILE *, const char *, ...), snprintf(char *, size_t, const char *, ...), putchar(int), fputc(int, FILE *), fflush(FILE *);\n",
    "stdlib.h": "#pragma once\n#include <stddef.h>\nvoid *malloc(size_t), *calloc(size_t, size_t), *realloc(void *, size_t), free(void *), abort(void) __attribute__((noreturn)), exit(int) __attribute__((noreturn)), *aligned_alloc(size_t, size_t); char *getenv(const char *); "
                "long atol(const char *); float strtof(const char *, char **); double strtod(const char *, char **); int posix_memalign(void **, size_t, size_t);\n",
    "string.h": "#pragma once\n#include <stddef.h>\nvoid *memcpy(void *, const void *, size_t), *memset(void *, int, size_t), *memmove(void *, const void *, size_t); int memcmp(const void *, const void *, size_t), strcmp(const char *, const char *); size_t strlen(const char *);\n",
    "setjmp.h": "#pragma once\ntypedef struct { unsigned long long room[64]; } jmp_buf[1]; int _setjmp(jmp_buf) __attribute__((returns_twice)); void _longjmp(jmp_buf, int) __attribute__((noreturn));\n",
    "time.h": "#pragma once\nstruct timespec { long tv_sec, tv_nsec; }; int clock_gettime(int, struct timespec *);\n#define CLOCK_MONOTONIC 1\n",
    "unistd.h": "#pragma once\n#include <stddef.h>\nlong sysconf(int);\n#define _SC_NPROCESSORS_ONLN 84\n#define _SC_PAGESIZE 30\n",
    "sched.h": "#pragma once\nint sched_yield(void);\n",
    "pthread.h": "#pragma once\n#include <stddef.h>\n#include <sched.h>\ntypedef union { unsigned long long room[8]; } pthread_mutex_t, pthread_cond_t, pthread_attr_t; typedef unsigned pthread_key_t; typedef unsigned long pthread_t;\n#define PTHREAD_MUTEX_INITIALIZER {{0}}\n#define PTHREAD_COND_INITIALIZER {{0}}\n"
                 "#define PTHREAD_CREATE_DETACHED 1\nint pthread_mutex_lock(pthread_mutex_t *), pthread_mutex_unlock(pthread_mutex_t *), pthread_cond_init(pthread_cond_t *, const void *), pthread_cond_signal(pthread_cond_t *), "
                 "pthread_cond_wait(pthread_cond_t *, pthread_mutex_t *), pthread_key_create(pthread_key_t *, void (*)(void *)), pthread_setspecific(pthread_key_t, const void *), pthread_key_delete(pthread_key_t), pthread_attr_init(pthread_attr_t *), "
                 "pthread_attr_setstacksize(pthread_attr_t *, size_t), pthread_attr_setdetachstate(pthread_attr_t *, int), pthread_attr_destroy(pthread_attr_t *), pthread_create(pthread_t *, const pthread_attr_t *, void *(*)(void *), void *), pthread_join(pthread_t, void **), pthread_cond_destroy(pthread_cond_t *);\nvoid *pthread_getspecific(pthread_key_t);\n",
    "sys/random.h": "#pragma once\n#include <stddef.h>\nint getentropy(void *, size_t);\n", "sys/mman.h": "#pragma once\n#include <stddef.h>\nint madvise(void *, size_t, int);\n"}


def machine():
    """What this machine is called here."""
    return f"{ {'AMD64': 'x86_64', 'aarch64': 'arm64'}.get(platform.machine(), platform.machine())}-{'macos' if sys.platform == 'darwin' else 'linux'}"


def native():
    """The target that is this machine, if its processors differ."""
    name = machine()
    return name if TARGETS.get(name, ("", []))[1] else None


def asks(name, levels):
    """C that says which version this processor can run."""
    if name[:3] == "x86":
        bits = [" && ".join(f"(at{leaf:x}[{'abcd'.index(r)}] >> {bit} & 1)" for leaf, r, bit in level.values()) for level in levels]
        look = "\n".join(f"    if (at0[0] >= {leaf} || {int(leaf > 7)} && high[0] >= {leaf}u) CPUID_({leaf}u, at{leaf:x});" for leaf in (1, 7, 0x80000001))
        # Whether the system keeps the registers of AVX for each thread stands in a register of its own.
        found = f"""#define CPUID_(leaf, to) __asm__ volatile("cpuid" : "=a"(to[0]), "=b"(to[1]), "=c"(to[2]), "=d"(to[3]) : "a"(leaf), "c"(0))
    u32 at0[4], high[4], at1[4] = {{0}}, at7[4] = {{0}}, at80000001[4] = {{0}}, kept = 0, up;
    CPUID_(0u, at0); CPUID_(0x80000000u, high);
{look}
    if (at1[2] >> 27 & 1) __asm__ volatile("xgetbv" : "=a"(kept), "=d"(up) : "c"(0));
    bool avx = (kept & 6) == 6;"""
    else:
        bits = [" && ".join(f"(has >> {b} & 1)" for bs in level.values() for b in bs) for level in levels]
        found = "    extern unsigned long getauxval(unsigned long);\n    u64 has = getauxval(16); bool avx = 1;"
    says = "\n".join(f"    if (best == {i} && avx && {b}) best = {i + 1};" for i, b in enumerate(bits))
    return f"""static int level_ = -1;
static __attribute__((noinline, cold)) int look_level_(void) {{
{found}
    int best = 0;
{says}
    const char *less = getenv("LASER_LEVEL");
    if (less && atol(less) < best) best = atol(less) < 0 ? 0 : (int)atol(less);
    __atomic_store_n(&level_, best, __ATOMIC_RELAXED);
    return best;
}}
#define LEVEL_ ({{ int l_ = __atomic_load_n(&level_, __ATOMIC_RELAXED); l_ < 0 ? look_level_() : l_; }})
"""


def doors(text, count):
    """C for the functions that others call: each goes to the version for this processor. `text` is that for any processor, and there each name ends in $at0. No name of a program
    has a `$`, nor one that the compiler makes, so nothing else is called like a version."""
    out = []
    for gives, name, takes in re.findall(r"^(?!static)([\w *]+?[ *])(\w+)\$at0\(([^)]*)\) \{", text, re.M):
        args = ", ".join(re.findall(r"(\w+)(?=,|$)", takes)) if takes != "void" else ""
        own = f" NAMED(\"{name[5:]}\")" if name[:5] == "door_" else ""
        out.append("".join(f"{gives}{name}$at{k}({takes}); " for k in range(1, count)) + f"{gives}{name}({takes}){own};\n__attribute__((visibility(\"default\"))) {gives}{name}({takes}) {{ switch (LEVEL_) {{ "
                   + "".join(f"case {k}: return {name}$at{k}({args}); " for k in range(count - 1, 0, -1)) + f"default: return {name}$at0({args}); }} }}")
    return "\n".join(out)


def tool_for(tool, name):
    """A linker for Linux or WebAssembly."""
    import glob, shutil
    for ld in filter(None, [shutil.which(name), *sorted(glob.glob(f"/opt/homebrew/opt/l*/bin/{name}") + glob.glob(f"/usr/local/opt/l*/bin/{name}"), reverse=True)]):
        return ld
    raise tool.Mistakes(f"this needs {name}, which `brew install lld` has. OUT.o and OUT.c need no linker")


def build_for(tool, path, out, flags, target, without=(), at=0x40080000):
    """One library or object with all versions."""
    if target not in TARGETS:
        raise tool.Mistakes(f"there are {', '.join(TARGETS)}, and not {target}")
    clang_name, levels = TARGETS[target]
    linux, wasm, mac, bare = "linux" in target, target == "wasm32", "macos" in target, target == "arm64-bare"
    if out.suffix not in ((".wasm",) if wasm else (".elf",) if bare else (".o", ".so") if linux else (".o", ".dylib", ".so")):
        raise tool.Mistakes(f"for {target} this writes {'OUT.wasm' if wasm else 'OUT.elf' if bare else 'OUT.o and OUT.so' if linux else 'OUT.o and OUT.dylib'}, and not {out.name}")
    levels = [] if flags and any(f[:2] == "-m" for f in flags) else levels      # whoever names a processor gets code for that one, and has to know where it runs
    texts = []
    for k in range(len(levels) + 1):
        if not (levels or bare or without) and (it := tool.known(path, tool.one)):
            texts, g = [it[0]], it[1]
            break
        g = tool.ready(path, without=without)
        g.level, g.real = f"$at{k}" if levels else "", True
        if g.raw and (target[:5] != "arm64" or levels):
            raise tool.Mistakes(f"{', '.join(g.raw)}: these instructions are for arm64 and one kind of processor. Build with `--target arm64-bare` or `arm64-macos`")
        texts.append(tool.library(g))
        tool.check(g)
    tool.unproved(g, path)
    if bare:
        from raw import bare as alone
        return alone(tool, g, texts[0], out, flags, at)
    if wasm:
        from js_wasm import compile_wasm
        g.errors += [Wrong(d[1], "a module calls its memory like this, so this needs another name to be `pub`") for d in g.fns("pub") if g.plan.outer.get(d[2], d[2]) == "memory"]
        tool.check(g)
        compile_wasm(tool, "#define STOPPED(code) __builtin_trap()\n" + texts[0] + '\n#include "wasm/bare.h"\n', out, [*tool.SHIP(flags), "-fvisibility=default"], tool.objects(path))
        tool.promised(g, texts[0], out)
        return 0
    if levels:
        texts[0] += asks(target, levels) + doors(texts[0], len(texts))
    with tempfile.TemporaryDirectory() as d:
        for n, text in HEADERS.items() if linux else ():
            Path(d, n).parent.mkdir(exist_ok=True)
            Path(d, n).write_text(text)
        about = [f"--target={clang_name}", *(["-nostdlibinc", "-isystem", d, *PROBED] if linux else []), *tool.SHIP(flags), "-fPIC", "-c", "-fvisibility=" + ("hidden" if levels else "default")]
        jobs, made = [], []
        soon(tool, g, texts[0], [*tool.CLANG[1:], *(a for a in about if a != "-c")])
        for k, text in enumerate(texts):
            c, o = Path(d, f"{out.stem}{k}.c"), Path(d, f"{k}.o")
            c.write_text(text)
            jobs.append([*about, *tool.apart(text), *(needs(target, levels[k - 1]) if k else []), "-o", o, c])
            made.append(o)
        ours = ("-nostdlibinc", "-isystem", d) if target == machine() else ()       # C beside a program may need more than our headers have, and here the system has its own
        for i, x in enumerate(tool.objects(path)):
            made.append(Path(d, f"c{i}.o"))
            jobs.append([*[a for a in about if "visibility" not in a and a not in ours], "-o", made[-1], x])
        said = [said * (not fine) for fine, said in [tool.ended(*job) for job in [(tool.compiling(a), a) for a in jobs]]]      # all of them end before anybody complains
        if any(said):
            raise tool.Mistakes(tool.disliked("".join(said)))
        if mac:
            args = ["clang", f"--target={clang_name}", linked(target), *(["-r"] if out.suffix == ".o" else tool.shared(out)), "-o", out, *made]
        else:
            args = [tool_for(tool, "ld.lld"), *SLP, *(["-r"] if out.suffix == ".o" else ["-shared", "--gc-sections", "-z", "relro", "-z", "now", f"-soname={out.name}"]), "-o", out, *made]
        done = sp.run([str(a) for a in args], capture_output=True, text=True)
        if done.returncode:
            raise tool.Mistakes(tool.disliked(done.stderr))
        look = out
        if out.suffix == ".o" and "ALONE(" in texts[0]:     # there the calls have no places yet, so look at what anybody would link of it
            look = Path(d, "look.so")
            done = sp.run([*map(str, [*args[:3], "-shared", "-undefined", "dynamic_lookup"] if mac else [*args[:3], "-shared"]), "-o", str(look), str(out)], capture_output=True, text=True)
            if done.returncode:
                raise tool.Mistakes(tool.disliked(done.stderr))
        bad = tool.other(g, out) if target == "arm64-macos" else ()     # instructions in the place of a block ship only there: `Machine.lean`
        if not bad:
            tool.promised(g, texts[0], out, len(texts), look)
    return build_for(tool, path, out, flags, target, (*without, *bad)) if bad else 0


def needs(target, level):
    return [f"-m{n}" for n in level] if target[:3] == "x86" else ["-march=armv8-a+" + "+".join(level)]
