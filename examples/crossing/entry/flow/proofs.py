"""LLP 0049.017.013.002. Fresh modules under one pinned Lean invocation environment."""
from pathlib import Path
import os
import subprocess as sp
import time

from graph import require

AX = " depends on axioms: [propext, Classical.choice, Quot.sound]"
LIMIT = "set_option maxRecDepth 8192\nset_option maxHeartbeats 4000000\n"


def compile_lean(out, name, body, claims=(), reject=None):
    path = out / (name + ".lean")
    path.write_text(body)
    start = time.monotonic()
    p = sp.run(["lean", "-M", "2048", "-j2", "-DwarningAsError=true",
                "-o", name + ".olean", path.name], cwd=out, capture_output=True,
               text=True, timeout=60, env=dict(os.environ, LEAN_PATH=str(out)))
    elapsed = time.monotonic()-start
    (out / (name + ".log")).write_text(p.stdout+p.stderr)
    if reject:
        require(p.returncode and reject in p.stdout, f"expected refusal {reject}")
    else:
        expected = ["'Laser.Entry." + n + "'" +
                    (" depends on axioms: [propext]" if n.endswith(".fragmentBudget") else AX)
                    for n in claims]
        require(not p.returncode and p.stdout.splitlines() == expected and not p.stderr,
                f"proof {name}: {(p.stdout+p.stderr)[:900]}")
    print(name, round(elapsed, 3), flush=True)


def prepare(out, path, selections):
    parts = []
    for proof, row in selections:
        common, marker, rest = proof.partition("def params :")
        # Only package the generated theorem. Kernel declarations
        # below check its signature, words and actual interpretation.
        require(marker and proof.count(marker)==1, "missing or ambiguous section")
        require(rest.endswith("end Laser.Entry\n"), "entry module")
        parts.append((common, marker + rest.removesuffix("end Laser.Entry\n")))
    base = max((p[0] for p in parts), key=len)
    extension = (path / "commute.lean").read_text()
    for common, _ in parts:
        require(common == base or common + extension == base, "different semantics")
    if not base.endswith(extension):
        # Exact-only graphs still use the event relation for framing.
        base += extension
    compile_lean(out, "Base", base+"end Laser.Entry\n")
    compile_lean(out, "Flow", Path(__file__).with_name("Flow.lean").read_text())
    for i, (_, body) in enumerate(parts):
        name = f"Leaf{i}"
        text = f"import Base\n{LIMIT}namespace Laser.Entry.{name}\n{body}end Laser.Entry.{name}\n"
        claims = [name+".fragmentBudget"] if len(selections[i][1]["words"]) > 256 else []
        compile_lean(out, name, text, [*claims, "projection", name+".equivalent"])


def library(rows):
    imports = "import Flow\n" + "".join(f"import Leaf{i}\n" for i in range(len(rows)))
    code = imports+LIMIT+"namespace Laser.Entry.Flow\n"
    for i, row in enumerate(rows):
        name = f"Leaf{i}"
        relaxed = row["model"] == "commuting-u32-trace"
        require(relaxed or row["model"] == "ranges-u32-trace", "unsupported theorem shape")
        expr = f"({name}.equivalent r high m).2.2"
        evidence = f"⟨fun h => by contradiction, {expr}⟩" if relaxed else f"ordered {expr}"
        if relaxed:
            n = row["commute"]["range"]
            code += f"""example : {name}.scope = Commute.forRange [.view 0 true, .scalar 1]
    0 0 {n} {name}.ranges := rfl
"""
        code += f"""example : {name}.params = [.view 0 true, .scalar 1] := rfl
example : {name}.words = {row["words"]} := by decide +kernel
example : {name}.lengthSlot = some 1 := rfl
def portable{i} := Ranges.sourceFor [.view 0 true, .scalar 1] 0 {name}.ranges
  {name}.epilogue {name}.results
def decoded{i} := (decodeAll {row["words"]}).bind
  (Ranges.assemble {name}.byValue {str(relaxed).lower()} [.view 0 true, .scalar 1] 0
    {name}.ranges {name}.results.length {row["clobbers"]})
example : {name}.source = portable{i} := rfl
example : {name}.actual = decoded{i} := rfl
def bound{i} : Leaf where
  relaxed := {str(relaxed).lower()}
  ref r m := do (← portable{i}).sourceRun 1 (low r) m
  impl r high m := do (← portable{i}).machineRun (← decoded{i}) 1 r high m
  checked r high m := by
    change Match {str(relaxed).lower()} (low r ({name}.lengthSlot.getD 0)).toNat _ _
    exact {evidence}
"""
    code += "def catalog : Library\n" + "".join(f"  | {i} => bound{i}\n" for i in range(len(rows)))
    return code+"  | _ => bound0\n"


def check(out, name, rows, graph):
    # All IDs in both input graphs have already been resolved against
    # this closed list. Assert the ID bound in the kernel as well.
    prelude = library(rows)
    checks = f"""def known : Node → Bool
  | .call _ id _ _ _ => ({sorted(graph.slots.values())} : List Nat).contains id
  | _ => true
theorem members : source.all known && plan.all known := by decide +kernel
"""
    code = prelude + graph.proof() + checks + "end Laser.Entry.Flow\n"
    compile_lean(out, name, code, ["Flow.verified"])
    return code
