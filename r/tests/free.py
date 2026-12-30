"""What costs nothing stays free: python3 -B tests/free.py. LLP 0068.039.000.

Each pair of functions in free.lsr becomes as many instructions with a type of its own as with plain numbers, and as many of them work on vectors. That is counted and not timed, so
it says the same on a busy machine. And records of up to 16 bytes with all kinds of fields are equal exactly when their bytes are, and are found in a map exactly then."""
import ctypes
import random
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL = HERE.parent / "laser.py"
WORDS = {"u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "u64": 8, "i64": 8}


def laser(*args):
    done = sp.run([sys.executable, "-B", TOOL, *map(str, args)], capture_output=True, text=True)
    return done.stdout if not done.returncode else sys.exit(done.stdout + done.stderr)


def pairs(file):
    """Which abstractions cost something, and how much."""
    told = {m[1]: (int(m[2]), int(m[3] or 0)) for m in re.finditer(r"^(\w+): (\d+) instructions?(?:, (\d+) on vectors)?", laser("show", file), re.M)}
    wrong = []
    for name in sorted(n[:-2] for n in told if n.endswith("_w")):
        (plain, wide), (mine, broad) = told[name + "_w"], told[name + "_k"]
        if mine > plain + 2 + plain // 30 or broad < 0.8 * wide:
            wrong.append(f"{name}: {plain} instructions with plain numbers, {wide} of them on vectors, and {mine} with a type of its own, {broad} of them on vectors")
    return wrong, len(told)


def shape(r, room, deep=0):
    """The fields of a record of at most `room` bytes, and how many bytes they take."""
    out, size = [], 0
    while size < room and (not out or r.random() < 0.7):
        how = r.random()
        if deep < 2 and how < 0.2:
            inner, n = shape(r, min(room - size, r.randrange(1, 9)), deep + 1)
            out.append(inner)
        else:
            w = r.choice([w for w in WORDS if WORDS[w] <= room - size])
            many = r.randrange(1, min(4, (room - size) // WORDS[w]) + 1) if how > 0.8 else 0
            out.append((w, many))
            n = WORDS[w] * max(many, 1)
        size += n
    return out, size


def declared(name, fields):
    """This record in Laser, after those in it."""
    before, mine = "", []
    for i, f in enumerate(fields):
        if isinstance(f, list):
            before += declared(f"{name}_{i}", f)
            mine.append(f"\tf{i}: {name}_{i}")
        else:
            mine.append(f"\tf{i}: {f[0]}" + f"[{f[1]}]" * bool(f[1]))
    return before + f"record {name}:\n" + "\n".join(mine) + "\n\n"


def bits(seed, many=60, turns=30):
    """Two records are equal if all their bytes are."""
    r = random.Random(seed)
    shapes = [shape(r, 1 + i % 16) for i in range(many)]
    text = "use map\n\n" + "".join(declared(f"R{i}", fields) + f"""pub fn same{i}(xs: R{i}[], ys: R{i}[]) -> u64:
	var out: u64 = 0
	for x, k in xs: out |= u64(x == ys[k]) << k
	return out

pub fn found{i}(xs: R{i}[], ys: R{i}[]) -> u64:
	var m = Map[R{i}, u32]()
	for x, k in xs: m.set(x, k)
	var out: u64 = 0
	for y, k in ys: out |= u64(m.has(y)) << k
	return out

""" for i, (fields, _) in enumerate(shapes))
    wrong = []
    with tempfile.TemporaryDirectory() as d:
        Path(d, "shapes.lsr").write_text(text)
        laser("build", f"{d}/shapes.lsr", "-o", f"{d}/shapes.dylib")
        lib = ctypes.CDLL(f"{d}/shapes.dylib")
        for i, (fields, size) in enumerate(shapes):
            for _ in range(turns):
                xs = [bytes(r.choice((0, 1, 255, r.randrange(256))) for _ in range(size)) for _ in range(64)]
                ys = [x if r.random() < 0.4 else flipped(x, r.randrange(8 * size)) for x in xs]
                for name, want in ("same", [x == y for x, y in zip(xs, ys)]), ("found", [y in set(xs) for y in ys]):
                    f = getattr(lib, f"{name}{i}")
                    f.restype, f.argtypes = ctypes.c_uint64, [ctypes.c_char_p, ctypes.c_uint32] * 2
                    got = f(b"".join(xs), 64, b"".join(ys), 64)
                    if got != sum(w << k for k, w in enumerate(want)):
                        wrong.append(f"{name} of {fields}, {size} bytes: {got:064b}")
    return wrong


def flipped(x, bit):
    return x[:bit // 8] + bytes([x[bit // 8] ^ 1 << bit % 8]) + x[bit // 8 + 1:]


def main():
    costs, many = pairs(HERE / "free.lsr")
    wrong = costs + bits(int(sys.argv[1]) if sys.argv[1:] else 1)
    print("\n".join(wrong) or f"{many} functions and 60 records, and nothing costs more")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
