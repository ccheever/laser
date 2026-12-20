"""Instantiate the continuous-run checks in a Build*.Client namespace."""

# Each declaration asks Lean to lift the original symbolic cut under
# the new instruction policy. No exit address, register or history can
# be supplied by the generator instead of checking the linked words.
BLOCKS = [
    ("split", 0, 4, "enter", "cut"),
    ("begin", 8, 3, "tiny.start", "short.enter"),
    ("small", 11, 6, "tiny.body", "short.step"),
    ("probe", 20, 10, "probe", "leading"),
    ("start", 62, 8, "fast.groups.start", "block.group.entry"),
    ("head", 76, 5, "fast.groups.head", "block.group.guard"),
    ("check", 163, 6, "fast.groups.check", "block.group.compare"),
    ("back", 70, 6, "fast.groups.back", "block.group.edge"),
    ("suffix", 30, 5, "fast.rest.setup", "block.suffix.enter"),
    ("lap", 35, 11, "fast.rest.body", "block.suffix.step"),
    ("retry", 169, 1, "fast.retry.init", "block.scan.enter"),
    ("scan", 170, 6, "fast.retry.step", "block.scan.loop"),
]

OPEN = {
    "split": "unfold Producer.initial",
    "probe": "unfold Producer.precheck\n  dsimp only",
    "lap": "unfold Remainder.lap\n  dsimp only",
    "check": """unfold Envelope.choose
  dsimp only
  rw [apply_ite (BitVec.ofNat 64), apply_ite (fun d => Outcome.done _ d _),apply_ite some]""",
}

# The proposed reports are checked against both instruction policies,
# including their register state after return.
WRITERS = [
    ("badWidth", 2, 4, "0x100000000", "(change r 8 w)"),
    ("good", 17, 3, "0", "r"),
    ("bounds", 46, 4, None, None),
    ("zero", 50, 4, "0x200000000", "(change r 8 w)"),
    ("short", 54, 3, "(r 10)", "r"),
    ("one", 57, 5, "((1 : Word) &&& ~~~((0xffff : Word) <<< (32 : Nat))) ||| ((2 : Word) <<< (32 : Nat))",
     "(change (change r 8 1) 8 w)"),
    ("found", 177, 4, "r 16-r 14", "(change r 8 w)"),
    ("late", 181, 3, "r 13", "r"),
]


def lifted():
    source = """
namespace Lifted
open Route Lap Splice
set_option maxHeartbeats 4500000
set_option maxRecDepth 16000
"""
    for name, i, n, path, rule in BLOCKS:
        extra = OPEN[name] + "\n  " if name in OPEN else ""
        source += f"""
theorem step_{name} (ok : Producer.Checked (Mapped.site images.validator)) :
    follows images.validator {i} {n} (Mapped.site images.validator).{path} := by
  intro s l q n
  rw [ok.{rule}]
  {extra}repeat' first | apply arrive | apply fork
  all_goals first | rfl | decide +kernel | omega
"""
    for name, i, n, word, regs in WRITERS:
        source += f"""
theorem exit_{name} : returns images.validator {i} {n} := by
  intro r m
"""
        if word is None:
            source += """
  refine ⟨Slot.emitted r m (r 10) (r 9),
    [(r 3+8+4,low (r 9)),(r 3+8,low (r 10)),(r 3+0+4,0),(r 3+0,0)],rfl,rfl,?_⟩
  intro s old q n
  let l := Framed.save ⟨m,old⟩ (r 3+0) 0
  refine Eq.trans (b:=some (.done (change r 0 0) (r 30)
    ⟨put (put l.mem (r 3+8) (low (r 10))) (r 3+8+4) (low (r 9)),
      .write (r 3+8+4) (low (r 9)) :: .write (r 3+8) (low (r 10)) :: l.events⟩,q)) ?_ ?_
  · rfl
  · rfl
"""
        else:
            source += f"""
  let w : Word := {word}
  let t := {regs}
  refine ⟨Returned.emitted t m w,Returned.cells (r 3) w,rfl,rfl,?_⟩
  intro s old q n
  exact Eq.trans (b:=(Returned.returns t ⟨m,old⟩ w).map (·,q)) (by rfl) (by rfl)
"""
    arguments = [f"step_{name} bundle.checker" for name, *_ in BLOCKS]
    arguments.extend(f"exit_{name}" for name, *_ in WRITERS)
    source += """
theorem connected : Network.Checked images.validator :=
  ⟨by decide +kernel,by decide,by decide +kernel,rfl,
    """ + ",\n    ".join(arguments) + """⟩
#print axioms connected

theorem everyWidth {r : Regs} (layout : Regions.Layout r) (l : Log) :
    ∃ out, Network.Report images r l out :=
  Network.allWidths connected bundle layout l
#print axioms everyWidth

theorem throughCaller {r : Regs} {l : Log} (layout : Regions.Layout r)
    (domain : Network.Supported r l.mem) (v : Lanes.Values) :
    Returned.Covered (Network.body images.validator v) images r l :=
  Network.call bundle connected layout domain v
#print axioms throughCaller
#guard Paths.passes images.validator
#guard Paths.failures images.validator
#guard Paths.changed images.validator
#guard Paths.precedence images.validator
#guard Paths.noRead images.validator
#guard Paths.boundary images.validator 3 && Paths.boundary images.validator 4
end Lifted
"""
    return source
