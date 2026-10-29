import SClean.Split.Memory.Cleanup.OrdinaryCases

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.

 [inferred] Successful paired checks expose their two actual ordinary runs.
-- @ref LLP 0002.003#34-producers — reuse accepted instruction effects locally.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem paired_runs (instruction : Instr) (next : Option Instr) (values result : Symbolic.Pair)
    (checked : Symbolic.pairedOrdinary instruction next values = some result) :
    ∃ left right, Symbolic.ordinary instruction values.source = some left ∧ Symbolic.optional next values.target = some right := by
  unfold Symbolic.pairedOrdinary at checked
  cases left : Symbolic.ordinary instruction values.source with
  | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
  | some source =>
    cases right : Symbolic.optional next values.target with
    | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
    | some target => exact ⟨source,target,rfl,rfl⟩

theorem private_operation (load : Bool) (size : Size) (rt : Reg) (offset : Addr)
    (values next : Nat → Term)
    (checked : Symbolic.ordinary (.memory load size rt 6 (.offset offset)) values = some next) :
    ∃ register : Fin 31, ∃ slot : Fin 3238,
      size = .x ∧ rt = Recipe.reg register ∧ offset = BitVec.ofNat 64 (8*slot.val) := by
  rcases ordinary_cases _ values next checked with ⟨operation,equal⟩ | ⟨action,compiled⟩
  · cases operation with
    | store input slot => cases load <;> cases equal; exact ⟨input,slot,rfl,rfl,rfl⟩
    | load destination slot => cases load <;> cases equal; exact ⟨destination,slot,rfl,rfl,rfl⟩
    | move destination input => cases equal
  · simp only [Scalar.compile] at compiled; contradiction

#print axioms private_operation
end SClean.Split.Memory.Cleanup
