import STune.Split.Values.StepEquations
import STune.Split.Values.Equality

/-!
[inferred] A successful syntactic memory check exposes exactly one shared
address term and, for stores, one checked payload equality.
-- @ref LLP 0002.003#34-producers — separate checker calculations from machine semantics.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem memory_checked (index : Nat) (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (other : Bool) (width : Arm64.Size) (dst base : Reg) (addr : Address) (values result : Symbolic.Pair)
    (checked : Replay.memory index load size rt rn mode other width dst base addr values = some result) :
    other = load ∧ width = size ∧ ∃ term,
      Symbolic.address rn mode values.source = some term ∧ Symbolic.address base addr values.target = some term ∧
      (load = false → read values.source rt = read values.target dst) ∧
      result = (if load then ⟨Replay.update values.source rt.toNat (Replay.atom 2 index 0),
        Replay.update values.target dst.toNat (Replay.atom 2 index 0)⟩ else values) := by
  by_cases sameLoad : load = other
  · subst other
    by_cases sameWidth : size = width
    · subst width
      have loadSelf : (load != load) = false := by cases load <;> rfl
      have sizeSelf : (size != size) = false := by cases size <;> rfl
      simp only [Replay.memory,loadSelf,sizeSelf,Bool.false_or,Bool.false_eq_true,↓reduceIte] at checked
      cases left : Symbolic.address rn mode values.source with
      | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
      | some term =>
        cases right : Symbolic.address base addr values.target with
        | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
        | some other =>
          simp only [left,right,Bind.bind,Option.bind] at checked
          by_cases same : term = other
          · subst other
            have self : (term != term) = false := by simp
            simp only [self,Bool.false_eq_true,↓reduceIte] at checked
            refine ⟨rfl,rfl,term,rfl,rfl,?_,?_⟩
            · intro store
              subst load
              simp only [Bool.false_eq_true,↓reduceIte] at checked
              split at checked
              · assumption
              · contradiction
            · cases load with
              | true => exact (Option.some.inj checked).symm
              | false =>
                simp only [Bool.false_eq_true,↓reduceIte] at checked
                split at checked
                · exact (Option.some.inj checked).symm
                · contradiction
          · have different : (term != other) = true := bne_iff_ne.mpr same
            simp only [different,↓reduceIte] at checked
            contradiction
    · have different : (size != width) = true := bne_iff_ne.mpr sameWidth
      simp only [Replay.memory,different,Bool.or_true,↓reduceIte] at checked
      contradiction
  · have different : (load != other) = true := bne_iff_ne.mpr sameLoad
    simp only [Replay.memory,different,Bool.true_or,↓reduceIte] at checked
    contradiction

#print axioms memory_checked
end STune.Split.Values
