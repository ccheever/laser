"""Nobody goes below a stack that is too small, however large an array is, and whether or not anybody touches it: python3 -B tests/stacks.py"""
import ctypes
import os
import re
import subprocess as sp
import sys
import tempfile
import threading
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from joins import NO_SLP
LLVM = "/opt/homebrew/opt/llvm@22/bin"
TEXT = """
fn over(edit to: u8[], from: u8[], i: u32) -> u8:
	ships
	to[i] = 99
	return from[0]
pub fn far(k: u32, x: u8) -> u8:
	var b: u8[1048576] = unset
	b[k] = x
	return b[k]
fn down(n: u32, k: u32) -> u32:                             // an array of 100 bytes in each call, and somewhere one that begins below the stack
	var b: u8[100] = unset
	b[k] = u8(n % 200)
	if n == 0: return 0
	let more = down(n - 1, k)
	return more +% u32(b[k])
fn none(n: u32, edit out: u32) -> u32:                      // nobody touches this one
	var b: u8[1000000] = unset
	out +%= 1
	if n == 0: return 0
	let k = none(n - 1, edit out)
	if out == 0xffffffff: return u32(b[k % 10])
	return k + 1
"""
MORE = """pub fn sums(n, k: u32) -> u32: return down(n, k)
pub fn untouched(n: u32) -> u32:
	var out: u32 = 0
	return none(n, edit out)
fn half(k: u32) -> u32:
	var b: u8[6000000] = unset
	b[k] = 9
	return u32(b[k])
pub fn both(k: u32) -> u32:                                 // each of them would have room
	var b: u8[6000000] = unset
	b[k] = 1
	return half(k) + u32(b[k]) if k > 9 else u32(b[k])
fn inner(others: u8[], k: u32) -> u8:                       // the two are the same element, so this has to stop in any case
	var b: u8[6000000] = unset
	let at = 5900000 +% (k & 15)
	read one = b[at..+1] if k > 0 else others[0..+1]
	return over(edit b[1..<6000000], one, at - 1)
pub fn meets(others: u8[], k: u32) -> u8:
	var b: u8[6000000] = unset
	b[k] = 1
	return inner(others, k) +% b[k]
pub fn back(n: u32) -> u32:                                 // this comes back to itself, and has ended when `both` begins
	if n < 2: return n
	return back(n - 1) ^ back(n / 2)
pub fn after(n: u32) -> u32: return back(n) + both(n)
"""
HOST = """pub fn total(xs: u32[]) -> u32:                      // whoever calls a module without JavaScript has asked for the pages in which `xs` lies
	var own: u32[+] = []
	own.add_many(50000, 7)
	var n: u32 = 0
	for x in xs: n +%= x
	return n +% own[3]
pub fn many(xs: u32[], edit out: u32[2], n: u32):
	var own: u32[+] = []
	var other: u64[+] = []
	for i in 0..<n:
		own.add(i)
		if i % 3 == 0: other.add(u64(i) * 5)
	var a: u32 = 0
	for x in own: a +%= x
	var b: u64 = 0
	for x in other: b +%= x
	for x in xs: a +%= x
	out[0] = a
	out[1] = u32(b & 0xffffffff)
pub fn meet(edit a: u32[], b: u32[]) -> u32:
	a[0] = 7
	return b[0]
pub fn takes(n: u32) -> u32:
	var own: u8[+]
	own.add_many(n, 7) else: return 0
	return own.len
"""
PAGES = """const e = new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('host.wasm')), {}).exports, mem = e.memory, all = []
const place = (n, x) => { const at = mem.grow(Math.ceil(n / 16384)) * 65536; new Uint32Array(mem.buffer, at, n).fill(x); all.push([at, n, x]); return at }
const kept = () => all.every(([at, n, x]) => new Uint32Array(mem.buffer, at, n).every((y) => y === x))
let bad = ''
const one = place(4, 2), said = e.total(one, 4) >>> 0
if (said !== 15 || !kept()) bad += `total gives ${said}, and ${kept() ? 'leaves' : 'writes over'} what isn't its own\\n`
const out = place(2, 0)
all.pop()
for (let round = 0; round < 40 && !bad; round++) {
  const n = 1 + round * 7919 % 3000, k = round * 104729 % 200000
  e.many(place(n, round + 1), n, out, k)
  let a = n * (round + 1), b = 0
  for (let i = 0; i < k; i++) { a = a + i >>> 0; if (i % 3 === 0) b = b + i * 5 >>> 0 }
  const [x, y] = new Uint32Array(mem.buffer, out, 2)
  if (x !== a || y !== b || !kept()) bad += `round ${round}: ${x} and ${y}, and not ${a} and ${b}, and ${kept() ? 'leaves' : 'writes over'} what isn't its own\\n`
}
const last = () => new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync('host.wasm')), {}).exports, up = (e, to) => e.memory.grow(to - e.memory.buffer.byteLength / 65536)
const far = last(), stops = (f) => { try { f(); return false } catch { return true } }
up(far, 52429)                                              // a quarter more is exactly 4 GB, and what ends there ends at 0
if (far.takes(100000) !== 100000 || far.memory.buffer.byteLength > 0xffff0000) bad += 'a list took the last page\\n'
const all_ = last()
up(all_, 65536)
if (!stops(() => all_.meet(-16, 4, -16, 4)) || !stops(() => all_.meet(-16, 4, -4, 1)) || stops(() => all_.meet(-16, 2, -8, 2))) bad += 'at the very end two that meet are not told from two that do not\\n'
console.log(bad || 'right')
"""
HUGE = """fn put(edit to: u8[], k: u32, x: u8) -> u8:
	if k < to.len: to[k] = x
	return to[0]
pub fn huge(k: u32) -> u8:
	var s: u8 = 0
""" + "".join(f"\tvar b{i}: u8[67108864] = unset\n\ts +%= put(edit b{i}, k, {i})\n" for i in range(64)) + "\treturn s\n"      # exactly 4 GB
SAYS = """import * as S from './out/deep.mjs'
const say = (f) => { try { return String(f()) } catch (e) { return e.message } }
const sum = (n) => { let s = 0; for (let i = 1; i <= n; i++) s += i % 200; return s }
console.log([say(() => S.untouched(5)), say(() => S.untouched(5000)), say(() => S.both(5)), say(() => S.both(5999999)), say(() => S.meets(new Uint8Array(2), 3)), say(() => S.both(9))].join('|'))
console.log([say(() => S.both(5999999)), say(() => S.back(9)), say(() => S.both(5999999)), say(() => S.after(9)), say(() => S.after(12)), say(() => S.both(5999999))].join('|'))
console.log([say(() => S.back(3000000)), say(() => S.both(5999999))].join('|'))
let right = 0, ended = 0, other = 0
for (const k of [0, 50, 99]) for (let n = 1; n < 300000; n = n * 3 + k) { const got = say(() => S.sums(n, k)); if (got === String(sum(n))) right++; else if (/^stopped: (does not end, |sums .* called last, and it may be over by now: )deep.lsr:14$/.test(got)) ended++; else other++, console.log(n, k, got) }
console.log(right > 0 && ended > 0 && !other)
"""
KEEPS = "and what it calls keep more than the 8 MB that the stack has"


def build(*how, cwd, path=None):
    env = {**os.environ, "PATH": f"{path}:{os.environ['PATH']}"} if path else None
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", *how], cwd=cwd, env=env, capture_output=True, text=True)
    return (done.stdout + done.stderr) * bool(done.returncode)


def in_a_thread(lib, size):
    """What it says in a thread with so much stack."""
    f, got = ctypes.CDLL(lib).far, []
    f.restype = ctypes.c_uint8
    threading.stack_size(size)
    t = threading.Thread(target=lambda: got.append(f(0, ctypes.c_uint8(7))))
    t.start()
    t.join()
    print(*got)


def main():
    bad = ""
    with tempfile.TemporaryDirectory() as d:
        Path(d, "deep.lsr").write_text(TEXT + MORE)
        Path(d, "says.mjs").write_text(SAYS)
        said = build("deep.lsr", "--wasm", "out", cwd=d)
        if "needs a clang" in said:
            print("no Clang for WebAssembly")
        else:
            for host in "node", "bun":
                try:
                    done = sp.run([host, "says.mjs"], cwd=d, capture_output=True, text=True, timeout=300)
                except FileNotFoundError:
                    continue
                last = "Of all that comes back to itself, this was called last, and it may be over by now: deep.lsr"      # only what is known for sure: with `after`, `back` has ended
                want = (f"5|stopped: untouched {KEEPS}. {last}:20|1|stopped: both {KEEPS}|stopped: meets {KEEPS}|1\nstopped: both {KEEPS}|1|stopped: both {KEEPS}|2|stopped: after {KEEPS}. {last}:46|stopped: both {KEEPS}\n"
                        f"stopped: does not end, deep.lsr:46|stopped: both {KEEPS}\ntrue\n")
                bad += "" if done.stdout == want else f"{host} says\n{said}{done.stdout}{done.stderr[-600:]}and it should say\n{want}"
            Path(d, "host.lsr").write_text(HOST)
            for how in [], ["--whole"]:
                said = build("host.lsr", "--target", "wasm32", "-o", "host.wasm", *how, cwd=d) or sp.run(["node", "-e", PAGES], cwd=d, capture_output=True, text=True).stdout
                bad += "" if said == "right\n" else f"with pages of somebody else: {said}"
            Path(d, "huge.lsr").write_text(HUGE)
            for way in ("--wasm", "out"), ("--target", "wasm32", "-o", "huge.wasm"), ("--target", "wasm32", "--flags=-O3 -w", "-o", "huge.wasm"):
                said = build("huge.lsr", *way, cwd=d)
                bad += "" if re.search(r"`huge` keeps 4,294,9\d\d,\d{3} bytes on the stack, and that of a module has 8,388,608", said) else f"{way}: a function that keeps 4 GB: {said[-300:] or 'nobody minds'}\n"
        Path(d, "far.lsr").write_text(TEXT)
        Path(d, "huge.lsr").write_text(HUGE)
        for path in None, *[LLVM] * Path(LLVM, "clang").exists():
            for way in ("-o", "huge.dylib"), ("--target", "arm64-linux", "-o", "huge.o"), ("--target", "x86_64-linux", "-o", "huge.o"):
                said = build("huge.lsr", *way, cwd=d, path=path)
                bad += "" if re.search(r"`huge` keeps 4,294,9\d\d,\d{3} bytes on the stack, and no function may keep more than 1,073,741,824", said) else f"{path or 'PATH'} {way}: a function that keeps 4 GB: {said[-300:] or 'nobody minds'}\n"
            build("huge.lsr", "-o", "huge.c", cwd=d)
            said = sp.run([Path(path, "clang") if path else "clang", "-O3", *NO_SLP, "-c", "huge.c", "-o", "huge.o"], cwd=d, capture_output=True, text=True).stderr
            bad += "" if "exceeds limit (4294967295)" in said else f"with the Clang in {path or 'PATH'}, others may compile a function that keeps 4 GB: {said[-300:]}\n"
            bad += build("far.lsr", "-o", "far.dylib", cwd=d, path=path)
            ends = [sp.run([sys.executable, "-B", __file__, Path(d, "far.dylib"), str(size)], capture_output=True, text=True) for size in (1 << 18, 1 << 22)]
            if ends[0].returncode >= 0 or ends[1].stdout != "7\n":
                bad += f"with the Clang in {path or 'PATH'}, 1 MB on a stack of 256 KB ends with {ends[0].returncode} and says {ends[0].stdout}, and on one of 4 MB it says {ends[1].stdout}\n"
        for target, touch in ("x86_64-linux", (b"\x48\xc7\x04\x24\0\0\0\0", b"\x48\x83\x0c\x24\0")), ("arm64-linux", (b"\xff\x03\x00\xf9", b"\xff\x03\x40\xf9")):
            bad += build("far.lsr", "--target", target, "-o", "far.o", cwd=d)
            if not any(x in Path(d, "far.o").read_bytes() for x in touch):
                bad += f"for {target}, a function with 1 MB on the stack doesn't touch its pages one by one\n"
    print(bad or "nobody goes below a stack that is too small")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(in_a_thread(sys.argv[1], int(sys.argv[2])) if sys.argv[1:] else main())
