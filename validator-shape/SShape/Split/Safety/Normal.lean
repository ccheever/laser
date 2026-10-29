import SShape.Split.Safety.Frames

/-!
[inferred] Outside the five fused CFGs, the projection emits one relocated
instruction. The exact word and physical growth follow the frozen checker.
-- @ref LLP 0002.003#34-producers — expose the ordinary single-instruction recipe.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

def Normal (i : Nat) : Prop := Certificate.macroAt i = none ∧ ¬(76 ≤ i ∧ i < 91)

theorem normal_recipe (i : Nat) (bound : i < 4419) (normal : Normal i) :
    Certificate.emitted i = [Certificate.target (Certificate.point i)] ∧
    Certificate.target (Certificate.point i) = Checker.relocated i ∧
    Certificate.point (i+1) = Certificate.point i+1 ∧ Certificate.point i < 4359 := by
  have checked := Sound.checked i bound
  simp only [Checker.check,Bool.and_eq_true,decide_eq_true_eq] at checked
  have guard : (76 ≤ i && i < 91) = false := by
    apply Bool.eq_false_iff.mpr
    intro yes
    simp only [Bool.and_eq_true,decide_eq_true_eq] at yes
    exact normal.2 yes
  have width : Checker.physicalWidth i = true := by
    unfold Checker.physicalWidth
    simp only [guard,normal.1,Bool.false_eq_true,↓reduceIte]
  have emission : Checker.expectedEmissions i = [Certificate.point i] := by
    unfold Checker.expectedEmissions
    simp only [guard,normal.1,Bool.false_eq_true,↓reduceIte]
  have shape := checked.1.1.1.1
  have emissions := checked.1.1.1.2
  have target := checked.2
  have physical : (Certificate.row i).width = true := shape.2.2.1.trans width
  have values : (Certificate.row i).emissions = [Certificate.point i] := shape.2.2.2.2.2.1.trans emission
  refine ⟨?_,?_,?_,?_⟩
  · simp only [Certificate.emitted,values,List.map_cons,List.map_nil]
  · simpa only [normal.1,normal.2,Option.isSome_none,guard,Bool.false_eq_true,↓reduceIte,decide_eq_true_eq] using target
  · simpa only [physical,↓reduceIte] using shape.2.2.2.2.1
  · exact of_decide_eq_true (List.all_eq_true.mp emissions (Certificate.point i) (by rw [values]; simp))

theorem normal_project (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (normal : Normal i) (related : Related run i source target) (rest : List Instr) :
    project (Certificate.source i::rest) source =
      Certificate.target (Certificate.point i)::project rest (Word.exec (Certificate.source i) source) := by
  have base : source.entry.input.imageBase = run.a.imageBase := by rw [related.heap.sourceEntry]; rfl
  have index := sourceIndex_of_pc source i bound (by rw [base]; exact related.sourcePC)
  rw [project,index,(normal_recipe i bound normal).1]
  rfl

end SShape.Split.Safety
