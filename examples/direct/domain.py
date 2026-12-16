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


def pair_cases():
    # @ref LLP 0046.029#revision — include both orders of final base reuse.
    for base in range(16):
        def address(i):
            return f"[x{base}, #{16*i}]" if i else f"[x{base}]"

        for kind, limit, chunks in (("x", 16, 1), ("q", 8, 2)):
            for k in range(5 - chunks):
                prefix = [f"ldr q0, {address(i)}" for i in range(k)]
                n = 2 * (k + chunks)
                reads = "".join(f"  let w{i}=data[{i}]\n" for i in range(n))
                for d in range(limit):
                    for e in range(limit):
                        if d == e:
                            continue
                        ops = prefix + [f"ldp {kind}{d}, {kind}{e}, {address(k)}"]
                        result, expr = d, f"w{2*k}"
                        if kind == "q":
                            ops.append(f"umov w{base}, v{e}.b[15]")
                            result, expr = base, f"w{n-1}>>56"
                        yield base, result, ops, reads, expr


def bit_cases():
    # @ref LLP 0046.032#revision — include all source/destination ties.
    for d in range(16):
        for n in range(16):
            for m in range(16):
                registers = f"x{n}" if m == n else f"x{n} x{m}"
                params = "x" if m == n else "x,y"
                rhs = "x" if m == n else "y"
                yield params+":u64", registers, d, [f"bic x{d}, x{n}, x{m}"], "", f"x&({rhs}^0xffffffffffffffff)"
    for n in range(8):
        for m in range(8):
            for d in range(8):
                if n == m:
                    ops, count = [f"ldr q{n}, [x9]"], 2
                else:
                    ops, count = [f"ldp q{n}, q{m}, [x9]"], 4
                reads = "".join(f"  let w{i}=a[{i}]\n" for i in range(count))
                for name, expr in [("bic", f"w0&(w{count-2}^0xffffffffffffffff)"),
                                   ("eor", f"w0^w{count-2}")]:
                    code = ops + [f"{name} v{d}.16b, v{n}.16b, v{m}.16b", f"umov x9, v{d}.d[0]"]
                    yield "a:Slice[u64]", "x9", 9, code, reads, expr
        for d in range(16):
            for lane in range(2):
                ops = [f"ldr q{n}, [x9]", f"umov x{d}, v{n}.d[{lane}]"]
                yield "a:Slice[u64]", "x9", d, ops, "  let x=a[0]\n  let y=a[1]\n", "xy"[lane]


def load_pairs(work):
    pairs = [("data:Slice[u64]", f"x{b}", d, ops, reads, expr) for b,d,ops,reads,expr in pair_cases()]
    bits = list(bit_cases())
    cases = pairs + bits
    lines = list(dict.fromkeys(op for _, _, _, ops, _, _ in cases for op in ops))
    enc = dict(zip(lines, assemble(lines)))
    laser = HERE.parents[1] / "target/release/laser"

    def check(source):
        (work / "loads.lsrk").write_text(source)
        return subprocess.run([laser, "check", "loads.lsrk"], cwd=work,
                              capture_output=True, text=True)

    for start in range(0, len(cases), 256):
        batch = []
        for index, (params, regs, result, ops, reads, expr) in enumerate(cases[start:start+256]):
            spelling = " ".join(f'"{op}"' for op in ops)
            pins = " ".join(enc[op] for op in ops)
            batch.append(f"pub fn pair{index}({params}) -> u64:\n"
                         f"  unsafe asm arm64 block inputs {regs} output x{result} "
                         f"{spelling} words {pins}\n  facets no_gc\n{reads}  return {expr}\n\n")
        outcome = check("".join(batch))
        if outcome.returncode:
            raise RuntimeError((start, (outcome.stdout + outcome.stderr)[:1000]))
        if start == 0:
            pin = enc["ldp x0, x1, [x0]"]
            wrong = check(batch[0].replace(pin, f"0x{int(pin, 16) ^ (1 << 10):08x}"))
            expected = f"instruction 1 requires word {pin}"
            if not wrong.returncode or expected not in wrong.stdout + wrong.stderr:
                raise ValueError("changing the second destination must fail the pin check")
    eors = {op for op in lines if op.startswith("eor v")}
    if len(pairs) != 18048 or len(bits) != 4096 + 512 + 512 + 256 or len(eors) != 8**3:
        raise ValueError("incomplete instruction domain")
    print("checked", len(pairs), "paired loads and", len(bits), "bit clear, vector EOR and D moves against llvm-mc", flush=True)


# @ref LLP 0046.035#revision — generate every admitted store
# encoding, filling the other fields with the first source.
def store_cases():
    for base in range(16):
        for cls in "xq":
            group = 1 if cls == "x" else 2
            regs = [i for i in range(16) if i != base] if cls == "x" else range(8)
            for a in regs:
                for b in [None, *regs]:
                    sources = [a] if b is None else [a,b]
                    op = "str" if b is None else "stp"
                    unique = list(dict.fromkeys(sources))
                    words = {r: [f"w{j*group+k}" for k in range(group)] for j,r in enumerate(unique)}
                    if cls == "x":
                        params = ",".join(words[r][0] for r in unique)+":u64"
                        inputs = " ".join(f"x{r}" for r in unique)
                        loads, reads = [], ""
                    else:
                        params = "data:Slice[u64]"
                        inputs = f"x{(base+1)%16}"
                        loads = [f"ldr q{r}, [{inputs}"+(", #16]" if j else "]") for j,r in enumerate(unique)]
                        reads = "".join(f"  let w{i}=data[{i}]\n" for i in range(2*len(unique)))
                    n = group*len(sources)
                    for start in range(0,9-n,group):
                        def addr(i):
                            return f"[x{base}, #{i*8}]" if i else f"[x{base}]"
                        target = op+" "+", ".join(f"{cls}{r}" for r in sources)+", "+addr(start)
                        others = [f"str {cls}{a}, "+addr(i) for i in range(0,8,group) if not start <= i < start+n]
                        result = words[a]*(8//group)
                        result[start:start+n] = sum((words[r] for r in sources),[])
                        fields = ",".join(f"a{j}:{v}" for j,v in enumerate(result))
                        yield params, inputs, base, [*loads,target,*others], reads, fields, target


def store_words(work):
    cases = list(store_cases())
    lines = list(dict.fromkeys(line for _,_,_,ops,_,_,_ in cases for line in ops))
    enc = dict(zip(lines,assemble(lines)))
    count = len({case[-1] for case in cases})
    if count != 30704 or len(cases) != count:
        raise ValueError(("incomplete store domain",count))
    record = "record Output size 64 align 8:\n"+"".join(f"  a{i}:u64 at {8*i}\n" for i in range(8))
    for start in range(0,count,256):
        parts = [record]
        for j,(params,inputs,base,ops,reads,fields,_) in enumerate(cases[start:start+256]):
            words = " ".join(enc[s] for s in ops)
            code = " ".join(f'"{s}"' for s in ops)
            parts.append(f"fn save{j}({params})->Output:\n"
                         f"  unsafe asm arm64 block inputs {inputs} stores x{base} {code} words {words}\n"
                         f"  facets no_gc\n{reads}  return Output({fields})\n")
        path = work/"stores.lsrk"
        path.write_text("\n".join(parts))
        checked = subprocess.run([HERE.parents[1]/"target/release/laser","check",path],
                                 capture_output=True,text=True)
        if checked.returncode:
            raise ValueError((start,(checked.stdout+checked.stderr)[:700]))
    print("checked",count,"result store encodings against llvm-mc",flush=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="laser-loads-") as wd:
        store_words(Path(wd))
        load_pairs(Path(wd))
    for variant in ("fixed", "block"):
        for flag in ("--check-asm", "--asm"):
            with tempfile.TemporaryDirectory(prefix="laser-fields-") as wd:
                run(Path(wd), variant, flag)
