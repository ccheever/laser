import SDscan.Split.HelperIdent.ContextAdr
import SDscan.Split.HelperIdent.ContextLoad
import SDscan.Split.HelperIdent.ContextStore

/-! [inferred] All unchanged source words preserve the contextual pair.
The actual source's typed control edge supplies the next physical coordinate.
-- @ref LLP 0002.003#34-producers — assemble unchanged arithmetic, control and memory steps.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem ordinary_successor (run : Run 0) (index point : Nat) (source : FragmentV1Machine.State)
    (typed : Typing.At (Typing.environment run) index source) (pointBound : point < 4359)
    (after : (Arm64.exec (Typing.instruction index) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*point))
    (f : Facts index) (notGate : gate index = false) (notAt : atCall index = false) : point ∈ (row index).next := by
  have checked := Typing.row_checked index typed.bound typed.reached
  have next := Typing.actual_successor (Typing.environment run) index point typed.bound pointBound source.machine
    (Typing.instruction index) (Typing.row index) typed.registers checked.2.2.2.2.2.1
    (fun j member => (checked.2.2.2.2.2.2.2 j (checked.2.2.2.2.2.2.1 j member)).1)
    typed.pc after (Typing.host_outside run)
  have member := checked.2.2.2.2.2.2.1 point next
  have nextEq := f.nextEq
  simp only [Contextual.next,notGate,notAt,Bool.false_eq_true,↓reduceIte] at nextEq
  rw [nextEq]
  exact member

theorem ordinary_step (run : Run 0) (index point : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (notGate : gate index = false) (notAt : atCall index = false)
    (scope : FrameScope.Primitive run.a.frames (Typing.instruction index) source)
    (reads : ReadScope.Primitive run.a (Typing.instruction index) source)
    (safe : ∀ event ∈ Lower.accesses (Typing.instruction index) source.machine, AccessAllowed source event)
    (successor : point ∈ (row index).next)
    (pc : (Arm64.exec (Typing.instruction index) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*point)) :
    Pair run point (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target) ∧
    Word.Safe [Typing.instruction index] target ∧ Word.Located localImage [Typing.instruction index] target := by
  cases instr : Typing.instruction index with
  | adr page rd off =>
    simpa only [instr] using adr_step run index point bound reached source target pair notGate notAt page rd off instr successor pc
  | memory load size rt rn mode =>
    cases load with
    | true =>
      have result := load_step run index point bound reached source target pair notGate notAt size rt rn mode instr
        (by rw [←instr]; exact scope) (by rw [←instr]; exact reads) (by rw [←instr]; exact safe) successor pc
      simpa only [instr] using result
    | false =>
      have result := store_step run index point bound reached source target pair notGate notAt size rt rn mode instr
        (by rw [←instr]; exact scope) (by rw [←instr]; exact safe) successor pc
      simpa only [instr] using result
  | _ =>
    first
    | (simpa only [instr] using pure_step run index point bound reached source target pair notGate notAt (by rw [instr]; rfl) successor pc)
    | (simpa only [instr] using control_step run index point bound reached source target pair notGate notAt (by rw [instr]; rfl) successor pc)
    | (exfalso
       obtain ⟨summary,shape⟩ := ordinary_effect index (facts index bound reached) notGate notAt
       rw [instr] at shape
       simp [SPromote.Static.effects] at shape)

#print axioms ordinary_step
end SDscan.Split.HelperIdent.Contextual
