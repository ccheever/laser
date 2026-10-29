"""Assemble already kernel-checked bounded chunks into total interfaces.

No new semantic assertion comes from Python: every leaf is an existing Lean
proof, and each index split is discharged by the kernel through omega.
"""
from pathlib import Path

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "SClean"
HEADER = """-- @ref LLP 0002.003#34-producers — aggregate checked literal chunks without trusting producer booleans.
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
"""


def branch_lines(count, variable, expression, fact):
    if count == 1:
        return [f"  have same : {variable} = 0 := by omega", f"  subst {variable}", f"  exact {fact(0)}"]
    choices = " ∨ ".join(f"{variable} = {i}" for i in range(count))
    lines = [f"  have choices : {choices} := by omega", "  rcases choices with " + " | ".join(f"h{i}" for i in range(count))]
    for i in range(count):
        lines += [f"  · subst {variable}", f"    exact {fact(i)}"]
    return lines


def family(name, count, group_size, imports, expression, fact):
    groups = (count + group_size - 1) // group_size
    for group in range(groups):
        first = group * group_size
        width = min(group_size, count - first)
        lines = [f"import SClean.{module}" for module in imports(group)]
        lines += ["", f"namespace SClean.{name}Checks{group:02}", HEADER,
                  f"theorem checked (offset : Nat) (bound : offset < {width}) : {expression(f'{first}+offset')} = true := by"]
        lines += branch_lines(width, "offset", expression, lambda off: fact(first + off))
        lines += ["", f"end SClean.{name}Checks{group:02}", ""]
        (OUT / f"{name}Checks{group:02}.lean").write_text("\n".join(lines))
    lines = [f"import SClean.{name}Checks{group:02}" for group in range(groups)]
    lines += ["", f"namespace SClean.{name}Complete", HEADER,
              f"theorem checked (index : Nat) (bound : index < {count}) : {expression('index')} = true := by"]
    choices = " ∨ ".join(f"index/{group_size} = {i}" for i in range(groups))
    lines += [f"  have choices : {choices} := by omega", "  rcases choices with " + " | ".join(f"h{i}" for i in range(groups))]
    for group in range(groups):
        first = group * group_size
        lines += [f"  · have same : index = {first}+index%{group_size} := by omega",
                  f"    have result := {name}Checks{group:02}.checked (index%{group_size}) (by omega)",
                  "    simpa only [←same] using result"]
    lines += ["", "#print axioms checked", f"end SClean.{name}Complete", ""]
    (OUT / f"{name}Complete.lean").write_text("\n".join(lines))


family("SourceDemand", 135, 16, lambda g: [f"DemandFacts{g:02}"],
       lambda i: f"Demand.blockCheck ({i})", lambda i: f"DemandFacts{i//16:02}.chunk{i:03}")
family("LinkChunks", 135, 16, lambda g: [f"LinkFacts{g:02}"],
       lambda i: f"Links.blockCheck ({i})", lambda i: f"LinkFacts{i//16:02}.chunk{i:03}")
family("PureChunks", 141, 16, lambda g: [f"PureFormsFacts{g:02}"],
       lambda i: f"PureForms.blockCheck ({i})", lambda i: f"PureFormsFacts.chunk_{i:03}")
family("SafetyChunks", 141, 16, lambda g: [f"SafetyFacts{g:02}"],
       lambda i: f"SafetyShape.blockCheck ({i})", lambda i: f"SafetyFacts{i//16:02}.chunk{i:03}")
family("SourceDataChunks", 135, 32, lambda g: [f"DataDemandFacts{i:02}" for i in range(6)],
       lambda i: f"DataDemand.sourceCheck ({i})", lambda i: f"DataDemandFacts.source_{i:03}")
family("TargetDataChunks", 57, 32, lambda g: [f"DataDemandFacts{i:02}" for i in range(6)],
       lambda i: f"DataDemand.targetCheck ({i})", lambda i: f"DataDemandFacts.target_{i:03}")

family("ReadChunks", 141, 16, lambda g: [f"ReadShapeFacts{g:02}"],
       lambda i: f"ReadShape.blockCheck ({i})", lambda i: f"ReadShapeFacts.chunk_{i:03}")
