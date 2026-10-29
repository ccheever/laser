import SShape.Split.Control.ConditionalFacts

/-! [inferred] Checked live inputs determine the actual conditional edge.
-- @ref LLP 0002.003#34-producers — connect relocated predicates to machine PCs.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem row_conditional (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (off : Addr) (offset : STune.Split.Control.branchOffset (Certificate.source index) = some off) :
    Boundary run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
  have chosen := (ordinary_facts index normal.bound ordinary).2.2.2
  have targetOffset : STune.Split.Control.branchOffset (Certificate.target (point index)) = some (displacement index off) := by
    rw [chosen]; exact relocated_offset index off offset
  obtain ⟨summary,effect⟩ := conditional_effect _ off offset
  have inputs := effect_inputs run index source target normal ordinary summary effect
    (by intro other equal; rw [equal] at offset; contradiction)
    (conditional_keys index normal.bound ordinary off offset summary effect)
  obtain ⟨value,tested⟩ := conditional_predicate _ off source.machine offset
  have targetTested : STune.Split.Control.predicate (Certificate.target (point index)) target.machine = some value := by
    rw [chosen,predicate_relocated,←predicate_inputs _ summary effect source.machine target.machine inputs]
    exact tested
  let next := if value then (BitVec.ofNat 64 (4*index)+off).toNat/4 else index+1
  have member := conditional_successor index ordinary off value offset
  have map := ordinary_successor_coordinate index normal.bound ordinary next member
  have shape := conditional_shape index normal.bound ordinary off offset
  have leftPC := STune.Split.Control.predicate_pc _ source.machine off value offset tested
  have rightPC := STune.Split.Control.predicate_pc _ target.machine _ value targetOffset targetTested
  have left := offset_pc_only _ off offset
  have right := offset_pc_only _ _ targetOffset
  refine ⟨pc_only_heap run index source target heap normal ordinary left right,
    Or.inl ⟨next,successor_bound index normal.bound next member,
      successor_boundary index normal.bound normal.boundary next member,?_,?_,
      pc_only_data run index next source target normal ordinary member left right⟩⟩
  · change (Arm64.exec _ source.machine).pc = _
    rw [leftPC,normal.sourcePC]
    cases value with
    | false => simp only [next,Bool.false_eq_true,↓reduceIte]; bv_omega
    | true => exact source_destination run.a.imageBase index off shape
  · change (Arm64.exec _ target.machine).pc = _
    rw [rightPC,normal.target_point ordinary,map]
    cases value with
    | false =>
      simp only [next,Bool.false_eq_true,↓reduceIte]
      rw [(ordinary_facts index normal.bound ordinary).2.2.1]
      bv_omega
    | true => exact relative_pc run.a.imageBase index off shape

end SShape.Split.Control
