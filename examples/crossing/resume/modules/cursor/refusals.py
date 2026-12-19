"""Exercise Route.check without executing any changed image."""
# @ref LLP 0049.017.010.003#moving-machine-control-flow
import json
from pathlib import Path
import tempfile

from check import compile_lean, run
from typed.proof import replace


# @ref LLP 0050.001.006#implementation-decision — stale local imports.
def changed_inputs(folder, capture, check):
    # Never change the actual proof or load an altered object.
    with tempfile.TemporaryDirectory() as scratch:
        root = Path(scratch)
        source, obj = root/"Choices.lean", root/"Choices.olean"
        # @ref LLP 0050.001.008#second-review — Choices depends on
        # ArmBlock through several imports. Leave both old objects.
        core = root/"ArmBlock.lean"
        for p in (source,obj,core,root/"ArmBlock.olean"):
            p.write_bytes((folder/p.name).read_bytes())
        snapshot = capture(root)
        check(root,snapshot)
        for p, replacement in [
                (source,replace(source.read_text(),"theorem savedValues","theorem renamed").encode()),
                (obj,(folder/"Values.olean").read_bytes()),
                (core,replace(core.read_text(),"def W (x : Nat) := x % 4294967296",
                              "def W (x : Nat) := x % 256").encode())]:
            p.write_bytes(replacement)
            try:
                check(root,snapshot)
            except ValueError as e:
                if e.args != (("changed proof inputs",[p.name]),):
                    raise
            else:
                raise ValueError(f"accepted changed {p.name}")
            if p == core:
                rebuild_width(folder,replacement)
            p.write_bytes((folder/p.name).read_bytes())
        check(root,snapshot)


def rebuild_width(folder,changed):
    # Start only after the stale pair has been refused. An actual
    # transitive import must see the change and recover on repair.
    for source,wrong in [(changed,True),((folder/"ArmBlock.lean").read_bytes(),False)]:
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            (root/"ArmBlock.lean").write_bytes(source)
            (root/"Frame.lean").write_bytes((folder/"Frame.lean").read_bytes())
            (root/"Pin.lean").write_text(
                "import Frame\nexample : ArmBlock.W 256 = 256 := by decide +kernel\n")
            compile_lean(root,"ArmBlock")
            compile_lean(root,"Frame")
            compile_lean(root,"Pin",rejection="Pin.lean:2:" if wrong else None)


def controls(w, queries):
    source = (w/"flags.lsrm").read_text()
    query = queries["flags"][0].copy()
    path = w/"wrong.lsrm"
    query[query.index(w/"flags.lsrm")] = path
    lines = ["import PlacedWalk", "open ArmBlock PCs.Machine", "set_option maxRecDepth 4096",
             "set_option maxHeartbeats 1500000",
             f"def baseImage : Words := {queries['k000'][1]['words']}"]
    for old, new in [
        ("b.eq final", "b.ne final"),
        ("subs left,left,#1", "subs left,left,#2"),
        ("[widths,x13]", "[widths,x9]"),
        ("str w9,[pcs],#(sizeof(Slot))", "add pcs,pcs,#4"),
        ("str w9,[pcs],#(sizeof(Slot))", "str w10,[pcs],#4"),
        ("b.lo bad", "b.lo bad\n\t\tcbz w9,saved"),
        ("b.hs done", "b.hs bad"),
        ("b.lo loop", "b.lo final"),
        ("cmp w13,#0", "cmp w10,#0"),
        ("[code,x9]", "[code,x10]"),
    ]:
        changed = replace(source, old, new)
        if old == "b.lo bad":
            changed = replace(changed, "\t\tadd w9,w9,w13", "\tsaved:\n\t\tadd w9,w9,w13")
        path.write_text(changed)
        words = json.loads(run(*query))["words"]
        lines.append(f"-- {old} replaced by {new.splitlines()}")
        lines.append(f"example : Route.check baseImage {words} = false := by decide +kernel")
        # The alternate index already has an independently certified base.
        if old == "[code,x9]":
            saved = queries["k010"][1]["words"]
            lines.append(f"example : Route.check {saved} {words} = true := by decide +kernel")
    # A misspelled exit still denotes a real destination. Inspection
    # cannot know that both copies are supposed to continue scanning.
    query = queries["twice"][0].copy()
    query[query.index(w/"twice.lsrm")] = path
    original = (w/"twice.lsrm").read_text()
    twice = queries["twice"][1]["words"]
    for old,new in [("more: loop","more: success"),("b.lo reject","b.hi reject")]:
        path.write_text(replace(original,old,new))
        words = json.loads(run(*query))["words"]
        lines.append(f"example : Route.check {twice} {words} = false := by decide +kernel")
    flags = queries["flags"][1]["words"]
    lines.extend([
        f"example : fetch {flags} 15 = some (.act (.subs32 11 11 1)) := by decide +kernel",
        f"example : fetch {flags} 16 = some (.branch .eq 22) := by decide +kernel",
        f"example : Route.check {flags} baseImage = false := by decide +kernel",
        "example : Route.check baseImage baseImage 1 = false := by decide +kernel",
        "example : Route.check baseImage baseImage 1024 1 = false := by decide +kernel",
    ])
    # Scratch at the previous end, or a result slot just past it.
    for dst, slot in [(1047,8192),(2048,4192)]:
        env = f"⟨4096,fun _ => none,{slot}⟩"
        for name in ("k000", "capacity", "flags", "moved"):
            words = queries[name][1]["words"]
            neg = "" if name == "k000" else "¬ "
            lines.append(f"example : {neg}Apart {words} ⟨{dst},1⟩ {env} := by")
            lines.append("  unfold Apart Laser.Edit.K.Product.separate; decide +kernel")
    (w/"proof"/"Wrong.lean").write_text("\n".join(lines)+"\n")
    compile_lean(w/"proof", "Wrong")
