"""The library's floats against Python's: what `add_number` writes has the digits of `repr`, and `to_f64` reads what `float` reads. Also each power of ten that it takes from its tables.
python3 -B tests/texts.py [SEED] [HOW MANY]"""
import ctypes, math, os, random, re, struct, subprocess as sp, sys, tempfile
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402
SOURCE = """use text
pub fn write_real(x: f64, edit to: u8[]) -> u32:
	var out: u8[+]
	out.add_number(x)
	to[0..<out.len] = out
	return out.len
pub fn write_single(x: f32, edit to: u8[]) -> u32:
	var out: u8[+]
	out.add_number(x)
	to[0..<out.len] = out
	return out.len
pub fn read_real(text: u8[], edit bad: u8) -> f64:
	let x = to_f64(text) else:
		bad = 1
		return 0
	return x
pub fn write_fixed(x: f64, places: u32, edit to: u8[]) -> u32:
	assert places < 20
	var out: u8[+]
	out.add_fixed(x, places)
	to[0..<out.len] = out
	return out.len
pub fn power(k: i32, edit to: u64[2]):
	let t = ten_to(k)
	to = [t.hi, t.lo]
"""


MOST = 180000                                               # it takes some 120,000. With a multiplication for each digit and each power it was up to 1,350,000


def worked():
    """How many instructions this process has taken, if the system counts them."""
    if sys.platform != "darwin":
        return 0
    told = (ctypes.c_uint64 * 64)()
    ctypes.CDLL(None).proc_pid_rusage(os.getpid(), 4, told)
    return told[2 + 29]


def digits(text):
    """The digits of a number as it is written, and where the point is."""
    m = re.fullmatch(r"-?(\d+)(?:\.(\d+))?(?:e([+-]?\d+))?", text)
    if not m:
        return text
    whole, part = m[1], m[2] or ""
    all_ = (whole + part).lstrip("0")
    ten = int(m[3] or 0) - len(part)
    cut = all_.rstrip("0")
    return cut or "0", ten + len(all_) - len(cut) if cut else 0


def nasty(rnd, i):
    """A float near something that is easy to get wrong."""
    kind = i % 8
    if kind == 0:
        return struct.unpack("<d", struct.pack("<Q", rnd.getrandbits(64) & (1 << 63) - 1))[0]
    if kind == 1:
        return math.ldexp(1 + rnd.choice([0, 0, 1, -1, 2]) * 2.0 ** -52, rnd.randrange(-1074, 1024))
    if kind == 2:
        return rnd.randrange(1, 10 ** rnd.randrange(1, 18)) / 10.0 ** rnd.randrange(0, 23)
    if kind == 3:
        return math.nextafter(float(f"1e{rnd.randrange(-323, 309)}"), rnd.choice([0, math.inf])) if hasattr(math, "nextafter") else float(f"{rnd.choice(['1', '9.999999999999999', '1.0000000000000002'])}e{rnd.randrange(-307, 308)}")
    if kind == 4:
        return float(rnd.randrange(1 << rnd.randrange(1, 64)))
    if kind == 5:
        return rnd.randrange(1, 1 << rnd.randrange(1, 53)) * 5e-324
    return float(f"{rnd.randrange(1, 10 ** rnd.randrange(1, 18))}e{rnd.randrange(-340, 300)}")


def written(rnd, x):
    """A text for a float, or for a number just at the middle between two."""
    kind = rnd.randrange(5)
    if x == 0 or math.isinf(x):
        return "0"
    if kind == 0:
        return repr(x)
    if kind == 1:
        return f"{x:.{rnd.randrange(0, 40)}e}"
    b = struct.unpack("<Q", struct.pack("<d", x))[0]
    if b + 1 >= 0x7ff << 52:
        return repr(x)
    y = struct.unpack("<d", struct.pack("<Q", b + 1))[0]
    middle = (Fraction(x) + Fraction(y)) / 2                # its digits end, however many there are
    ten = middle.denominator.bit_length() - 1
    n = str(middle.numerator * 5 ** ten)
    if kind == 3:
        n += "0" * rnd.randrange(900) + "1"
        return f"{n}e{-ten - (len(n) - len(str(middle.numerator * 5 ** ten)))}"
    if kind == 4:
        n = str(int(n) - 1)
    return f"{n[:1]}.{n[1:]}e{-ten + len(n) - 1}" if len(n) > 1 else f"{n}e{-ten}"


FAR = [("0." + "0" * 100002 + "1234e100003", 1.234), ("0." + "0" * 100002 + "12345678901234567890123e100003", 1.2345678901234567), ("1" + "0" * 100005 + "e-100005", 1.0),
       ("12345678901234567890123" + "0" * 100005 + "e-100005", 12345678901234567890123.0), ("1e99999999999999999999", float("inf")), ("1e-99999999999999999999", 0.0),
       ("1e4294967296", float("inf")), ("1e18446744073709551617", float("inf")), ("0e99999999999", 0.0), ("0." + "0" * 400 + "1e401", 1.0)]


def reservation(folder):
    """Observe the first reservation without allocating or copying a giant string."""
    source, c, lib = (Path(folder, "join." + ext) for ext in ("lsr", "c", "dylib"))
    source.write_text("""use text
pub fn combined(a, b, c: u8[]) -> u32:
	var out: u8[+]
	said(edit out, a, b, c)
	return out.len
""")
    sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", source, "-o", c], check=True)
    # End the probe at the first request. In particular, an implementation
    # that skips room() and starts appending would report just a.len.
    text = c.read_text()
    start = text.rindex('#include ')
    pos = text.index('\n', start)
    c.write_text(text[:pos] + """
#include <setjmp.h>
static jmp_buf done;
static u32 request;
#undef FULL
#define FULL(list,n) (request = (n), longjmp(done, 1), 0)
""" + text[pos:] + """
u32 first_request(u32 a, u32 b, u32 c) {
    if (setjmp(done)) return request;
    u8 unused = 0;
    f_combined((S_u8){&unused,a}, (S_u8){&unused,b}, (S_u8){&unused,c});
    abort();
}
""")
    sp.run(["clang", "-w", "-O2", *NO_SLP, "-fPIC", "-shared", c, "-o", lib], check=True)
    test = ctypes.CDLL(str(lib)).first_request
    test.argtypes, test.restype = (ctypes.c_uint32,) * 3, ctypes.c_uint32
    for args in [(0, 0, 0), (2, 3, 5), (0x7ffffffe, 1, 0), (0x7fffffff, 0, 1), (0x60000000,) * 3]:
        n = test(*args)
        if n != min(sum(args), 0x80000000):
            raise AssertionError((args, n))


def main():
    seed, many = int((sys.argv + ["1"])[1]), int((sys.argv + ["", "60000"])[2] or 60000) if len(sys.argv) > 2 else 60000
    rnd, bad = random.Random(seed), []
    with tempfile.TemporaryDirectory() as d:
        reservation(d)
        Path(d, "door.lsr").write_text(SOURCE)
        sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", Path(d, "door.lsr"), "-o", Path(d, "t.dylib")], check=True)
        lib = ctypes.CDLL(str(Path(d, "t.dylib")))
        lib.read_real.restype, lib.write_real.argtypes, lib.write_single.argtypes, lib.write_fixed.argtypes = ctypes.c_double, [ctypes.c_double, ctypes.c_char_p, ctypes.c_uint32], [ctypes.c_float, ctypes.c_char_p, ctypes.c_uint32], [ctypes.c_double, ctypes.c_uint32, ctypes.c_char_p, ctypes.c_uint32]
        room, no, two = ctypes.create_string_buffer(2000), ctypes.c_uint8(), (ctypes.c_uint64 * 2)()
        for k in range(-342, 325):
            lib.power(k, two)
            x = Fraction(10) ** k
            e = x.numerator.bit_length() - x.denominator.bit_length() - 128
            v = x / Fraction(2) ** e
            v, e = (v / 2, e + 1) if v >= 1 << 128 else (v * 2, e - 1) if v < 1 << 127 else (v, e)
            if two[0] << 64 | two[1] != v.numerator // v.denominator:
                bad.append(f"10 to the power of {k}")
        for i in range(many):
            x = nasty(rnd, i)
            if x == 0 or math.isinf(x) or x != x:
                continue
            n = lib.write_real(x, room, len(room))
            got = room.raw[:n].decode()
            if digits(got) != digits(repr(x)):
                bad.append(f"{x!r} is written as {got}")
            for y in x, rnd.randrange(1 << 60) / 2.0 ** rnd.randrange(64), -rnd.randrange(100000) / 1000, (rnd.randrange(1 << 20) * 2 + 1) / 2.0 ** rnd.randrange(1, 21), rnd.randrange(1000) + 1 - 2.0 ** -rnd.randrange(1, 44):
                if abs(y) < 1 << 64:
                    p = rnd.choice([0, 1, 2, 3, 6, 18, 19, rnd.randrange(20)])
                    n = lib.write_fixed(y, p, room, len(room))
                    if room.raw[:n].decode() != f"{y:.{p}f}":
                        bad.append(f"{y!r} with {p} digits is written as {room.raw[:n].decode()}")
            text = written(rnd, x)
            read = lib.read_real(text.encode(), len(text), ctypes.byref(no))
            if no.value or read != float(text):
                bad.append(f"{text[:60]}… is read as {read!r}, and is {float(text)!r}")
                no.value = 0
            try:
                f = struct.unpack("<f", struct.pack("<f", x))[0]
            except OverflowError:
                continue
            if f and not math.isinf(f):
                n = lib.write_single(f, room, len(room))
                got = room.raw[:n].decode()
                n = len(digits(got)[0])
                near = lambda t: struct.unpack("<f", struct.pack("<f", float(t)))[0] if abs(float(t)) < 3.4028235677973366e38 else math.inf
                short = [f"{int(c)}e{e}" for c, e in [f"{f:.{n - 2}e}".replace(".", "").split("e")] for c, e in [(c, int(e) - n + 2)] for c in (int(c) - 1, int(c), int(c) + 1)] if n > 1 else []
                if near(got) != f or any(near(t) == f for t in short):
                    bad.append(f"{f!r} as an f32 is written as {got}")
        for text, want in FAR:                              # so many digits that they make up for an exponent that is far away
            read = lib.read_real(text.encode(), len(text), ctypes.byref(no))
            if no.value or read != want:
                bad.append(f"{text[:9]}… of {len(text)} characters is read as {read!r}, and is {want!r}")
                no.value = 0
        for of in 0.1, 1e-300, 5e-324, 1.7e308:             # and one of 750 digits just at the middle between two floats doesn't take more work than it has to
            x = Fraction(of) + Fraction(math.nextafter(of, 0) if hasattr(math, "nextafter") else of * (1 - 2 ** -53)) if of > 1e-323 else Fraction(of)
            ten = (x / 2).denominator.bit_length() - 1
            text = str((x / 2).numerator * 5 ** ten)
            text = f"{text}{'0' * max(0, 750 - len(text))}1e{-ten - max(0, 750 - len(text)) - 1}".encode()
            was = worked()
            for _ in range(100):
                lib.read_real(text, len(text), ctypes.byref(no))
            if worked() - was > 100 * MOST:
                bad.append(f"{len(text)} digits beside the middle near {of} take {(worked() - was) // 100} instructions, and {MOST} should do")
        for y in 2.0 ** 64, -2.0 ** 64, 1e300:              # there it writes what add_number does
            n = lib.write_fixed(y, 2, room, len(room))
            if float(room.raw[:n].decode()) != y:
                bad.append(f"{y!r} with 2 digits is written as {room.raw[:n].decode()}")
        for text in ("", "-", ".", "e5", "1e", "1e+", "1 ", "0x1", "1.2.3", "--1", "1e5.", "infinity", "+-1"):
            no.value = 0
            lib.read_real(text.encode(), len(text), ctypes.byref(no))
            if not no.value:
                bad.append(f"{text!r} is no number")
    print("\n".join(bad[:20]), f"\n{len(bad)} mistakes" if bad else f"{many} floats, there and back, and 667 powers of ten", sep="")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
