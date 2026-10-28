#!/usr/bin/env python3
"""Extract a layout certificate from the existing unproved V2 experiment.

Generated word arrays remain in raw/. This producer is untrusted: Layout.check
decodes the actual words and checks every block, including unvisited blocks.
@ref LLP 0002.003#34-producers — check producer output at the word boundary.
"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import struct


ROOT = Path(__file__).resolve().parents[1]
RAW = ROOT / "showcase/lexer/arm-d/experiments/raw"


def object_text(path):
    data = path.read_bytes()
    assert struct.unpack_from("<I", data)[0] == 0xFEEDFACF
    pos = 32
    for _ in range(struct.unpack_from("<I", data, 16)[0]):
        kind, size = struct.unpack_from("<II", data, pos)
        if kind == 0x19:
            for j in range(struct.unpack_from("<I", data, pos + 64)[0]):
                sec = pos + 72 + 80*j
                if data[sec:sec+16].rstrip(b"\0") == b"__text":
                    length, offset = struct.unpack_from("<QI", data, sec+40)
                    return data[offset:offset+length]
        pos += size
    raise ValueError("missing __text")


def array(name, values):
    lines = [f"def {name} : Array (BitVec 32) := #["]
    lines += ["  " + ", ".join(f"0x{x:08x}" for x in values[i:i+12]) + ","
              for i in range(0, len(values), 12)]
    return "\n".join(lines) + "\n]\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--layout-dir", type=Path, default=RAW / "layout2")
    parser.add_argument("--out", type=Path, default=ROOT / "raw/layoutpf/V2Check.lean")
    parser.add_argument("--bind", action="store_true", help="kernel-bind old words to the existing V2 literal theorem")
    parser.add_argument("--kernel", action="store_true", help="also attempt the full kernel reduction of check")
    args = parser.parse_args()
    deployed = ROOT / "showcase/lexer/arm-d/image/s4v2/lexer-image.json"
    old = json.loads(deployed.read_text())
    old_words = [int(x, 0) if isinstance(x, str) else x for x in old["words"]]
    packed_old = struct.pack(f"<{len(old_words)}I", *old_words)
    assert object_text(args.layout_dir / "v2-copy.o") == packed_old
    packed_new = object_text(args.layout_dir / "v2-copy-trace-layout.o")
    new_words = struct.unpack(f"<{len(packed_new)//4}I", packed_new)
    original_blocks = json.loads((RAW / "v2promo/gap-v2-blocks.json").read_text())
    assembly = (args.layout_dir / "v2-copy-trace-layout.s").read_text()
    pc, labels, new_instructions, physical_order = 0, {}, {}, []
    for line in assembly.splitlines():
        if re.fullmatch(r"[\w.]+:", line):
            labels[line[:-1]] = pc
            if line.startswith("Lpmu_layout_"):
                physical_order.append(int(line[len("Lpmu_layout_"):-1]))
        elif re.match(r"^[a-z][a-z0-9.]*($|\s)", line):
            new_instructions[pc] = line
            pc += 4
        elif line.startswith(".long "):
            pc += 4
        elif line.startswith(".p2align "):
            assert line == ".p2align 2" and pc % 4 == 0
    assert pc == len(packed_new)
    code_words = labels["_experiment_code_end"] // 4
    assert packed_old[4*old["codeWords"]:] == packed_new[4*code_words:]
    order = [original_blocks[i] for i in physical_order]
    ends = {i: labels[f"Lpmu_layout_{physical_order[j+1]}"]
            if j+1 < len(physical_order) else 4*code_words
            for j, i in enumerate(physical_order)}
    blocks, edits = [], Counter()
    for i, b in enumerate(original_blocks):
        assert b["id"] == i
        start = labels[f"Lpmu_layout_{i}"] // 4
        old_start = int(next(s[1:] for s in b["instructions"][0]["labels"]
                             if re.fullmatch(r"L[0-9a-f]+", s)), 16) // 4
        count = len(b["instructions"])
        next_pc = ends[i]
        new_count = next_pc//4 - start
        if new_count == count-1:
            edit = "deleteJump"
        elif new_count == count+1:
            edit = "insertJump"
        else:
            assert new_count == count
            before_op = b["instructions"][-1]["text"].split()[0]
            after_op = new_instructions[4*(start+count-1)].split()[0]
            edit = "unchanged" if before_op == after_op else "complement"
        edits[edit] += 1
        blocks.append(f"  ⟨{old_start}, {count}, {start}, .{edit}⟩,")
    text = "import Layout.Checker\n"
    if args.bind:
        text += "import S4V2R.V2.Literal\n"
    text += "namespace Layout.V2Check\n"
    text += "set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\n"
    text += array("oldWords", old_words) + array("newWords", new_words)
    text += f"def cert : Certificate := {{\n  oldCodeWords := {old['codeWords']}, newCodeWords := {code_words}\n"
    text += f"  oldEntry := {old['entryOffset']//4}, newEntry := {labels['_ir_lex_spans']//4}\n"
    text += "  blocks := #[\n" + "\n".join(blocks) + "\n  ], order := #["
    text += ", ".join(str(b["id"]) for b in order) + "], positions := #["
    positions = [0]*len(order)
    for i, b in enumerate(order):
        positions[b["id"]] = i
    text += ", ".join(map(str, positions)) + "] }\n"
    text += "#eval (partitions cert, check oldWords newWords cert)\n"
    text += "#eval cert.blocks.toList.zipIdx.filterMap fun (b,i) => if block cert oldWords newWords b then none else some i\n"
    if args.bind:
        text += "theorem old_words_bound : oldWords.toList = S4V2R.V2.shapeRecipeImage.words := S4V2R.V2.shapeRecipeImage_words_literal.symm\n"
        text += "#print axioms old_words_bound\n"
    if args.kernel:
        text += "theorem checked : check oldWords newWords cert = true := by decide +kernel\n"
        text += "#print axioms checked\n"
    text += "end Layout.V2Check\n"
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with args.out.open("x") as f:
        f.write(text)
    result = dict(blocks=len(blocks), oldCodeWords=old["codeWords"], newCodeWords=code_words,
                  poolBytes=len(packed_old)-4*old["codeWords"], edits=dict(edits),
                  oldSha256=hashlib.sha256(packed_old).hexdigest(),
                  newSha256=hashlib.sha256(packed_new).hexdigest(), generated=str(args.out))
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
