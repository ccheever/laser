import Layout.FrameGuards
import Layout.UseChecker

-- @ref LLP 0002.003#34-producers — [inferred] distinguish guards discharged by finite frame checks from guards still requiring provenance.
namespace Layout.AddressUse
open Validator Arm64

def checkStaticGuard (f : FrameSpec) (i : Instr) (rule : Rule) : Bool :=
  match rule with
  | .pure | .jump | .ret | .condition | .poolAdd => true
  | .save | .restore => match i with
    | .memory _ _ _ _ (.offset off) => f.slots.contains off.toNat
    | _ => false
  | .load | .store => match i with
    | .memory _ size _ rn (.offset off) => rn == 6 && f.access off.toNat size.bytes
    | _ => false
  | _ => false

theorem static_guard_sound (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (f : FrameSpec) (frame : Addr) (placed : FramePlacement p f frame) (valid : f.check = true)
    (i j : Instr) (rule : Rule) (s t : Arm64.State) (atFrame : s.readX 6 = frame)
    (checked : checkStaticGuard f i rule = true) : Guards p resume i j rule s t := by
  cases rule <;> dsimp only [checkStaticGuard] at checked
  case pure => trivial
  case jump => cases i <;> cases j <;> trivial
  case ret => cases i <;> cases j <;> trivial
  case condition => cases i <;> cases j <;> trivial
  case poolAdd => cases i <;> cases j <;> trivial
  all_goals first | contradiction | skip
  all_goals split at checked <;> simp only [Bool.false_eq_true, Bool.and_eq_true,
    beq_iff_eq, List.contains_iff_mem] at checked
  · have member := placed.slot_member p f frame _ checked
    dsimp only [Guards]
    rw [atFrame]
    simpa using member
  · have member := placed.slot_member p f frame _ checked
    dsimp only [Guards]
    rw [atFrame]
    simpa using member
  · obtain ⟨rfl, checked⟩ := checked
    have inside := placed.load_guard p f frame _ _ checked
    dsimp only [Guards]
    rw [show s.readX 6 true = frame from atFrame]
    simpa using inside
  · obtain ⟨rfl, checked⟩ := checked
    have outside := placed.store_guard p f frame valid _ _ checked
    dsimp only [Guards]
    rw [show s.readX 6 true = frame from atFrame]
    simpa using outside

end Layout.AddressUse
