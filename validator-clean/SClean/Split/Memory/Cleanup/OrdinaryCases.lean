import SClean.Split.Memory.Cleanup.Semantic
import SClean.SafetyShape
import SClean.PrivateFrame
import SPromote.PrivateOrigins
import SPromote.AdrBoundary

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Successful ordinary interpretation is either an actual bounded
private copy or a pure compiled scalar instruction. This classification is
semantic infrastructure shared by local value, memory, and origin invariants.
-- @ref LLP 0002.003#34-producers — expose actual effects of accepted ordinary rows.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem ordinary_cases (instruction : Instr) (values next : Nat → Term)
    (checked : Symbolic.ordinary instruction values = some next) :
    (∃ operation : SPromote.CopyMachine.Copy 3238, instruction = operation.instruction) ∨
      (∃ action, Scalar.compile instruction values = some action) := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rename_i load rt offset
    split at checked
    · rename_i validCopy
      let register : Fin 31 := ⟨rt.toNat,validCopy.2.2⟩
      let slot : Fin 3238 := ⟨offset.toNat/8,by have := validCopy.2.1; omega⟩
      have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; have := validCopy.1; omega
      have offsetEq : BitVec.ofNat 64 (8*slot.val) = offset := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      have registerEq : Recipe.reg register = rt := by
        apply BitVec.eq_of_toNat_eq
        rw [Recipe.reg_toNat]
      cases load with
      | false => exact Or.inl ⟨.store register slot,by simp only [SPromote.CopyMachine.Copy.instruction,registerEq,offsetEq]; rfl⟩
      | true => exact Or.inl ⟨.load register slot,by simp only [SPromote.CopyMachine.Copy.instruction,registerEq,offsetEq]; rfl⟩
    · contradiction
  · unfold Symbolic.executeScalar at checked
    cases compiled : Scalar.compile instruction values with
    | none => simp only [compiled,Bind.bind,Option.bind] at checked; contradiction
    | some action => exact Or.inr ⟨action,rfl⟩

theorem scalar_supported (instruction : Instr) (values : Nat → Term) (action : Scalar.Action)
    (compiled : Scalar.compile instruction values = some action) :
    SPromote.PureSound.supported instruction = true := by
  cases instruction <;> simp only [Scalar.compile] at compiled <;> first | contradiction | rfl

theorem scalar_no_stores (instruction : Instr) (values : Nat → Term) (action : Scalar.Action)
    (compiled : Scalar.compile instruction values = some action) : SafetyShape.writes instruction = false := by
  cases instruction <;> simp only [Scalar.compile] at compiled <;> first | contradiction | rfl

theorem scalar_effects (instruction : Instr) (values : Nat → Term) (action : Scalar.Action)
    (compiled : Scalar.compile instruction values = some action) : ∃ summary, SPromote.Static.effects instruction = some summary := by
  cases instruction <;> simp only [Scalar.compile] at compiled <;> first | contradiction | exact ⟨_,rfl⟩

theorem scalar_origins (origin : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (source : Arm64.State) (instruction : Instr) (values : Nat → Term) (action : Scalar.Action)
    (compiled : Scalar.compile instruction values = some action) (pure : PureForms.check instruction = true)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : LinksSound.Holds origin frame facts source) :
    LinksSound.Holds origin frame facts (Arm64.exec instruction source) := by
  obtain ⟨summary,effect⟩ := scalar_effects instruction values action compiled
  exact SPromote.OriginMachine.pure_unchanged origin frame facts instruction summary source
    (scalar_supported instruction values action compiled) effect
    (PureForms.no_link instruction values action summary compiled effect pure).2 names holds

#print axioms ordinary_cases
#print axioms scalar_origins
end SClean.Split.Memory.Cleanup
