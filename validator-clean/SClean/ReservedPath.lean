import SClean.ReservedRows

/-!
[inferred] The placed image's semantic reserved-register contract composes
along any actual instruction list. This final-state fact does not need an
assumed ABI or an assumed decoded runner.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge reserved ABI fields from the actual cleaned path.
-/
namespace SClean.ReservedPath
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Final (source target : Arm64.State) : Prop :=
  target.sp = source.sp ∧ target.x 6 = source.x 6 ∧ target.x 18 = source.x 18 ∧ target.x 29 = source.x 29 ∧
    ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → target.v r = source.v r

theorem execute (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (reserved : ∀ instruction ∈ instructions, ReservedInstruction instruction) : Final source.machine (Word.execute instructions source).machine := by
  induction instructions generalizing source with
  | nil => exact ⟨rfl,rfl,rfl,rfl,fun _ _ _ => rfl⟩
  | cons instruction tail ih =>
    have first := reserved instruction (by simp) source.machine
    have rest := ih (Word.exec instruction source) (fun candidate member => reserved candidate (List.mem_cons_of_mem instruction member))
    exact ⟨rest.1.trans first.1,rest.2.1.trans first.2.1,rest.2.2.1.trans first.2.2.1,rest.2.2.2.1.trans first.2.2.2.1,
      fun r lower upper => (rest.2.2.2.2 r lower upper).trans (first.2.2.2.2 r lower upper)⟩

theorem clean (instructions : List Arm64.Instr) (source : FragmentV1Machine.State) (located : Word.Located cleanImage instructions source) :
    Final source.machine (Word.execute instructions source).machine := by
  apply execute instructions source
  intro instruction member
  exact clean_placement.2.2.2.2.2.2.2.2.2.2.1 instruction (Word.located_member cleanImage instructions source located instruction member)

#print axioms clean
end SClean.ReservedPath
