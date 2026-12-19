"""Reuse the generic part of the word checker without importing a different image."""
from pathlib import Path
import shutil

from check import BASE, LEAN, compile_lean

HERE = Path(__file__).parent
ENTRY = BASE.parent/"entry"


def generic(w):
    for name in ("ArmBlock", "Frame"):
        shutil.copy(ENTRY/(name+".lean"), w)
    portable = LEAN.parents[1]/"crates/laser-cli/src/prove_asm/entry/portable.lean"

    def part(name, start, stop):
        text = (ENTRY/(name+".lean")).read_text()
        return text[text.index(start):text.index(stop, text.index(start))]

    # Copy complete declarations verbatim. Omit specializations to the
    # word-only quotation, which cannot represent this procedure's inputs.
    source = [
        "import Frame", portable.read_text(), "namespace Laser.Portable",
        part("Names","abbrev Writes","def walk"),
        part("Names","def applyWrites","def prependWrites"),
        "end Laser.Portable", "open Laser.Portable",
        part("ArmEdit","namespace ArmBlock.Edit","theorem replay_result"),
        part("ArmEdit","def SlotFor","abbrev Slot"), "end ArmBlock.Edit",
        "namespace ArmBlock.Wide", part("Wide","def publish","def returned"),
        "end ArmBlock.Wide",
    ]
    (w/"ArmEdit.lean").write_text("\n".join(source))


def prepare(w):
    generic(w)
    for name in ("ArmBlock", "Frame", "ArmEdit"):
        compile_lean(w, name)
    # @ref LLP 0049.017.011#forwarding-facts-through-edits
    shutil.copy(ENTRY/"ForwardReads.lean", w)
    compile_lean(w, "ForwardReads")
    for name in ("Route", "FlagsLink", "MatchOps", "Routes", "RouteTests", "Move"):
        shutil.copy(ENTRY/(name+".lean"), w)
        compile_lean(w, name, "ArmBlock.Route.returned" if name=="Move" else None)

    for name in ("Observation", "Values", "SameEffects", "CarryValues", "ValueTests"):
        shutil.copy(ENTRY/(name+".lean"), w)
        compile_lean(w, name, "ArmBlock.Values.returned" if name=="SameEffects" else None)


def replay(w, trial, spec):
    from check import AXIOMS
    from typed.proof import query, renamed, replay as source
    source(w, trial)
    prepare(w)
    q = renamed(query(spec, ["walk.walk"]), "Authored")
    (w/"Walk.lean").write_text("import LaserCheck.EditProduct\n"+q)
    compile_lean(w, "Walk")
    shutil.copy(HERE/"ByteAccess.lean", w)
    compile_lean(w, "ByteAccess")
    shutil.copy(HERE/"MoveBytes.lean", w)
    compile_lean(w, "MoveBytes", "ArmBlock.Route.published")
    shutil.copy(HERE/"ValueBytes.lean", w)
    compile_lean(w, "ValueBytes", "ArmBlock.Values.published")
    for name, facts in [
        ("WalkSource", "supplied rejected"), ("Field", ""), ("Schedule", ""),
        ("Steps", ""), ("Advance", ""), ("RunWalk", ""),
        ("LinkedWalk", "arbitrary decoder"), ("Controls", ""), ("Relayout", "transfer reassign"),
        ("PlacedWalk", "protects"),
    ]:
        shutil.copy(HERE/(name+".lean"), w)
        compile_lean(w, name, {"PCs.Machine."+f:AXIOMS for f in facts.split()})
