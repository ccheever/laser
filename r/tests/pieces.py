"""Do lists get the memory that they think they have? See pieces.h. python3 -B tests/pieces.py [SEED] [--plant]

Lists of small and large things grow, shrink, move and end in no order, in many threads that come and go. The same work runs with a plain `malloc` and with the store of freed pieces, and must say the
same. It runs with the sanitizers, which see each byte that is outside of a piece. In the end every piece has to be back, and a library that is unloaded may leave nothing behind that a thread still calls.
With --plant, small mistakes in the store have to be noticed."""
import os
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402
KINDS = [("One", "a: u8", "One(a: u8(k & 255))", "x.a"), ("Three", "a: u8[3]", "", ""), ("Eight", "a: u64", "Eight(a: u64(k))", "x.a"), ("Twelve", "a, b, c: u32", "Twelve(a: k, b: k, c: k)", "x.a) +% u64(x.c"),
         ("Forty", "a: u64[5]", "", ""), ("Hundred", "a: u8[100]", "", ""), ("Thousand", "a: u8[1000]", "", ""), ("Large", "a: u8[1500]", "", "")]
WORK = """
record Many{n}:
	lists: {n}[+][+]
fn work{n}(edit all: Many{n}, luck: u64, k: u32) -> u64:
	let i = u32(luck >> 8 & 0xffff) % 24
	let more = u32(luck >> 40 & 0xffff)
	while all.lists.len <= i:
		all.lists.add([])
	let step = luck % 16
	if step < 9:
		all.lists[i].add({make})
	else if step < 11:
		for j in 0..<more % 40:
			all.lists[i].add({make})
	else if step < 12:
		all.lists[i].room(more % 70)
	else if step < 13:
		all.lists[i].cut(all.lists[i].len / 2)
	else if step < 15:
		all.lists[i] = []
	else if i % 5 == 0:
		all = Many{n}()
		return 1
	else:
		var other = copy(all.lists[i])
		all.lists.add(take(edit other))
	var sum = u64(all.lists.len)
	for list in all.lists:
		sum = sum *% 31 +% u64(list.len)
		for x in list:
			sum = sum *% 31 +% u64({get})
	return sum
pub fn turns{n}(seed: u64, n: u32) -> u64:
	var all = Many{n}()
	for k in 0..<100:
		all.lists.add([{make0}])
	all = Many{n}()
	var luck = seed
	var sum: u64 = 0
	for k in 0..<n:
		luck = (luck ^ luck >> 27) *% 0x9e3779b97f4a7c15 +% 1
		sum = sum *% 31 +% work{n}(edit all, luck ^ luck >> 31, k)
	return sum
"""


def program():
    out = []
    for n, field, make, get in KINDS:
        out.append(f"record {n}:\n\t{field}")
        if not make:
            out.append(f"fn new{n}(k: u32) -> {n}:\n\tvar x: {n}\n\tfor edit b in x.a:\n\t\tb = {'u64(k)' if n == 'Forty' else 'u8(k & 255)'}\n\treturn x")
        out.append(WORK.format(n=n, make0=(make or f"new{n}(k)"), make=make or f"new{n}(k)", get=get or "x.a[0]) +% u64(x.a[x.a.len - 1]"))
    return "\n".join(out)


COUNT = """// Counts the pieces that are out, and looks whether each is as large as what is asked of it.
#pragma once
#include <stdlib.h>
#include <stdatomic.h>
extern _Atomic long out_;
static inline void *count_malloc(size_t n) { void *p = malloc(n); out_ += p != 0; return p; }
static inline void *count_calloc(size_t n, size_t m) { void *p = calloc(n, m); out_ += p != 0; return p; }
static inline void *count_realloc(void *p, size_t n) { void *q = realloc(p, n); out_ += !p && q; return q; }
static inline void count_free(void *p) { out_ -= p != 0; free(p); }
#define malloc count_malloc
#define calloc count_calloc
#define realloc count_realloc
#define free count_free
"""
DRIVER = """
#include <dlfcn.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
typedef uint64_t Turns(uint64_t, uint32_t);
static const char *names[] = {NAMES};
static Turns *work[8]; static uint64_t got[8][64]; static uint64_t seed; static _Atomic int here, gone;
static void *one(void *k) { long i = (long)k; for (int w = 0; w < 8; w++) got[w][i] = work[(w + i) % 8](seed + i, TURNS), got[w][i] = got[w][i] * 8 + (w + i) % 8; return 0; }
static void *late(void *k) { work[0](seed, 500); here = 1; while (!gone) usleep(100); return 0; }
int main(int c, char **v) {
    void *l = dlopen(v[1], RTLD_NOW); if (!l) return puts(dlerror()), 1; seed = atoll(v[2]);
    for (int w = 0; w < 8; w++) work[w] = (Turns *)dlsym(l, names[w]);
    _Atomic long *out = dlsym(l, "out_");
    pthread_t t[64]; long most = 0;
    for (long from = 0; from < 64; from += 8) {
        for (long i = from; i < from + 8; i++) pthread_create(&t[i], 0, one, (void *)i);
        for (long i = from; i < from + 8; i++) pthread_join(t[i], 0);
        if (*out) return printf("%ld pieces are lost when their threads are gone\\n", *out), 1;
    }
    one(0);
    if (*out > 9 * 32 + 1) return printf("one thread keeps %ld pieces\\n", *out), 1;
    uint64_t sum = 0; for (int w = 0; w < 8; w++) for (int i = 0; i < 64; i++) sum = sum * 31 + got[w][i];
    pthread_t last; pthread_create(&last, 0, late, 0); while (!here) usleep(100);
    dlclose(l); gone = 1; pthread_join(last, 0);
    printf("%llu\\n", (unsigned long long)sum);
    return 0;
}
"""
PLANTS = [("60 - __builtin_clzll", "59 - __builtin_clzll"), ("t->many[k] < KEEPS_", "1"), ("next = x->next, free(x);", "next = x->next;"), ("    free(t);\n}", "}"), ("memcpy(q, p, used), free_(p, was);", "memcpy(q, p, used);"),
          ("pieces_can_ = 0, pthread_key_delete(pieces_key_)", "pieces_can_ = 0"), ("if (was <= LARGE_) {", "{"), ("t->first[k] = t->first[k]->next, t->many[k]--", "t->many[k]--"),
          ("if (bytes <= LARGE_) {", "{")]


def built(d, name, folder, *flags):
    """The library with this pieces.h, and the program that uses it."""
    lib = Path(d, name + ".so")
    c = Path(d, "work.c").read_text().replace(str(HERE.parent), str(folder))
    Path(d, name + ".c").write_text(c + "\n__attribute__((visibility(\"default\"))) _Atomic long out_;\n")
    said = sp.run(["clang", "-w", "-O1", "-g", "-fno-strict-aliasing", "-ffp-contract=off", *NO_SLP, *flags, "-include", Path(d, "count.h"), "-I", folder, "-shared", "-fPIC", "-o", lib, Path(d, name + ".c")], capture_output=True, text=True)
    if said.returncode:
        raise SystemExit(said.stderr[:2000])
    sp.run(["clang", "-w", "-O1", *[f for f in flags if "sanitize" in f], "-o", Path(d, name), Path(d, "driver.c")], check=True)
    env = {**os.environ, "ASAN_OPTIONS": "symbolize=0:detect_leaks=0"}      # what `late` keeps is lost when the library goes before it, and only Linux says so
    return lambda seed: sp.run([Path(d, name), lib, str(seed)], capture_output=True, text=True, timeout=600, env=env)


def main():
    seed = next((int(a) for a in sys.argv[1:] if a.isdigit()), 1)
    with tempfile.TemporaryDirectory() as d:
        Path(d, "work.lsr").write_text(program())
        sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", Path(d, "work.lsr"), "-o", Path(d, "work.c")], check=True)
        Path(d, "count.h").write_text(COUNT)
        Path(d, "driver.c").write_text(DRIVER.replace("NAMES", ", ".join(f'"turns{k[0]}"' for k in KINDS)).replace("TURNS", "300"))
        address, thread = ["-fsanitize=address,undefined", "-DKEEP_PIECES"], ["-fsanitize=thread", "-DKEEP_PIECES"]
        want = built(d, "plain", HERE.parent, "-DPLAIN_PIECES")(seed)
        if want.returncode or not want.stdout.strip().isdigit():
            raise SystemExit(f"with a plain malloc: {want.returncode} {want.stdout}{want.stderr[:2000]}")
        if "--plant" not in sys.argv:
            for name, flags in (("shipped", []), ("address", address), ("thread", thread)):
                got = built(d, name, HERE.parent, *flags)(seed)
                if got.returncode or got.stdout != want.stdout or got.stderr:
                    raise SystemExit(f"{name}: {got.returncode} {got.stdout}{got.stderr[:3000]}")
            print("the same answers from 64 threads, and every piece is back")
            return 0
        missed = 0
        for k, (a, b) in enumerate(PLANTS):
            folder = Path(d, f"r{k}")
            folder.mkdir()
            for h in HERE.parent.glob("*.h"):
                (folder / h.name).write_text(h.read_text())
            text = (folder / "pieces.h").read_text()
            assert a in text, f"{a} is gone"
            (folder / "pieces.h").write_text(text.replace(a, b))
            try:
                got = built(d, f"wrong{k}", folder, *address)(seed)
                bad = got.returncode or got.stdout != want.stdout
                why = next((x for x in (got.stdout + got.stderr).splitlines() if "ERROR" in x or "lost" in x or "keeps" in x or "runtime error" in x), f"ends with {got.returncode}")
            except sp.TimeoutExpired:
                bad, why = True, "no end"
            missed += not bad
            print("found " if bad else "MISSED", a.strip(), "->", b.strip() or "nothing", "|", why[:110] if bad else "")
        return missed > 0


if __name__ == "__main__":
    sys.exit(main())
