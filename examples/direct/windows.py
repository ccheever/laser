"""Generate bounded Arm64 windows. Compare each sequence with LLVM and Rust."""
from itertools import permutations, product
from pathlib import Path
import platform
import re
import subprocess
import tempfile

from compare import HERE, linked
from domain import assemble


def load(dst, offset=0):
    extra = f", #{offset}" if offset else ""
    return f"ldr q{dst}, [x0{extra}]"


def cases():
    # @ref LLP 0046.017#revision — each chunk has a fixed coefficient.
    # Exchanging two address immediates changes the answer.
    for n in range(1, 5):
        for order in permutations(range(n)):
            ops = [load(i, i*16) for i in order]
            for i in range(n):
                ops.append(f"umov w{i+1}, v{i}.b[15]")
                if i:
                    ops += ["lsl x1, x1, #8", f"orr x1, x1, x{i+1}"]
            ops.append("orr x0, x1, x1")
            total = "|".join(f"((a{i*2+1}>>56)<<{(n-1-i)*8})" for i in range(n))
            yield "order" + "".join(map(str, order)), n, ops, f"return {total}", "order"
    for d, a, b in product(range(8), repeat=3):
        n = 1 if a == b else 2
        ops = [load(a)] + ([load(b, 16)] if n == 2 else [])
        ops += [f"orr v{d}.16b, v{a}.16b, v{b}.16b", f"umov w0, v{d}.b[15]"]
        yield f"or{d}{a}{b}", n, ops, f"return (a1|a{n*2-1})>>56", "combine"
    # Scalar unsigned maximum. A difference of two bytes has bit 63 set
    # exactly when the first is smaller.
    maximum = """var lo=a0
  var hi=a1
  var peak:u64=0
  for i in 0..<8:
    let left=lo&255
    let right=hi&255
    peak=peak+%((left-%peak)&(0-%((peak-%left)>>63)))
    peak=peak+%((right-%peak)&(0-%((peak-%right)>>63)))
    lo=lo>>8
    hi=hi>>8
  return peak"""
    for d, a in product(range(8), repeat=2):
        ops = [load(a), f"umaxv b{d}, v{a}.16b", f"umov w0, v{d}.b[0]"]
        yield f"max{d}{a}", 1, ops, maximum, "maximum"
    yield "wrong", 2, [load(0), load(1, 16), "umov w0, v1.b[14]"], "return a3>>56", "wrong"


def guards(exe, tests):
    # In the trusted release bridges, the first two instructions must
    # direct every short input to a bounds status and an immediate return.
    labels = ["_laser_" + name for name, *_ in tests]
    text = subprocess.check_output(["llvm-objdump", "--disassemble-symbols=" + ",".join(labels),
                                    exe], text=True)
    rows = dict(re.findall(r"^[0-9a-f]+ <(_laser_\w+)>:\n((?:[0-9a-f]+:.*\n)+)", text, re.M))
    for label, (_, n, *_) in zip(labels, tests):
        ops = [line.split() for line in rows[label].splitlines()]
        size = n * 16
        head = " ".join(ops[0][2:])
        branch = ops[1][2]
        target = int(ops[1][3], 16)
        if head == f"tst x1, #0x{2**32-size:x}" and size != 48 and branch == "b.eq":
            fail = next(i for i, row in enumerate(ops) if int(row[0][:-1], 16) == target)
        elif head == "cmp w1, #0x30" and size == 48 and branch == "b.hs":
            if target != int(ops[4][0][:-1], 16):
                raise ValueError(f"unexpected success target in {label}")
            fail = 2
        else:
            raise ValueError(f"unexpected guard in {label}: {ops[:5]}")
        if [r[1] for r in ops[fail:fail+2]] != ["52800020", "d65f03c0"]:
            raise ValueError(f"unexpected failure in {label}")


def run(work, scope, mode):
    tests = list(cases())
    if scope == "fixed":
        for _, _, ops, _, _ in tests:
            ops.append("ret")
    requests, rows = {}, []
    words = assemble([op for _, _, ops, _, _ in tests for op in ops])
    with (work / "windows.lsrk").open("w") as out:
        for name, n, ops, expr, kind in tests:
            pins = [next(words) for op in ops]
            requests[name] = {"scope": "leaf" if scope == "fixed" else scope,
                              "code": [{"expected_word": word} for word in pins]}
            spelling = " ".join(f'"{op}"' for op in ops)
            print(f"@export_abi\npub fn {name}(data: Slice[u8]) -> u64:\n"
                  f"  unsafe asm arm64 {scope} {spelling} words {' '.join(pins)}\n"
                  f"  facets no_gc, fuel", file=out)
            for i in range(n * 2):
                print(f"  let a{i}=data.read_u64_le({i*8})", file=out)
            print(f"  {expr}\n", file=out)
            if kind != "wrong":
                rows.append(f"({n*16}, windows::ffi::laser_{name}, {kind})")
    laser = HERE.parents[1] / "target/release/laser"
    subprocess.run([laser, "build", "windows.lsrk", "--release", mode,
                    "--emit-abi", ".", "--static-lib", "libwindows.a", "--json"], cwd=work, check=True,
                   stdout=subprocess.DEVNULL)
    oracle = (HERE / "window_oracle.rs").read_text().replace("/* CASES */", ",\n".join(rows))
    (work / "oracle.rs").write_text(oracle)
    subprocess.run(["rustc", "--edition=2024", "-L", ".", "-l", "static=windows",
                    "oracle.rs"], cwd=work, check=True)
    exe = work / "oracle"
    linked(exe, requests, verbose=False)
    if mode == "--asm" and scope == "block":
        guards(exe, tests)
    print(scope, mode, "matched", len(requests), "linked sequences", flush=True)
    subprocess.run([exe, mode], cwd=work, check=True)


if __name__ == "__main__":
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("requires Darwin arm64 and LLVM tools")
    for variant in ("fixed", "block"):
        for flag in ("--check-asm", "--asm"):
            with tempfile.TemporaryDirectory(prefix="laser-windows-") as wd:
                run(Path(wd), variant, flag)
