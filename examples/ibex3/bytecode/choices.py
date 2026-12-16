"""Compare descriptor boundaries on one consumer and the complete decoded rows."""
import json
import re
import shutil
import subprocess
import time

import prove
import results
import selection


def change(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"check decoder at {old}")
    return text.replace(old, new)


def source(here, work, name):
    path = selection.merged(here, work, True)
    text = path.read_text()
    if name == "sourcebits":
        for field, mask in (("width", 15), ("shape", 15), ("opcode", 255)):
            text = change(text, f"as_u32(p.{field})", f"as_u32(p.{field}&{mask})")
    if name in ("retained", "split", "early"):
        text = change(text, "let n=as_u32(p.width)", "let n=desc&15")
    if name in ("split", "late", "early", "divided"):
        sample = (results.DIRECT / "results.lsrk").read_text()
        sample = sample[sample.index("record Parts:"):sample.index("@export_abi")]
        parts, fields = sample.split("record Fields:")
        text = change(text, parts, "record Fields:" + fields)
        early = "  let p=parts(desc:as_u64(desc))\n"
        if name in ("split", "early"):
            text = change(text, early, early.replace("parts", "fields"))
        else:
            text = change(text, early + "  let n=as_u32(p.width)", "  let n=desc&15")
            text = change(text, "  r.status=0", "  let p=fields(desc:as_u64(desc))\n  r.status=0")
    if name in ("divided", "early"):
        # @ref LLP 0046.025#decision-test — every selection uses this same file.
        text += """
fn width_of(desc:u64) -> u64:
  unsafe asm arm64 block inline inputs x9 output x10 "ubfx x10, x9, #0, #4" words 0xd3400d2a
  facets no_gc
  return desc&15
"""
        text = change(text, "  let n=desc&15\n  if n==0: return r",
                      "  let n=as_u32(width_of(desc:as_u64(desc)))\n  if n==0: return r")
    path.write_text(text)
    return path


# Tuple order is source declaration order for each file. The two
# statements in the delayed decoder execute in the opposite order.
PAIRS = {"port": (), "width": ("width_of",), "rest": ("fields",), "both": ("fields", "width_of")}
CHOICES = {"same": (), "selected": ("parts",), "sourcebits": ("parts",),
           "retained": ("parts",), "split": ("fields",), "late": ("fields",),
           **PAIRS, **{"early" + k: v for k, v in PAIRS.items()}}
VARIANTS = tuple(CHOICES)
WORDS = {"parts": selection.WORDS, "fields": selection.WORDS[1:], "width_of": selection.WORDS[:1]}
REGS = {"parts": [10, 11, 9], "fields": [11, 9], "width_of": [10]}


def build(work, here, laser):
    shutil.copy(here / "choices.rs", work)
    copies, checked = {}, {}
    for name, functions in CHOICES.items():
        group = "selected" if name == "same" else name
        if name.startswith("early"):
            group = "early"
        if name in PAIRS:
            group = "divided"
        dual = group in ("early", "divided")
        if group not in copies:
            copies[group] = source(here, work / ("input_" + group), group)
        d = work / name
        lib = f"lib{name}.a"
        args = [laser, "build", copies[group], "--release", "--lean", "--symbol-prefix", name + "_",
                "--inline-record", "decode_inst", "--emit-abi", d, "--static-lib", d / lib, "--json",
                "--prove-asm" if functions else "--portable-blocks"]
        if dual and len(functions) == 1:
            args += ["--asm-only", functions[0]]
        start = time.perf_counter_ns()
        report = json.loads(subprocess.check_output(args))
        elapsed = (time.perf_counter_ns() - start) / 1e6
        checked_input = tuple(report[k + "_blake3"] for k in ("source", "ir", "witness", "mask"))
        if checked.setdefault(group, checked_input) != checked_input:
            raise ValueError("portable input or decisions changed")
        if report["lean_ir"] != {"approved": 40 + dual, "total": 76 + dual}:
            raise ValueError("review verification decisions")
        if (report["checks_emitted"], report["checks_elided"]) != (36, 15):
            raise ValueError("review sites")
        if (report["trusted_inline_record_hints"] != ["decode_inst"] or report["force_all_checks"]
                or json.loads((d / "selection.json").read_text()) != report):
            raise ValueError("review control selection")
        all_names = PAIRS["both"] if dual else CHOICES[group]
        assembly = report["assembly"]
        if (assembly["mode"] != ("model_equivalence" if functions else "portable")
                or assembly["portable"] != [n for n in all_names if n not in functions]
                or assembly["selections"] != [
                    {"function": f, "words": WORDS[f], "output_registers": REGS[f],
                     "prefix_bytes": 0, "guarded_sites": []} for f in functions]
                or (d / "selection.lean").exists() != bool(functions)):
            raise ValueError("unexpected proof or selection")
        actual = re.findall(r"\.inst (0x[0-9a-f]{8})", (d / "decode.c").read_text())
        if sorted(actual) != sorted(w for f in functions for w in WORDS[f]):
            raise ValueError("extra or missing explicit instructions")
        size = sum(f.stat().st_size for f in d.rglob("*") if f.is_file())
        print("choice", name, round(elapsed, 1), "ms incl", round(report["proof_ms"], 1),
              "proof ms", size, "total bytes", (d / lib).stat().st_size, "archive bytes",
              *checked_input, flush=True)
        (d / lib).rename(work / lib)


def inspect(data, external):
    for name, functions in CHOICES.items():
        for f in functions:
            packet = {"scope": "block", "function": f, "code": [{"expected_word": w} for w in WORDS[f]]}
            for entry in ("cache_use", "decode_inst", "decode_all"):
                prove.observe(data, [packet], f"_{name}_{entry}")
        selection.inspect_consumer(data, external, "_" + name + "_cache_use")
