#!/usr/bin/env python3
"""Produce untrusted finite address-use annotations for the retained V2 layout.

The Lean checker checks decoded words and type flow. It does not discharge the
explicit memory-footprint guards; this script reports their inventory.
@ref LLP 0002.003#34-producers — annotations and assembly analyses are hints, never proof.
"""
import argparse
from collections import Counter, deque
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
LAYOUT = ROOT / "showcase/lexer/arm-d/experiments/raw/layout2"


def reg(text):
    if text in ("xzr", "wzr"):
        return 31
    match = re.fullmatch(r"[xw](\d+)", text)
    return int(match[1]) if match else None


def assembly(path):
    code, labels, functions = [], {}, []
    pending_function = False
    for line in path.read_text().splitlines():
        if line == "_experiment_code_end:":
            break
        if line.startswith(".globl _ir_"):
            pending_function = True
        elif re.fullmatch(r"[\w.]+:", line):
            labels[line[:-1]] = len(code)
            if pending_function and line.startswith("_ir_"):
                functions.append(len(code))
                pending_function = False
        elif re.match(r"^[a-z][a-z0-9.]*($|\s)", line):
            op, *rest = line.split(maxsplit=1)
            operands = [x.strip() for x in rest[0].split(",")] if rest else []
            code.append((op, operands, line))
    return code, labels, functions


def infer(code, labels, functions):
    standard = tuple(["data"]*30+["link"])
    returns = [i+1 for i, (op, _, _) in enumerate(code) if op == "bl"]
    edges = []
    for pc, (op, args, _) in enumerate(code):
        if op == "ret":
            edges.append(returns)
        elif op in ("b", "bl"):
            edges.append([labels[args[-1]]])
        elif op.startswith("b.") or op in ("cbz", "cbnz", "tbz", "tbnz"):
            edges.append([labels[args[-1]], pc+1])
        else:
            edges.append([pc+1])

    def transfer(pc, state):
        op, args, _ = code[pc]
        out = list(state)
        if op == "bl":
            out[30] = "link"
        elif op in ("b", "ret", "cbz", "cbnz", "tbz", "tbnz", "cmp", "cmn", "tst") or op.startswith(("b.", "str")):
            pass
        else:
            dst = reg(args[0])
            if dst is not None and dst < 31:
                out[dst] = "data"
                if op == "adr":
                    out[dst] = "pool"
                elif op.startswith("ldr") and dst == 30:
                    out[dst] = "link"
                elif op == "add":
                    inputs = [reg(x) for x in args[1:3]]
                    if any(r is not None and r < 31 and state[r] == "pool" for r in inputs):
                        out[dst] = "pool"
        return tuple(out)

    states = [None]*len(code)
    work = deque()
    for pc in functions:
        states[pc] = standard
        work.append(pc)
    while True:
        while work:
            pc = work.popleft()
            out = transfer(pc, states[pc])
            for dst in edges[pc]:
                assert dst < len(code)
                old = states[dst]
                merged = out if old is None else tuple(a if a == b else "dead" for a, b in zip(old, out))
                if merged != old:
                    states[dst] = merged
                    work.append(dst)
        unreachable = [pc for pc, state in enumerate(states) if state is None]
        if not unreachable:
            break
        for pc in unreachable:
            states[pc] = standard
            work.append(pc)
    return states


def classify(code, states):
    rules, slots, guards = [], set(), Counter()
    for pc, (op, args, _) in enumerate(code):
        row = states[pc]
        if op == "adr":
            rule = "poolAdr"
        elif op == "bl":
            rule = "call"
        elif op == "ret":
            rule = "ret"
        elif op == "b":
            rule = "jump"
        elif op.startswith("b.") or op in ("cbz", "cbnz", "tbz", "tbnz"):
            rule = "condition"
        elif op.startswith(("ldr", "str")):
            memory = re.search(r"\[(x\d+)(?:, #([^\]]+))?\]", code[pc][2])
            assert memory
            base = reg(memory[1])
            offset = int(memory[2], 0) if memory[2] else 0
            if reg(args[0]) == 30 and base == 6:
                slots.add(offset)
                rule = "restore" if op.startswith("ldr") else "save"
            elif op.startswith("ldr"):
                rule = "poolLoad" if row[base] == "pool" else "load"
            else:
                rule = "store"
            guards[(rule, "fixed-frame" if base == 6 else "other-base")] += 1
        elif op == "add" and any(reg(x) is not None and reg(x) < 31 and row[reg(x)] == "pool" for x in args[1:3]):
            rule = "poolAdd"
        else:
            rule = "pure"
        rules.append(rule)
    return rules, sorted(slots), guards


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    if args.out.exists():
        raise FileExistsError(args.out)
    code, labels, functions = assembly(LAYOUT / "v2-copy.s")
    states = infer(code, labels, functions)
    rules, slots, guards = classify(code, states)
    subprocess.run([sys.executable, str(Path(__file__).with_name("check_v2.py")), "--out", str(args.out)], check=True)
    text = args.out.read_text().replace("import Layout.Checker\n", "import Layout.UseCertificate\nimport Layout.StaticUseGuards\nimport Layout.Progress\nimport Layout.Bounds\nimport Layout.ControlFlow\n")
    text = text.removesuffix("end Layout.V2Check\n")
    unique = list(dict.fromkeys(states))
    for i, state in enumerate(unique):
        text += f"def kinds{i} : Array AddressUse.Kind := #[" + ",".join("."+k for k in state) + "]\n"
    templates = list(dict.fromkeys(zip(states, rules)))
    text += "def uses : AddressUse.UseCertificate := {\n  slots := #[" + ",".join(map(str, slots)) + "]\n  templates := #[\n"
    text += "\n".join(f"  ⟨kinds{unique.index(state)}, .{rule}⟩," for state, rule in templates)
    indices = [templates.index(pair) for pair in zip(states, rules)]
    text += "\n  ], rows := #[\n"
    text += "\n".join("  "+",".join(map(str, indices[i:i+64]))+"," for i in range(0, len(indices), 64))
    text += "\n] }\n"
    blocks = [(int(a), int(b), int(c), edit) for a,b,c,edit in
              re.findall(r"⟨(\d+), (\d+), (\d+), \.(\w+)⟩", text)]
    positions_text = re.search(r"positions := #\[([0-9, ]+)\]", text)[1]
    positions = list(map(int, positions_text.split(",")))
    assert len(blocks) == len(positions)
    old_manifest = json.loads((ROOT / "showcase/lexer/arm-d/image/s4v2/lexer-image.json").read_text())
    raw_words = [int(w, 0) if isinstance(w, str) else w for w in old_manifest["words"]]
    by_start = {block[0]:i for i,block in enumerate(blocks)}
    next_blocks = [0]*len(blocks)
    ranks = [len(blocks)-position for position in positions]
    for i,(start,count,_,edit) in enumerate(blocks):
        if edit == "deleteJump":
            word = raw_words[start+count-1]
            assert word & 0xfc000000 == 0x14000000
            delta = word & ((1 << 26)-1)
            if delta & (1 << 25):
                delta -= 1 << 26
            next_blocks[i] = by_start[start+count-1+delta]
    text += "def progress : Progress.Certificate := {next := #[" + ",".join(map(str, next_blocks))
    text += "], rank := #[" + ",".join(map(str, ranks)) + "]}\n"
    text += f"def frame : AddressUse.FrameSpec := {{bytes := {old_manifest['frameBytes']}, slots := [" + ",".join(map(str, slots)) + "]}\n"
    adr_words = [pc for pc,(op,_,_) in enumerate(code) if op == "adr"]
    assert len(adr_words) == 1
    guard_start = adr_words[0]-8
    phase_rows = ["entry"]*len(code)
    for step,phase in enumerate(["copy","constant","flags","condition","bounded","index","one","product","pointer","address"], 1):
        phase_rows[guard_start+step] = phase
    phases = list(dict.fromkeys(phase_rows))
    text += "def bounds : Bounds.Certificate := {templates := #["
    text += ",".join("⟨."+phase+",.copy⟩" for phase in phases) + "], rows := #[\n"
    indices = [phases.index(phase) for phase in phase_rows]
    text += "\n".join("  "+",".join(map(str, indices[i:i+64]))+"," for i in range(0, len(indices), 64))
    text += "\n]}\n"
    result_path = args.out.with_suffix(".eval.txt").resolve()
    text += "#eval do\n  let accepted := AddressUse.checkUsesFast oldWords newWords cert uses\n"
    text += f'  IO.FS.writeFile "{result_path}" (toString accepted)\n'
    text += "  IO.println accepted\n"
    text += "  IO.println (Progress.check oldWords cert progress, frame.check)\n"
    text += "  IO.println (Bounds.check oldWords cert bounds, Bounds.checkDemands oldWords cert uses bounds)\n"
    text += "  IO.println (AddressUse.checkLinkRegister uses)\n"
    text += "  if !(Layout.check oldWords newWords cert && accepted && Progress.check oldWords cert progress && frame.check && Bounds.check oldWords cert bounds && Bounds.checkDemands oldWords cert uses bounds && AddressUse.checkLinkRegister uses) then throw (IO.userError \"finite check rejected\")\n"
    text += "  let memoryRows := (List.range cert.oldCodeWords).filterMap fun w => do\n"
    text += "    let row ← uses.row? w\n    let i ← oldWords[w]?.bind Validator.Arm64.decode\n"
    text += "    if row.rule == AddressUse.Rule.load || row.rule == AddressUse.Rule.store then some (AddressUse.checkStaticGuard frame i row.rule) else none\n"
    text += "  IO.println (memoryRows.count true, memoryRows.count false)\n"
    text += "  if !accepted then\n"
    text += "    let bad : List Nat := (List.zipIdx cert.blocks.toList).filterMap fun (b,i) => if AddressUse.checkBlockRows oldWords newWords uses b then none else some i\n"
    text += "    IO.println bad\n"
    text += f'    IO.FS.withFile "{result_path}" .append fun h => h.putStrLn (reprStr bad)\n'
    text += "end Layout.V2Check\n"
    text = text.replace("set_option maxRecDepth", "set_option Elab.async false\nset_option maxRecDepth", 1)
    args.out.write_text(text)
    report = dict(codeWords=len(code), functions=len(functions), environments=len(unique), templates=len(templates), boundPhases=len(phases),
                  slots=slots, rules=dict(Counter(rules)),
                  memoryGuards={"/".join(k):v for k,v in sorted(guards.items())},
                  generated=str(args.out))
    args.out.with_suffix(".json").write_text(json.dumps(report, indent=2)+"\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
