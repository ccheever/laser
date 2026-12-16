"""Compare and time only freshly linked Laser K benchmark functions on Arm64."""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
NAMES = ("reverse", "mix", "population", "last", "ordered", "shape",
         "rotate_mask", "minimum", "add_if_fits")


def output(*args):
    return subprocess.check_output(args, text=True)


def model_samples(requests):
    # @ref LLP 0046.013#second-review — ask the same Lean invocation
    # which proved the examples for their exact lists of instruction words.
    root = HERE.parents[1] / "lean/LaserCheck"
    src = (root / "LaserCheck/FixedFields.lean").read_text()
    names = ("shape", "rotate_mask", "minimum", "add_if_fits")
    values = ", ".join("Laser.FixedFields." + n for n in names)
    result = subprocess.run(["lean", "-DwarningAsError=true", "--stdin"], cwd=root,
                            input=src + f"\n#eval [{values}]\n", text=True,
                            stdout=subprocess.PIPE, check=True)
    bodies = json.loads(result.stdout)
    if len(bodies) != len(names):
        raise ValueError("incomplete model results")
    for name, body in zip(names, bodies):
        request = requests[name]
        words = [int(item["expected_word"], 16) for item in request["code"]]
        if request["scope"] == "leaf":
            body.append(0xd65f03c0)
        if body != words:
            raise ValueError(f"{name} differs from the Lean model")
    print("matched Lean model inputs", *names)


def linked(exe, requests, trusted=False, reference=False, verbose=True):
    # @ref LLP 0046.009#revision — check actual words, independent of the
    # disassembler's choice of mnemonic or alias. Never execute a failed build.
    labels = {f"{prefix}{name}" for name in requests
              for prefix in (("_laser_",) if requests[name]["scope"] == "block" else
                             ("_laser_", "_laser___k_fixed_"))}
    if reference:
        labels.update("_laser___k_reference_" + name for name in requests)
    listing = output("llvm-objdump", "--disassemble-zeroes", "--disassemble-symbols=" + ",".join(sorted(labels)), exe)
    entries, rows, assembly = {}, {}, {}
    active = None
    for line in listing.splitlines():
        if m := re.fullmatch(r"([0-9a-f]+) <(.+)>:", line):
            active = m[2]
            if active in entries or active not in labels:
                raise ValueError("ambiguous linked symbol")
            entries[active] = int(m[1], 16)
            rows[active] = []
            assembly[active] = []
        elif active and line.strip():
            m = re.match(r"\s*([0-9a-f]+):\s+([0-9a-f]{8})\s", line)
            if not m or int(m[1], 16) != entries[active] + 4 * len(rows[active]):
                raise ValueError(f"missing contiguous instruction in {active} at {line!r}")
            rows[active].append(int(m[2], 16))
            assembly[active].append(line)
    if entries.keys() != labels or len(set(entries.values())) != len(labels):
        raise ValueError("expected distinct bridge and leaf entries")
    for name, req in requests.items():
        leaf = "_laser___k_fixed_" + name
        bridge = "_laser_" + name
        words = [int(item["expected_word"], 16) for item in req["code"]]
        if req["scope"] == "block":
            body = rows[bridge]
            matches = [i for i in range(len(body)) if body[i:i+len(words)] == words]
            if len(matches) != 1 or entries[bridge] % 4:
                raise ValueError(f"{name} linked words differ or are ambiguous")
            if trusted and any(re.search(r"\b(bl|blr|sp|fp|x29)\b", line)
                               for line in assembly[bridge]):
                raise ValueError(f"{name} trusted bridge needs review")
            if verbose:
                print("block", name, len(words)*4, "bridge region", len(body)*4,
                      "offset", matches[0]*4, *(f"{w:08x}" for w in words))
            continue
        if rows[leaf][:len(words)] != words:
            raise ValueError(f"{name} linked words differ")
        # Direct BL, signed PC-relative immediate in units of four bytes.
        calls = []
        for i, word in enumerate(rows[bridge]):
            if word >> 26 == 0b100101:
                disp = (word & 0x1ffffff) - (word & 0x2000000)
                calls.append(entries[bridge] + 4*(i + disp))
        expected = [entries[leaf]]
        if reference:
            expected.insert(0, entries["_laser___k_reference_" + name])
        if calls != expected:
            raise ValueError(f"{name} bridge call differs")
        if verbose:
            print("linked", name, len(words)*4, "bridge region", 4*len(rows[bridge]),
                  "bytes", *(f"{w:08x}" for w in words))


def expect_difference(exe, requests, message):
    try:
        linked(exe, requests)
    except ValueError as e:
        if message in str(e):
            return
        raise
    raise AssertionError("linked change went unnoticed")


def check_levels(d, rust, exe, mode, block, requests):
    # Separate from the timing profile. Unoptimized differential builds
    # call the portable reference and the leaf, in that order.
    for level in ("-O0", "-O2"):
        subprocess.run(["clang", level, "-c", "bits.c", "-o", "bits.o"], cwd=d, check=True)
        (d / "libbits.a").unlink()
        subprocess.run(["ar", "rcs", "libbits.a", "bits.o"], cwd=d, check=True)
        subprocess.run(rust, cwd=d, check=True)
        print("validation", mode, level)
        linked(exe, requests, reference=level == "-O0" and mode == "checked" and not block)
        output(exe, "0")


def run(laser, work, block, levels):
    source = HERE / "bits.lsrk"
    if block:
        # Keep identical portable bodies. Use a unique permutation witness
        # where Clang can also emit a single rev for the portable reference.
        body = source.read_text().replace('arm64 fixed', 'arm64 block').replace(' "ret"', '')
        body = body.replace('"rev x0, x0" words 0xdac00c00 0xd65f03c0',
                            '"rev x7, x0" "orr x0, x7, x7" words 0xdac00c07 0xaa0700e0')
        body = body.replace('"umov w0, v2.b[15]"', '"umov w2, v2.b[15]" "orr x0, x2, x2"')
        source = work / "bits.lsrk"
        source.write_text(body)
    requests = {name: json.loads(output(laser, "query", "machine", source, name, "--json"))
                for name in NAMES}
    if levels:
        model_samples(requests)
    print("source", requests["population"]["source_blake3"])
    print(output("rustc", "-Vv").strip(), output("clang", "--version").splitlines()[0])
    print(output("llvm-objdump", "--version").splitlines()[0])
    subprocess.run([laser, "test", source], check=True)
    for mode, flag in (("portable", "--force-all-checks"), ("checked", "--check-asm"),
                       ("trusted", "--asm"), ("wrong", "--check-asm")):
        d = work / mode
        d.mkdir()
        shutil.copyfile(HERE / "main.rs", d / "main.rs")
        src = d / "bits.lsrk"
        body = source.read_text()
        if mode == "wrong":
            body = body.replace('"rev x0, x0" "ret" words 0xdac00c00 0xd65f03c0',
                                '"rbit x0, x0" "ret"')
            body = body.replace('"rev x7, x0" "orr x0, x7, x7" words 0xdac00c07 0xaa0700e0',
                                '"rbit x7, x0" "orr x0, x7, x7"')
            body = body.replace('"csel x0, x0, x1, lo"', '"csel x0, x0, x1, hs"')
        src.write_text(body)
        print(mode, output(laser, "build", src, "--release", flag, "--emit-abi", d,
                           "--static-lib", d / "libbits.a", "--json").strip())
        exe = d / "run"
        rust = ["rustc", "--edition", "2024", "-C", "opt-level=3", "-C", "panic=abort",
                "-L", ".", "-l", "static=bits", "main.rs", "-o", exe]
        subprocess.run(rust, cwd=d, check=True)
        if mode == "wrong":
            expect_difference(exe, requests, "reverse linked words differ")
            replacement = json.loads(output(laser, "query", "machine", src, "reverse", "--json"))
            corrected = dict(requests, reverse=replacement)
            expect_difference(exe, corrected, "minimum linked words differ")
            corrected["minimum"] = json.loads(output(laser, "query", "machine", src, "minimum", "--json"))
            linked(exe, corrected)
            subprocess.run([exe, "mismatch"], check=True)
            continue
        if mode != "portable":
            linked(exe, requests, trusted=mode == "trusted")
        binary = hashlib.sha256(exe.read_bytes()).hexdigest()
        print("artifact", mode, binary, exe.stat().st_size)
        for process in range(9):
            for row in output(exe, str(process)).splitlines():
                print(mode, row)
        if hashlib.sha256(exe.read_bytes()).hexdigest() != binary:
            raise ValueError("benchmark binary changed")
        if levels and mode != "portable":
            check_levels(d, rust, exe, mode, block, requests)
        if mode == "trusted" and not block:
            # Negative control. Recompile a misdirected call in the generated
            # C, leave the original leaf intact, inspect without running.
            c = d / "bits.c"
            text = c.read_text().replace("result = laser___k_fixed_last(",
                                         "result = laser___k_fixed_population(")
            if text == c.read_text():
                raise ValueError("missing call in generated bridge")
            c.write_text(text)
            subprocess.run(["clang", "-O3", "-c", "bits.c", "-o", "bits.o"], cwd=d, check=True)
            (d / "libbits.a").unlink()
            subprocess.run(["ar", "rcs", "libbits.a", "bits.o"], cwd=d, check=True)
            subprocess.run(rust, cwd=d, check=True)
            expect_difference(exe, requests, "last bridge call differs")


if __name__ == "__main__":
    if os.uname().sysname != "Darwin" or os.uname().machine != "arm64":
        raise SystemExit("linked experiment currently requires Darwin arm64 and LLVM objdump")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--laser", type=Path, default=HERE.parents[1] / "target/release/laser")
    parser.add_argument("--block", action="store_true")
    parser.add_argument("--check-levels", action="store_true")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="laser-direct-") as wd:
        run(args.laser.resolve(), Path(wd), args.block, args.check_levels)
