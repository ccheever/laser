"""Same K file, same Rust oracle, different explicitly selected leaves."""
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

import prove

HERE = Path(__file__).resolve().parent
EXACT = ["mix", "last", "ordered", "shape", "rotate_mask", "minimum", "add_if_fits"]
ALL = ["reverse", "mix", "population", *EXACT[1:]]


def build(d, functions):
    # @ref LLP 0046.025#revision — preserve the loop implementations.
    args = [prove.LASER, "build", HERE/"bits.lsrk", "--release", "--emit-abi", d,
            "--static-lib", d/"libbits.a", "--json"]
    if functions == ALL:
        args.append("--prove-asm")
    elif functions:
        args += ["--prove-asm", "--asm-only", ",".join(reversed(functions))]
    else:
        args.append("--portable-blocks")
    report = json.loads(subprocess.check_output(args))
    if report != json.loads((d/"selection.json").read_text()):
        raise ValueError("published a different report")
    selected = report["assembly"]["selections"]
    if ([s["function"] for s in selected] != functions
            or report["assembly"]["portable"] != [s for s in ALL if s not in functions]
            or bool(functions) != (d/"selection.lean").exists()):
        raise ValueError("review selection")
    shutil.copy(HERE/"main.rs", d)
    subprocess.run(["rustc", "--edition=2024", "-O", "main.rs", "-L", ".", "-l", "static=bits",
                    "-o", "oracle"], cwd=d, check=True)
    exe = d/"oracle"
    symbols = subprocess.check_output(["llvm-nm", exe], text=True)
    if sorted(re.findall(r"\b_laser___k_fixed_(\w+)$", symbols, re.M)) != sorted(functions):
        raise ValueError("unexpected fixed leaves")
    if functions:
        packets = [prove.query(HERE/"bits.lsrk", name) for name in functions]
        if [prove.words(p) for p in packets] != [s["words"] for s in selected]:
            raise ValueError("different words")
        linked = prove.observe(exe.read_bytes(), packets, None)
        print("linked", linked["sha256"], functions)
    subprocess.run([exe, "0"], stdout=subprocess.DEVNULL, check=True)
    print("Rust results agree", report["assembly"]["mode"])
    return tuple(report[k + "_blake3"] for k in ("source", "ir", "witness", "mask"))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        control = build(root/"control", [])
        for label, selection in (("mixed", EXACT), ("all", ALL)):
            if build(root/label, selection) != control:
                raise ValueError("portable evidence changed")
