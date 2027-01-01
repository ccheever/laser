"""An array that is longer than a piece can be, up to its last byte, and a header beside names that C has already: python3 -B tests/heap.py"""
import re, subprocess as sp, sys, tempfile
from pathlib import Path

LASER = Path(__file__).resolve().parent.parent / "laser.py"
sys.path.append(str(LASER.parent))
from joins import NO_SLP  # noqa: E402
LONG = """record Heap: b: u8[0x100100000]
record Near: b: u8[0xfffffff8]                      // here the end of 16 bytes is near 0 in 32 bits
record Half: b: u8[0x80000000]
record Words: b: u64[0x80000001]
record Node:
	next, kind: u32
	val: u64

pub fn sum(h: Heap, first: u32) -> u64:
	var r = first
	var all: u64 = 0
	while r != 0:
		read o = h.b[r..+16] as Node
		all +%= o.val
		r = o.next
	return all
pub fn nth(h: Heap, data, i: u32) -> u64: return h.b[data +% i *% 8..+8] as u64
pub fn put(edit h: Heap, r: u32, x: u64):
	edit w = h.b[r..+8] as u64
	w = x
fn add4(shared w: u32) -> u32: return w.add(1)
pub fn step(shared h: Heap, i: u32) -> u32: return add4(shared h.b[i..+4] as u32)          // a larger word than the one that is shared
pub fn look(shared h: Heap, i: u32) -> u32: return (h.b[i..+4] as u32).load()
pub fn one(h: Heap, i: u64) -> u8: return h.b[i]
pub fn piece(h: Heap, i, n: u64) -> u32:
	read p = h.b[i..+n]
	return p.len
pub fn upto(h: Heap, i, j: u64) -> u32:
	read p = h.b[i..<j]
	return p.len
pub fn how_long(h: Heap) -> u64:
	read n = h.b.len
	return n
pub fn all(h: Heap) -> u64:
	var n: u64 = 0
	for x, i in h.b:
		if i & 0xffff == 0 or i >= 0x1000fffff: n += u64(x)
	return n
pub fn n16(h: Near, r: u32) -> u8:
	read o = h.b[r..+16]
	return o[15]
pub fn n8(h: Near, r: u32) -> u64: return h.b[r..+8] as u64
pub fn nn(h: Near, r, n: u32) -> u32:
	read o = h.b[r..+n]
	return o.len
pub fn nu(h: Near, r, n: u32) -> u32:
	read o = h.b[r..<n]
	return o.len
pub fn h1(h: Half, r: u32) -> u8: return h.b[r]
pub fn h8(h: Half, r: u32) -> u64: return h.b[r..+8] as u64
pub fn w1(h: Words, r: u32) -> u64: return h.b[r]
pub fn w2(h: Words, r: u32) -> u64:
	read o = h.b[r..+2]
	return o[1]
pub fn vast(h: Heap, at: u64, i: u64) -> u8:            // so long that it is no piece, but an array
	read xs = h.b[at..+0x80000000]
	return xs[i]
pub fn as_longs(h: Heap, r: u32, i: u32) -> u64:        // what an engine does with a list whose elements begin at `r`
	read xs = h.b[u64(r) & 0xfffff..+0x100000000] as u64[0x20000000]
	return xs[i]
pub fn as_vast(edit h: Heap, at: u64, i: u64, x: u8) -> u64:
	edit xs = h.b[at..+0x100000000] as i8[0x100000000]
	if x != 0: xs[i] = x as i8
	read p = xs[i..+1]
	return xs.len + u64(p[0] as u8)
pub fn all_words(w: Words, i: u64) -> u32:              // all of it, and as other words
	read xs = w.b[0..+0x80000001]
	return u32((xs as u32[0x100000002])[i])
"""
FINE = """step(h, 16) == 0; look(h, 0xfffffffcu) == 0; nth(h, 0xfffffff8u, 0) == 0x77; nth(h, 0xfffffff8u, 2) == 0x55; (put(h, ~0u, 0x1122334455667788ull), h->b[0xffffffffull] == 0x88 && h->b[0x100000006ull] == 0x11)
one(h, 0x1000fffffull) == 9; piece(h, 0x1000fffffull, 1) == 1; piece(h, 0x100100000ull, 0) == 0; piece(h, 0, 0x7fffffff) == 0x7fffffff; upto(h, 0x80000000ull, 0xffffffffull) == 0x7fffffff
how_long(h) == 0x100100000ull; all(h) == 9; sum(h, 0xffffff00u) == 7; n16(n, 0xffffffe8u) == 0; n8(n, 0xfffffff0u) == 0; nn(n, 0xfffffff0u, 8) == 8; nn(n, 0, 0x7fffffff) == 0x7fffffff; nn(n, 0xfffffff8u, 0) == 0
nu(n, 0x7ffffff9u, 0xfffffff8u) == 0x7fffffff; h1(a, 0x7fffffffu) == 0; h8(a, 0x7ffffff8u) == 0; w1(w, 0x80000000u) == 0; w2(w, 0x7fffffffu) == 0
vast(h, 0x80100000ull, 0x7fffffffu) == 9; vast(h, 0x1000fffffull - 0x7fffffff, 0x7fffffff) == 9; vast(h, 0, 0x7fffffff) == 0; as_longs(h, 0xfff00008u, 0) == 0x55; as_longs(h, 0, 0x1fffffffu) == 0x77; as_longs(h, 0xfffffu, 0x1fffffffu) == 0
as_vast(h, 0x100000, 0xffffffffull, 0) == 0x100000009ull; (as_vast(h, 0x100000, 0xffffffffull, 200) == 0x1000000c8ull && h->b[0x1000fffffull] == 200); as_vast(h, 0, 0xffffffffull, 0) == 0x100000000ull; all_words(w, 0x100000001ull) == 0"""
STOPS = """step(h, 15); step(h, 1); look(h, 0xffffffffu); look(h, 2); one(h, 0x100100000ull); one(h, ~0ull); one(h, 1ull << 63); piece(h, 0x100100000ull, 1); piece(h, ~0ull - 7, 16); piece(h, 8, ~0ull - 7); piece(h, 0, 0x80000000ull); piece(h, 0, 0x100000001ull)
upto(h, 0, 0x80000000ull); upto(h, 5, 4); upto(h, 0, 0x100100001ull); upto(h, ~0ull, ~0ull); n16(n, 0xffffffe9u); n16(n, 0xfffffff0u); n16(n, ~0u); n8(n, 0xfffffff1u); n8(n, 0xfffffff8u); n8(n, ~0u); nn(n, 0xfffffff0u, 16)
nn(n, 0, 0xfffffff8u); nn(n, 0, 0x80000000u); nn(n, 0xfffffff9u, 0); nu(n, 0, 0xfffffff8u); nu(n, 9, 8); nu(n, 0xfffffff8u, 0xfffffff9u); h1(a, 0x80000000u); h8(a, 0x7ffffff9u); h8(a, 0xfffffffcu)
w1(w, 0x80000001u); w1(w, ~0u); w2(w, 0x80000000u); w2(w, ~0u)
vast(h, 0x80100001ull, 0); vast(h, ~0ull, 0); vast(h, 1ull << 63, 0); vast(h, 0, 0x80000000ull); vast(h, 0, ~0ull); as_longs(h, 0, 0x20000000u); as_longs(h, 0, ~0u); as_vast(h, 0x100001, 0, 0); as_vast(h, 0, 0x100000000ull, 1); as_vast(h, ~0ull - 7, 8, 1)
all_words(w, 0x100000002ull)"""
MAIN = """#include "a.h"
#include <signal.h>
#include <stdio.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>
static void *room(size_t n) {                           /* nobody may touch what lies in front of it and behind it */
  size_t page = getpagesize(), all = (n + page - 1) / page * page; char *m = mmap(0, all + 2 * page, PROT_NONE, MAP_PRIVATE | MAP_ANON | MAP_NORESERVE, -1, 0);
  if (m == MAP_FAILED || mprotect(m + page, all, PROT_READ | PROT_WRITE)) _exit(9);
  return m + page + (all - n) / 8 * 8; }
#define TRY(what, end) do { fflush(0); pid_t p = fork(); if (!p) { if (!freopen("/dev/null", "w", stderr)) _exit(8); _exit(what); } int st; waitpid(p, &st, 0); if (!(end)) puts(#what), bad = 1; } while (0)
int main(void) { int bad = 0; Heap *h = room(sizeof *h); Near *n = room(sizeof *n); Half *a = room(sizeof *a); Words *w = room(sizeof *w);
  *(uint64_t *)(h->b + 0xfffffff8ull) = 0x77; *(uint64_t *)(h->b + 8) = 0x55; h->b[0x1000fffffull] = 9; *(uint64_t *)(h->b + 0xffffff00ull) = 0x100; *(uint64_t *)(h->b + 0xffffff08ull) = 3; *(uint64_t *)(h->b + 0x108) = 4;
%s
  return bad; }
"""
SHORT = "record Heap: b: u8[0x100100000]\nfn f(edit h: Heap) -> u32:\n\t%s\n\treturn 0\npub fn g(edit h: Heap) -> u32: return f(edit h)\nfn len(x: u8[]) -> u32: return x.len\n"
WRONG = {"let n = len(h.b[0..+0x80000000])": "as a whole", "read x = h.b[1..+0x100100001]": "has no 4296015873 elements", "read x = h.b[1..+0x80000000] as u64[0x10000001]": "has 2147483656", "let x = h.b[1..+0x80000000]": "of the stack", "for edit x in h.b by 16: x[0] = 5": "as a whole", "for edit x, i in h.b at once: x = 5": "as a whole", "h.b = \"abc\"": "as a whole", "h = Heap()": "can only be lent", "let g = Heap()": "of the stack", "h.b = h.b": "as a whole", "return u32(hash(h, 1) & 1)": "can only be lent", "assert h == h": "w.lsr:3: Heap holds", "read p = h.b[0..<h.b.len]\n\tlet n: u32 = h.b.len": "wanted u32, found u64", "let c = h.b[0x100100000]": "has no element", "return len(h.b)": "as a whole", "assert h.b == h.b": "as a whole", "var c = h": "4097 MB of the stack"}
# An element of this has a number that a proof doesn't tell from others. The asserts of `no` are false in some run, and those of `yes` never are.
PROOF = """record Heap:
	b: u8[0x100100000]
	n: u32
record Node: next, kind: u32
fn put(edit h: Heap, r: u32, x: u8): h.b[r] = x
fn put8(edit h: Heap, r: u32, x: u64):
	edit w = h.b[r..+8] as u64
	w = x
fn get(h: Heap, r: u32) -> u8: return h.b[r]
fn sum4(p: u8[]) -> u32: return u32(p[0]) + u32(p[1]) if p.len > 1 else 0
fn no0(edit h: Heap, r, q: u32, x, y: u8):                // 0 and 2^32 are two
	h.b[0] = 1
	h.b[0x100000000] = 2
	assert h.b[0] == 2
fn no1(edit h: Heap, r, q: u32, x, y: u8):                // and the other way
	h.b[0x100000000] = 2
	h.b[0] = 1
	assert h.b[0x100000000] == 1
fn no2(edit h: Heap, r, q: u32, x, y: u8):                // a write elsewhere is seen
	let was = h.b[q]
	h.b[r] = x
	assert h.b[q] == was
fn no3(edit h: Heap, r, q: u32, x, y: u8):                // through a call
	let was = get(h, q)
	put(edit h, r, x)
	assert get(h, q) == was
fn no4(edit h: Heap, r, q: u32, x, y: u8):                // the same function twice, a write between
	let a = get(h, q)
	h.b[r] = x
	let b = get(h, q)
	assert a == b
fn no5(edit h: Heap, r, q: u32, x, y: u8):                // a name for the element, written over
	read e = h.b[q]
	let was = e
	h.b[r] = x
	assert e == was
fn no6(edit h: Heap, r, q: u32, x, y: u8):                // a name for a piece, written over
	read p = h.b[q..+4]
	let was = p[1]
	h.b[r] = x
	assert p[1] == was
fn no7(edit h: Heap, r, q: u32, x, y: u8):                // a name for a record, written over
	read o = h.b[q..+8] as Node
	let was = o.next
	put8(edit h, r, 77)
	assert o.next == was
fn no8(edit h: Heap, r, q: u32, x, y: u8):                // written through a piece, read through the element
	let was = h.b[q]
	if true:
		edit p = h.b[q..+4]
		p[0] = x
	assert h.b[q] == was
fn no9(edit h: Heap, r, q: u32, x, y: u8):                // written through a record
	let was = h.b[q]
	if true:
		edit o = h.b[q..+8] as Node
		o.next = 5
	assert h.b[q] == was
fn no10(edit h: Heap, r, q: u32, x, y: u8):                // two pieces alike
	read p = h.b[q..+4]
	read s = h.b[r..+4]
	assert p[0] == s[0]
fn no11(edit h: Heap, r, q: u32, x, y: u8):                // in a loop
	let was = h.b[q]
	for i in 0..<r: h.b[i] = x
	assert h.b[q] == was
fn no12(edit h: Heap, r, q: u32, x, y: u8):                // in a while
	var i = r
	while i > 3:
		i -= 1
		h.b[i] = x
	assert h.b[7] == x
fn no13(edit h: Heap, r, q: u32, x, y: u8):                // zeros, then a write
	clear(edit h)
	h.b[r] = x
	assert h.b[q] == 0
fn no14(edit h: Heap, r, q: u32, x, y: u8):                // zeros in a piece
	clear(edit h.b[q..+4])
	assert h.b[r] == 0
fn no15(edit h: Heap, r, q: u32, x, y: u8):                // a sum over a piece
	let was = sum4(h.b[q..+4])
	h.b[r] = x
	assert sum4(h.b[q..+4]) == was
fn no16(edit h: Heap, r, q: u32, x, y: u8):                // the assert stops at one place
	h.b[r] = x
	assert h.b[r] != 200
fn no17(edit h: Heap, r, q: u32, x, y: u8):                // never over the end
	assert h.b[u64(r) + 0x100000 + 1] == 0
fn no18(edit h: Heap, r, q: u32, x, y: u8):                // behind the end
	let i = u64(r) + 0x100000
	assert h.b[i] < 255
fn no19(edit h: Heap, r, q: u32, x, y: u8):                // written by lanes
	let was = h.b[q]
	h.b[r..+16] = u8x16(7)
	assert h.b[q] == was
fn no20(edit h: Heap, r, q: u32, x, y: u8):                // swapped
	let a = h.b[q]
	h.b[q] = h.b[r]
	h.b[r] = a
	assert h.b[q] == a
fn no21(edit h: Heap, r, q: u32, x, y: u8):                // add in place
	let a = h.b[q]
	h.b[r] +%= 1
	assert h.b[q] == a
fn no22(edit h: Heap, r, q: u32, x, y: u8):                // written through a piece so long that it is an array
	let was = h.b[q]
	if true:
		edit xs = h.b[0x1000..+0x100000000]
		xs[r] = x
	assert h.b[q] == was
fn no23(edit h: Heap, r, q: u32, x, y: u8):                // read through it, written beside it
	read xs = h.b[q & 0xfffff..+0x100000000] as u64[0x20000000]
	let was = xs[7]
	h.b[r] = x
	assert xs[7] == was
fn no24(edit h: Heap, r, q: u32, x, y: u8):                // a name for one of its elements
	edit xs = h.b[q & 0xfffff..+0x100000000] as u64[0x20000000]
	read e = xs[9]
	let was = e
	put8(edit h, r, 77)
	assert e == was
fn no25(edit h: Heap, r, q: u32, x, y: u8):                // it begins too far back
	read xs = h.b[q..+0x100000000]
	assert xs.len == 0x100000000
fn yes7(edit h: Heap, r, q: u32, x, y: u8):               // it is there, and so are its elements
	read xs = h.b[q & 0xfffff..+0x100000000] as u64[0x20000000]
	assert xs.len == 0x20000000 and xs[r >> 3] <= ~0
fn yes6(edit h: Heap, r, q: u32, x, y: u8):               // names for lengths, which lie nowhere
	read n = h.b.len
	let few: u8[5] = [x, y, 1, 2, 3]
	read m = few.len
	assert n == 0x100100000 and m == 5
fn yes0(edit h: Heap, r, q: u32, x, y: u8):                // the piece that is written has it
	edit w = h.b[q..+8] as Node
	w.kind = 3
	assert w.kind == 3
fn yes1(edit h: Heap, r, q: u32, x, y: u8):                // what isn't in it stays
	h.n = 5
	h.b[r] = x
	assert h.n == 5
fn yes2(edit h: Heap, r, q: u32, x, y: u8):                // all is zero
	clear(edit h)
	assert h.b[q] == 0
fn yes3(edit h: Heap, r, q: u32, x, y: u8):                // nobody wrote
	let a = get(h, q)
	assert a <= 255
fn yes4(edit h: Heap, r, q: u32, x, y: u8):                // inside
	read p = h.b[q +% r *% 16..+16]
	assert p.len == 16
fn yes5(edit h: Heap, r, q: u32, x, y: u8):                // to the last byte
	h.b[u64(r) + 0xfffff] = x
	h.b[u64(r)..+0x100001][0x100000] = y
pub fn all(edit h: Heap, r, q: u32, x, y: u8):
	no0(edit h, r, q, x, y)
	no1(edit h, r, q, x, y)
	no2(edit h, r, q, x, y)
	no3(edit h, r, q, x, y)
	no4(edit h, r, q, x, y)
	no5(edit h, r, q, x, y)
	no6(edit h, r, q, x, y)
	no7(edit h, r, q, x, y)
	no8(edit h, r, q, x, y)
	no9(edit h, r, q, x, y)
	no10(edit h, r, q, x, y)
	no11(edit h, r, q, x, y)
	no12(edit h, r, q, x, y)
	no13(edit h, r, q, x, y)
	no14(edit h, r, q, x, y)
	no15(edit h, r, q, x, y)
	no16(edit h, r, q, x, y)
	no17(edit h, r, q, x, y)
	no18(edit h, r, q, x, y)
	no19(edit h, r, q, x, y)
	no20(edit h, r, q, x, y)
	no21(edit h, r, q, x, y)
	yes0(edit h, r, q, x, y)
	yes1(edit h, r, q, x, y)
	yes2(edit h, r, q, x, y)
	yes3(edit h, r, q, x, y)
	yes4(edit h, r, q, x, y)
	yes5(edit h, r, q, x, y)
	yes6(edit h, r, q, x, y)
"""
MANY = """record Heap: b: u8[0x100100000]
record Big: b: u64[0x80000000]
sum Fault: Full = 1
pub fn inside(h: Heap, edit out: u8[], xs: u32[]):          // many turns at once
	for i in 0..<out.len: out[i] = 1 if xs[i] < h.b.len else 0
pub fn behind(h: Heap, edit out: u64[], xs: u32[]):
	for i in 0..<out.len: out[i] = h.b.len - xs[i]
fn some(n: u32) -> u32 or Fault:
	var xs: Big[+]
	let _ = xs.room(n) else: return Fault.Full
	return xs.len
pub fn asked(n: u32) -> bool: return fine(some(n))
fn words(n: u32) -> u32 or Fault:
	var xs: u64[+]
	let _ = xs.room(n) else: return Fault.Full
	return xs.len
pub fn worded(n: u32) -> bool: return fine(words(n))
"""
ASKED = """#include "a.h"
#include <sys/mman.h>
int main(void) {
    enum { N = 200 }; static uint32_t xs[N]; static uint8_t out[N]; static uint64_t far[N]; const uint32_t at[] = {5, 0xfffff, 0x100000, 0xfffffff0};
    Heap *h = mmap(0, sizeof *h, PROT_READ, MAP_PRIVATE | MAP_ANON | MAP_NORESERVE, -1, 0);
    for (int k = 0; k < 4; k++) {
        for (int i = 0; i < N; i++) xs[i] = at[k];
        inside(h, out, N, xs, N), behind(h, far, N, xs, N);
        for (int i = 0; i < N; i++) if (out[i] != 1 || far[i] != 0x100100000 - at[k]) return 2 + k;
    }
    return !worded(1000) || asked(0x3fffffff) || asked(0x40000000) || asked(0x7fffffff);       // 2 ** 64 bytes are none in 64 bits
}
"""
NARROW = """const e = (await WebAssembly.instantiate(require("fs").readFileSync("n.wasm"))).instance.exports
if (String([1, 1000, 0x1fffffff, 0x20000000, 0x20000001].map(e.worded)) != "1,1,0,0,0") throw "2 ** 32 bytes are none in 32 bits"
"""
NAMES = """record Kind: what: u32
record Pair:
	a: Kind
	b: Kind[3]
sum Way: up, down
const KIND0 = 64
const DEEP: u64 = 0x800000000
fn deeper(x: u64) -> u64: return x + DEEP
pub fn deep(x: u32) -> u64: return deeper(u64(x))
pub fn first(kinds: Kind[], p: Pair, w: Way) -> u32: return kinds[0].what +% p.b[2].what +% KIND0
"""
BESIDE = """struct Kind { int what; }; typedef struct Kind Kind; enum { KIND0 = 3 }; typedef int Way, Pair;
#include "a.h"
int main(void) { S_Kind k[1] = {{5}}; S_Pair p = {.b[2] = {1}}; return first(k, 1, &p, S_Way_up) != 6 + S_KIND0 || deep(1) != S_DEEP + 1; }
"""


def laser(d, *how):
    done = sp.run([sys.executable, "-B", LASER, *how], cwd=d, capture_output=True, text=True, stdin=sp.DEVNULL)
    return done.returncode, (done.stdout + done.stderr).strip()


def built(d, text, main, flags, *names):
    """What such a program says that has this library and this C in it."""
    Path(d, "a.lsr").write_text(text), Path(d, "main.c").write_text(main)
    for how in ("a.c",), ("a.h", *names):
        code, said = laser(d, "build", "a.lsr", "-o", *how)
        if code or said:
            return said or f"build ends with {code}"
    done = sp.run(["clang", "-w", "-fno-strict-aliasing", *NO_SLP, *flags, "main.c", "a.c", "-o", "a"], cwd=d, capture_output=True, text=True)
    done = done if done.returncode else sp.run(["./a"], cwd=d, capture_output=True, text=True)
    return done.stdout + done.stderr or (f"it ends with {done.returncode}" if done.returncode else "")


def main():
    bad, lines = [], lambda x: [y.strip() for z in x.split("\n") for y in z.split("; ")]
    tries = [f"  TRY(!({x}), WIFEXITED(st) && !WEXITSTATUS(st));" for x in lines(FINE)] + [f"  TRY(({x}, 0), WIFSIGNALED(st) && WTERMSIG(st) == SIGABRT);" for x in lines(STOPS)]
    with tempfile.TemporaryDirectory() as d:
        for flags in ["-O0"], ["-O3"], ["-O1", "-fsanitize=undefined", "-fno-sanitize-recover=all"]:
            bad += [f"{' '.join(flags)}: {said}" for said in [built(d, LONG, MAIN % "\n".join(tries), flags)] if said]
        Path(d, "p.lsr").write_text(PROOF)
        code, said = laser(d, "stops", "p.lsr")
        may, are = set(re.findall(r"^p\.lsr:\d+ (\w+): \d+ of \d+ checks? may fail", said, re.M)), set(re.findall(r"^fn (no\d+)", PROOF, re.M))
        bad += [f"proofs: {' '.join(sorted(are ^ may))} came out wrong: {said[-300:]}"] * (may != are)
        for one, why in WRONG.items():
            Path(d, "w.lsr").write_text(SHORT % one)
            code, said = laser(d, "build", "w.lsr", "-o", "w.c")
            bad += [f"{one!r} should say {why!r}: {said[:200]}"] * (not code or why not in said)
        Path(d, "w.lsr").write_text("record R: a: u64[0x7fffffff]\nrecord H: b: R[0x7fffffff]\npub fn f(h: H) -> u64: return h.b[0].a[1]\n")
        bad += ["a record of 2 ** 65 bytes is taken"] * ("TB" not in laser(d, "build", "w.lsr", "-o", "w.c")[1])
        Path(d, "w.lsr").write_text("sum V:\n\tA(n: u64)\n\tB\npub fn g(edit h: u8[0xffffffffff][0x7fffffff], i: u64) -> u8: return h[i][i]\nrecord R: v: V[0xffffffffff][0x400000]\nfn f(edit h: R, i: u64): h.v[i % 0x400000][i] = V.B\npub fn k(edit h: R): f(edit h, 1)\n")
        Path(d, "v.lsr").write_text("record V: n: u64\nconst NONE: V = V(n: 5)\nrecord Heap: b: u8[0x100100000]\nfn at(h: Heap, r: u32) -> V: return V(n: h.b[r..+8] as u64)\npub fn f(h: Heap, r: u32) -> bool: return at(h, r) == NONE\n")
        bad += [f"a constant in front of the long array counts as long: {said}" for _, said in [laser(d, "build", "v.lsr", "-o", "v.c")] if said]
        Path(d, "x.lsr").write_text("const BIG: u8[0x100100000] = \"hello\"\npub fn f(i: u32) -> u8: return BIG[i]\n")
        bad += ["a table of 4 GB is taken"] * (not laser(d, "build", "x.lsr", "-o", "x.c")[0])
        Path(d, "x.lsr").write_text("record Words: b: u64[0x20000008]\npub fn f(edit h: Words, g: Words): h = g\n")
        bad += ["an array of 4 GB is copied"] * ("Words holds an array with more than 4,000,000,000 bytes, so it can only be lent" not in laser(d, "build", "x.lsr", "-o", "x.c")[1])
        for how in "h = Words()", "h = g":                  # no array is long here, but Clang would clear only what is over 4 GB
            Path(d, "x.lsr").write_text(f"record Words:\n\ta: u64[0x10000008]\n\tb: u64[0x10000008]\npub fn f(edit h: Words, g: Words): {how}\npub fn same(h, g: Words) -> bool: return h == g\n")
            bad += [f"{how} is taken with 4 GB"] * ("Words has 4 GB" not in laser(d, "build", "x.lsr", "-o", "x.c")[1])
        bad += ["arrays of too many bytes are taken"] * (laser(d, "build", "w.lsr", "-o", "w.c")[1].count("TB") < 2)
        bad += [f"{how}: {said}" for how in ("-O0", "-O3") for said in [built(d, MANY, ASKED, [how])] if said]
        Path(d, "n.lsr").write_text("sum Fault" + MANY.split("sum Fault")[1].split("pub fn inside")[0] + "fn words" + MANY.split("fn words")[1])
        code, said = laser(d, "build", "n.lsr", "-o", "n.wasm", "--target", "wasm32")
        ran = sp.run(["node", "-e", f"(async () => {{ {NARROW} }})().catch(x => {{ console.log(x); process.exit(1) }})"], cwd=d, capture_output=True, text=True, stdin=sp.DEVNULL)
        bad += [f"wasm32: {said}{ran.stdout}{ran.stderr}"] * bool(code or ran.returncode)
        bad += [f"names: {said}" for said in [built(d, NAMES, BESIDE, ["-O1"], "--names", "S_")] if said]
        bad += ["the same names twice are taken"] * (not built(d, NAMES, BESIDE.replace("S_", ""), ["-O1"]))
        wrote = []
        for ways in [["a.c", "-o", "a.h", "--names", "S_"]], [["a.c"], ["a.h", "--names", "S_"]]:
            for x in "a.c", "a.h":
                Path(d, x).unlink(missing_ok=True)
            for y in ways:
                laser(d, "build", "a.lsr", "-o", *y)
            wrote.append([Path(d, x).read_bytes() if Path(d, x).exists() else b"" for x in ("a.c", "a.h")])
        bad += ["`-o a.c -o a.h --names S_` is not what two commands write"] * (wrote[0] != wrote[1] or not wrote[0][0] or b"S_" not in wrote[0][1])
        bad += [f"--names {how} is taken" for how in (["a.c", "--names", "S_"], ["a.h", "--names", "9"], ["a.rs", "--names", "S_"]) if not laser(d, "build", "a.lsr", "-o", *how)[0]]
    print("\n".join(bad) or f"{len(tries)} places at the edges of long arrays, {len(WRONG) + 1} programs that ask for too much, lists of too many bytes, {len(are)} asserts that no proof may show, and a header beside C that has its names")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
