"""Opt-in Arm64 operand checks. No generated files survive this invocation."""
from pathlib import Path
import platform
import re
import subprocess
import tempfile
from compare import linked

HERE = Path(__file__).resolve().parent


def unary(instruction):
    # Make a mistaken source register observable even at shift zero.
    return ["orr x15, x0, x0", "rbit x0, x0", instruction]


def cases():
    # @ref LLP 0046.013#revision — use the whole immediate domain.
    for i in range(64):
        for op, expr in (("lsl", f"x<<{i}"), ("lsr", f"x>>{i}"),
                         ("ror", f"(x>>{i})|(x<<{(-i) % 64})")):
            yield f"{op}_{i}", "x", unary(f"{op} x0, x15, #{i}"), f"return {expr}"
        for width in range(1, 65-i):
            mask = (1 << width) - 1
            yield (f"ubfx_{i}_{width}", "x", unary(f"ubfx x0, x15, #{i}, #{width}"),
                   f"return (x>>{i})&{mask:#x}")

    # Overwrite the flags, then preserve them through an identity shift.
    # Distinct c and d make selection observable even when a == b.
    for op, predicates in [
        ("subs", ["a==b", "a!=b", "a>=b", "a<b", "a>b", "a<=b"]),
        ("adds", ["(a+%b)==0", "(a+%b)!=0", "(a+%b)<a", "(a+%b)>=a"]),
    ]:
        for cc, pred in zip(("eq", "ne", "hs", "lo", "hi", "ls"), predicates):
            first = "adds" if op == "subs" else "subs"
            yield (op + "_" + cc, "a,b,c,d",
                   [f"{first} x15, x1, x0", f"{op} x0, x0, x1",
                    "lsr x0, x3, #0", f"csel x0, x2, x0, {cc}"],
                   f"if {pred}:\n    return c\n  else:\n    return d")


def assemble(lines):
    result = subprocess.run(["llvm-mc", "-triple=aarch64", "-show-encoding"],
                            input="\n".join(lines) + "\n", check=True,
                            capture_output=True, text=True)
    enc = re.findall(r"encoding: \[([^]]+)\]", result.stdout)
    if len(enc) != len(lines):
        raise ValueError("assembler must produce one word per instruction")
    for item in enc:
        raw = bytes(int(b, 16) for b in item.split(","))
        if len(raw) != 4:
            raise ValueError("expected four bytes")
        yield f"0x{int.from_bytes(raw, 'little'):08x}"


def run(work, scope, mode):
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("requires Darwin arm64 and LLVM tools")
    tests = list(cases())
    tests.append(("wrong", "a,b,c,d",
                  ["subs x15, x0, x1", "csel x0, x2, x3, hs"],
                  "if a<b:\n    return c\n  else:\n    return d"))
    if scope == "fixed":
        for _, _, ops, _ in tests:
            ops.append("ret")
    requests = {}
    words = assemble([inst for _, _, ops, _ in tests for inst in ops])
    scalar, selects = [], []
    with (work / "domain.lsrk").open("w") as out:
        for name, params, ops, expr in tests:
            if name != "wrong":
                (scalar if params == "x" else selects).append(name)
            spelling = " ".join(f'"{op}"' for op in ops)
            expected = [next(words) for _ in ops]
            requests[name] = {"scope": "block" if scope == "block" else "leaf",
                              "code": [{"expected_word": word} for word in expected]}
            pins = " ".join(expected)
            print(f"@export_abi\npub fn {name}({params}: u64) -> u64:\n"
                  f"  unsafe asm arm64 {scope} {spelling} words {pins}\n"
                  f"  facets no_gc\n  {expr}\n", file=out)
    laser = HERE.parents[1] / "target/release/laser"
    build = subprocess.run([laser, "build", "domain.lsrk", "--release", mode,
                            "--emit-abi", ".", "--static-lib", "libdomain.a"],
                           cwd=work, text=True, capture_output=True)
    if build.returncode:
        raise RuntimeError((build.stdout + build.stderr)[-2000:])
    code = (HERE / "domain.rs").read_text()
    for marker, names in [("SCALARS", scalar), ("SELECTS", selects)]:
        code = code.replace(f"/* {marker} */", ",\n".join(f"domain::{n}" for n in names))
    (work / "oracle.rs").write_text(code)
    subprocess.run(["rustc", "--edition=2024", "-L", ".", "-l", "static=domain",
                    "oracle.rs"], cwd=work, check=True)
    linked(work / "oracle", requests, verbose=False)
    print(scope, mode, "matched", len(requests), "linked sequences against llvm-mc", flush=True)
    subprocess.run([work / "oracle", mode], cwd=work, check=True)


if __name__ == "__main__":
    for variant in ("fixed", "block"):
        for flag in ("--check-asm", "--asm"):
            with tempfile.TemporaryDirectory(prefix="laser-fields-") as wd:
                run(Path(wd), variant, flag)
