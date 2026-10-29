import SClean.Position
import SPromote.SummarySound
import Validator.Lower.FragmentV1.Execution

/-!
[inferred] Checked typed write sets frame a register across an actual ISA
instruction list. Reject memory writeback explicitly; a write-set omission
alone would not justify that framing property.
-- @ref LLP 0002.003#34-producers — carry a guarded pool index across concrete intervening instructions.
-/
namespace SClean.RegisterPath
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def noWriteback : Arm64.Instr → Bool
  | .memory _ _ _ _ (.pre _) | .memory _ _ _ _ (.post _) => false
  | _ => true

def keeps (register : Nat) (instruction : Arm64.Instr) : Bool :=
  noWriteback instruction && match SPromote.Static.effects instruction with
    | none => false
    | some effects => !effects.definitions.contains register

theorem no_writeback (instruction : Arm64.Instr) (checked : noWriteback instruction = true) :
    SPromote.SummarySound.NoWriteback instruction := by
  cases instruction with
  | memory load size rt rn address => cases address <;> first | trivial | contradiction
  | _ => trivial

theorem one (instruction : Arm64.Instr) (register : Fin 31) (source : Arm64.State)
    (checked : keeps register.val instruction = true) :
    (Arm64.exec instruction source).x register = source.x register := by
  simp only [keeps,Bool.and_eq_true] at checked
  cases found : SPromote.Static.effects instruction with
  | none => simp only [found] at checked; cases checked.2
  | some effects =>
    simp only [found] at checked
    have absent : register.val ∉ effects.definitions := by
      intro member
      have present := List.contains_iff_mem.mpr member
      rw [present] at checked
      cases checked.2
    exact SPromote.SummarySound.register_frame instruction effects found (no_writeback instruction checked.1) source register absent

theorem execute (instructions : List Arm64.Instr) (register : Fin 31) (source : FragmentV1Machine.State)
    (checked : instructions.all (keeps register.val) = true) :
    (Word.execute instructions source).machine.x register = source.machine.x register := by
  induction instructions generalizing source with
  | nil => rfl
  | cons instruction rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    exact (ih (Word.exec instruction source) checked.2).trans (one instruction register source.machine checked.1)

theorem lower (instructions : List Arm64.Instr) (register : Fin 31) (source : Arm64.State)
    (checked : instructions.all (keeps register.val) = true) :
    (Lower.execList instructions source).x register = source.x register := by
  induction instructions generalizing source with
  | nil => rfl
  | cons instruction rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    exact (ih (Arm64.exec instruction source) checked.2).trans (one instruction register source checked.1)

#print axioms execute
#print axioms lower
end SClean.RegisterPath
