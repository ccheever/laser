#!/usr/bin/env python3
"""Disassemble exact linked library functions and ask the pinned Lean decoder about every word."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXT = ROOT.parent / "_src/a0b"
BUILD = EXT / "build"
LEAN = Path.home() / ".elan/toolchains/leanprover--lean4---v4.34.1/bin/lean"
FUNCTIONS = {"_inflate_fast_neon": "fast-neon", "_chunkmemset_safe_neon": "match-neon",
             "_chunksize_neon": "chunksize", "_zng_inflate": "inflate",
             "_zng_inflate_table": "table", "_chunkcopy_safe": "copy",
             "_updatewindow": "window", "_zng_fixedtables": "fixed"}


def run(args, **kw):
    return subprocess.check_output(list(map(str, args)), text=True, **kw)


def main():
    binary = BUILD / "zlib-ng-bench"
    dis = run(["xcrun", "llvm-objdump", "--macho", "--disassemble", "--mattr=+dotprod,+crypto", "--no-symbolic-operands", binary])
    (BUILD / "disassembly.txt").write_text(dis)
    selected, current = [], None
    for line in dis.splitlines():
        if line.startswith("_") and line.endswith(":"):
            current = FUNCTIONS.get(line[:-1])
        if not current: continue
        match = re.match(r"^([0-9a-f]+):\s+((?:[0-9a-f]{2} ){3}[0-9a-f]{2})\s+(.*)$", line)
        if match:
            address, octets, text = match.groups()
            selected.append({"address": "0x" + address, "word": f"0x{int.from_bytes(bytes.fromhex(octets), 'little'):08x}",
                             "word_int": int.from_bytes(bytes.fromhex(octets), "little"),
                             "function": current, "asm": text})
    assert all(any(r["function"] == kind for r in selected) for kind in FUNCTIONS.values())
    for kind in FUNCTIONS.values():
        addresses = [int(r["address"], 16) for r in selected if r["function"] == kind]
        assert all(b - a == 4 for a, b in zip(addresses, addresses[1:])), "Unparsed machine word"
    # Oleans and generated inputs live outside the worktree; governing model sources are read-only.
    lib = EXT / "lean"
    (lib / "Validator/Arm64").mkdir(parents=True, exist_ok=True)
    env = {**os.environ, "LEAN_PATH": str(lib), "TMPDIR": str(BUILD)}
    for module in ["Core", "Arm64/Types", "Arm64/ALU", "Arm64/Decode"]:
        subprocess.run([str(LEAN), "-o", str(lib / ("Validator/" + module + ".olean")),
                        str(ROOT / ("validator/Validator/" + module + ".lean"))], check=True, env=env, cwd=ROOT)
    lean_input = BUILD / "Audit.lean"
    words = ",\n".join(str(r["word_int"]) for r in selected)
    lean_input.write_text('''import Validator.Arm64.Decode
open Validator.Arm64
set_option maxRecDepth 20000
set_option maxHeartbeats 0
def words : List Nat := [
''' + words + ''']
def main : IO Unit := do
  for n in words do
    let w : BitVec 32 := BitVec.ofNat 32 n
    let tag := match decode w with
      | none => "UNSUPPORTED"
      | some _ => match Validator.Arm64.forms.find? (fun (f : Form) => (f.parse w).isSome && w &&& f.mask == f.bits) with
        | some f => f.name
        | none => "DECODED_NO_FORM"
    IO.println tag
''')
    tags = run([LEAN, "--run", lean_input], env=env).splitlines()
    assert len(tags) == len(selected), (len(tags), len(selected), tags[:5])
    for row, tag in zip(selected, tags): row["model_form"] = tag
    for offset in range(0, len(selected), 1000):
        (HERE / f"recorded/isa-words-{offset//1000}.jsonl").write_text("".join(json.dumps(r) + "\n" for r in selected[offset:offset+1000]))
    groups = {}
    for row in selected:
        key = (row["function"], row["model_form"])
        groups[key] = groups.get(key, 0) + 1
    summary = {"binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
               "model_git_commit": run(["git", "rev-parse", "HEAD"]).strip(),
               "model_files": {n: hashlib.sha256((ROOT / "validator/Validator/Arm64" / n).read_bytes()).hexdigest()
                               for n in ["Decode.lean", "Types.lean", "ALU.lean"]},
               "lean_toolchain": (ROOT / "validator/lean-toolchain").read_text().strip(),
               "counts": [{"function": k[0], "form": k[1], "count": v} for k, v in sorted(groups.items())],
               "unsupported": [r for r in selected if r["model_form"] == "UNSUPPORTED"]}
    (HERE / "recorded/isa-summary.json").write_text(json.dumps(summary) + "\n")
    print("Instructions:", len(selected), "unsupported:", len(summary["unsupported"]))


if __name__ == "__main__":
    main()
