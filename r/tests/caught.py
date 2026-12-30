"""Programs that were compiled wrongly once, each found by somebody who looked for that. python3 -B tests/caught.py [NAME …]

tests/caught has them. Each is built as it stands, once more without its blocks, and as C that somebody else compiles, and all three have to do the same. Whether a block ships doesn't matter here: that it is refused is one way to be right."""
import ctypes
import os
import re
import resource
import struct
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER = HERE.parent / "laser.py"
u8, u16, u32, u64 = ctypes.c_uint8, ctypes.c_uint16, ctypes.c_uint32, ctypes.c_uint64


def b(*xs):
    return (u8 * len(xs))(*xs), u32(len(xs))


def reals(kind, *xs):
    return (kind * len(xs))(*xs), u32(len(xs))


def whole(*xs):
    return (ctypes.c_int32 * len(xs))(*xs), u32(len(xs))


def filled(f, kind, xs):
    """What it wrote into as many places, each value once."""
    out = (kind * len(xs[0]))()
    f(*xs, out, u32(len(out)))
    return sorted(set(out))


def truth(f, *a):
    f.restype = ctypes.c_bool
    return f(*a)


def big(f, *a):
    f.restype = u64
    return f(*a)


def keeps(f, *a):
    """The answer, and whether the process is larger after many more."""
    got, was = f(*a), resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    for _ in range(3000):
        f(*a)
    return got, "keeps memory" * (resource.getrusage(resource.RUSAGE_SELF).ru_maxrss - was > (8 << 20 if sys.platform == "darwin" else 8 << 10))


def lent_twice(new, use, at):
    """An owner, and one of its own lists beside it. `at` says which word of the owner is its pointer."""
    def call(lib):
        owner = (u64 * 800)()
        getattr(lib, new)(ctypes.byref(owner))
        return getattr(lib, use)(ctypes.byref(owner), ctypes.c_void_p(owner[at]), 4)
    return call


def two_of_many(lib):
    """Two owners that have nothing in common."""
    a, b = (u64 * 800)(), (u64 * 800)()
    lib.many_new(ctypes.byref(a))
    lib.many_new(ctypes.byref(b))
    return lib.many_apart(ctypes.byref(a), ctypes.byref(b))


def fused(lib):
    f, word = lib.f, lambda x: struct.unpack("Q", struct.pack("d", x))[0]
    f.argtypes, f.restype = [u64] * 3, u64
    return struct.unpack("d", struct.pack("Q", f(word(0.1), word(10.0), word(-1.0))))[0]


STOPS = "stops"
CASES = {                                                   # what is asked of the library, and what has to come out: nothing here means the same as without blocks
    "address_in_data": [(lambda l: l.stale(*b(1, 2, 7, 4, 5)), 5), (lambda l: l.stale2(*b(1, 2, 7, 4, 5)), 5)],
    "bool_low_bit": [(lambda l: truth(l.odd, *b(1)), False), (lambda l: truth(l.way, *b(7)), False), (lambda l: truth(l.way, *b(1, 2)), True)],
    "leak_in_bound": [(lambda l: keeps(l.seven, *b(*[1] * 9999, 7)), (9999, ""))],
    "wait_not_over": [(lambda l, n=n: l.last(*b(1, 7, 7), n), None) for n in range(5)],
    "add_all_neighbour": [(lambda l, size=size: sum(l.wrong(12, i, j, size) != 0 for i in range(12) for j in range(12) if i != j), 0) for size in (4, 64, 1024, 16384)],
    "door_inner_record": [(lent_twice(*x), STOPS) for x in (("flat_new", "flat_grow", 0), ("inner_new", "inner_grow", 0), ("inner_new", "inner_write", 0), ("two_new", "two_write", 0), ("many_new", "many_write", 34), ("deep_new", "deep_write", 678), ("box_new", "box_write", 1))] + [(two_of_many, 4)],
    "door_edit_sum": [(lambda l, n=n: l.changed(ctypes.byref(u8(n))), want) for n, want in ((0, 1), (1, 2), (2, STOPS), (99, STOPS))] + [(lambda l: l.read(10), 1), (lambda l: l.read(0), STOPS)],
    "failing_call_beside_a_fraction": [(lambda l, n=n: l.tenths(*reals(ctypes.c_float, *[0.1] * n)), n) for n in (10, 16, 64, 100)],
    "f32_constant_as_f64": [(lambda l, n=n: filled(l.squares, ctypes.c_double, reals(ctypes.c_double, *[0.0] * n)), [float(ctypes.c_float(0.1).value) ** 2]) for n in (15, 40, 200)],
    "abs_of_whole_numbers": [(lambda l: l.far(*whole(*[3, -6, 9, -5] * 20)), 40), (lambda l: l.far(*whole(*[-(1 << 31), 9] * 32)), 32),
                             (lambda l: l.no_abs(*whole(*[1] * 20, -(1 << 31), *[1] * 43), (u32 * 64)(), 64), 20), (lambda l: l.no_abs(*whole(*[-1] * 64), (u32 * 64)(), 64), 64)],
    "c_file_fuses": [(fused, 0.0)],
    "const_loses_type": [(lambda l: l.consts(), 0), (lambda l: l.lets(), 0), (lambda l: l.consts_not(), 65534), (lambda l: l.lets_not(), 65534)],
    "elses_share": [(lambda l, f=f, x=x: big(getattr(l, f), x), want) for f, x, want in (("large_of", 1, 0x100000001), ("large_of", 0, 0x300000003), ("half_of", 1, 60000), ("half_of", 0, 1001),
                                                                                         ("two_of", 1, 0x200000002), ("two_of", 0, 0x400000004), ("real_of", 1, 50), ("real_of", 0, 25), ("names", 1, 0x100000001 + 3 + 60000), ("names", 0, 1001 + 8 + 1002))],
    "shift_by_turn": [(lambda l: l.bytes(*b(*[3] * 700), *b(*[9] * 700)), 509), (lambda l: l.halves(*reals(u16, *[3] * 66000), *reals(u16, *[9] * 66000)), 131069),
                      (lambda l: l.words(*reals(u32, *[1] * 700), *reals(u32, *[9] * 700)), -1), (lambda l: l.longs(*reals(u64, *[1] * 700), *reals(u64, *[9] * 700)), -1)],
    "names_in_c": [(lambda l: l.index(*b(7, 8, 9), u8(9)), 2), (lambda l: l.era(5), 4), (lambda l: l.era(0), STOPS), (lambda l: l.apart(5), 15), (lambda l: l.f32(5, 3), 8), (lambda l: l.signal((u64 * 2)(), 3), 2)],
}


def without_blocks(text):
    return re.sub(r"(?m)^fast \w+ .*\n(?:(?:\t.*)?\n)*", "", text)


def said(path, cases):
    """What comes out, in a process of its own for each, because a stop ends it."""
    out = []
    for ask, _ in cases:
        r, w = os.pipe()
        if not (pid := os.fork()):
            os.dup2(w, 2)
            os.write(w, repr(ask(ctypes.CDLL(str(path)))).encode())
            os._exit(0)
        os.close(w)
        text = b"".join(iter(lambda: os.read(r, 4096), b"")).decode(errors="replace")
        os.close(r)
        out.append(text if os.waitpid(pid, 0)[1] == 0 else f"{STOPS}: {text.strip()}")
    return out


def one(name):
    text, got, cases = (HERE / "caught" / f"{name}.lsr").read_text(), [], CASES[name]
    with tempfile.TemporaryDirectory(prefix="laser-") as d:
        for how, t in ("plain", without_blocks(text)), ("shipped", text), ("as C", text):
            at = Path(d, how.replace(" ", ""))
            at.mkdir()
            (at / "p.lsr").write_text(t)                   # the same name for all, since a stop tells it
            out = at / ("p.c" if how == "as C" else "p.dylib")
            done = sp.run([sys.executable, "-B", LASER, "build", at / "p.lsr", "-o", out], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(at / "cache")})
            if how == "as C" and not done.returncode:       # by somebody who knows of no flags
                done = sp.run(["clang", "-w", "-O2", "-shared", "-fPIC", "-o", at / "p.dylib", out], capture_output=True, text=True)
            got.append([done.stderr] * len(cases) if done.returncode else said(at / "p.dylib", cases))
    bad = [f"  {k}: plain {x[0]}, shipped {x[1]}, as C {x[2]}\n" for k, (*x, (_, want)) in enumerate(zip(*got, cases)) if len(set(x)) > 1 or want is not None and not (x[0].startswith(STOPS) if want is STOPS else x[0] == repr(want))]
    print(f"{name}: {'WRONG' if bad else 'ok'}\n{''.join(bad)}", end="", flush=True)
    return not bad


if __name__ == "__main__":
    __import__("checker").there()
    names = sys.argv[1:] or sorted(p.stem for p in (HERE / "caught").glob("*.lsr"))
    bad = [n for n in names if not one(n)]
    print(f"{len(names) - len(bad)} of {len(names)} are right now")
    sys.exit(bool(bad))
