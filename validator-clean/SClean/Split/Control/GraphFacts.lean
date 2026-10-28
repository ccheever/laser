import SClean.Split.Control.Entry

/-!
[inferred] The block checker restricts internal successors to the next row.
At the final row the checked table's output equality resets the next block.
-- @ref LLP 0002.003#34-producers — compose rows with checked demand edges and finite block output equalities.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Links.proposal
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem internal_successors (row : Demand.Row) (instruction : Arm64.Instr)
    (internal : Flow.internal row.index instruction = true) :
    Demand.successors row instruction = [(row.context,row.index+1)] := by
  cases instruction with
  | branch link offset => cases internal
  | branchCond condition offset => cases internal
  | testBranch nonzero register bit offset => cases internal
  | branchReg register returned => cases internal
  | compareBranch width nonzero register offset =>
    change ((if Position.kept row.index then
      [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4] else [row.index+1]).map
      (row.context,·)) = [(row.context,row.index+1)]
    cases kept : Position.kept row.index with
    | false => rfl
    | true => change (!Position.kept row.index) = true at internal; rw [kept] at internal; cases internal
  | _ => rfl

theorem Cursor.internal_successor (cursor : Cursor) (inside : cursor.offset+1 < cursor.block.source.size)
    (next : Nat × Nat) (member : next ∈ cursor.row.successors) :
    next = (cursor.block.context,cursor.index+1) := by
  have internal := cursor.internal inside
  have index := cursor.coordinates.2
  have computed := internal_successors cursor.row (Position.source cursor.index) (by rw [index]; exact internal)
  have equal : cursor.row.successors = [(cursor.block.context,cursor.index+1)] :=
    cursor.source_valid.successors.trans (computed.trans (by rw [cursor.coordinates.1,index]))
  have member' : next ∈ [(cursor.block.context,cursor.index+1)] := Eq.mp (congrArg (fun xs => next ∈ xs) equal) member
  exact List.mem_singleton.mp member'

def Cursor.next (cursor : Cursor) (inside : cursor.offset+1 < cursor.block.source.size)
    (after : Tables.State)
    (checked : (cursor.block.source.zipIdx.toList.take (cursor.offset+1)).foldlM (TableFold.rowStep cursor.block)
      (Tables.reify (Tables.keys cursor.block) (Symbolic.initial cursor.block.live)) = some after) : Cursor :=
  {cursor with offset := cursor.offset+1,within := inside,before := after,checkedPrefix := checked}

theorem Cursor.final_check (cursor : Cursor) (last : cursor.offset+1 = cursor.block.source.size)
    (after : Tables.State)
    (checked : (cursor.block.source.zipIdx.toList.take (cursor.offset+1)).foldlM (TableFold.rowStep cursor.block)
      (Tables.reify (Tables.keys cursor.block) (Symbolic.initial cursor.block.live)) = some after) :
    Symbolic.outputCheck cursor.block (Tables.interpret after) = true := by
  obtain ⟨_shape,final,ran,output⟩ := BlockShapeSound.values cursor.block cursor.values
  have whole : cursor.block.source.zipIdx.toList.foldlM (TableFold.rowStep cursor.block)
      (Tables.reify (Tables.keys cursor.block) (Symbolic.initial cursor.block.live)) = some final := by
    rw [Array.foldlM_toList]
    exact ran
  have length : cursor.offset+1 = cursor.block.source.zipIdx.toList.length := by
    simpa only [Array.length_toList,Array.size_zipIdx] using last
  rw [length,List.take_length] at checked
  have same := Option.some.inj (checked.symm.trans whole)
  rw [same]
  exact output

theorem Cursor.output_live (cursor : Cursor) (last : cursor.offset+1 = cursor.block.source.size)
    (run : Run) (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (after : Tables.State)
    (meaning : Meaning run cursor.row.out cursor.targetRow.out (Tables.interpret after) sources target)
    (checked : Symbolic.outputCheck cursor.block (Tables.interpret after) = true) :
    Live run cursor.block.out sources target := by
  have sourceOut := cursor.last_out last
  have targetOut : cursor.targetRow.out = cursor.block.out := by
    rw [cursor.target_out_next]
    unfold Cursor.nextDemand
    rw [if_neg (by rw [cursor.demand_size]; omega)]
  intro placement q member allowed
  obtain ⟨environment,related,_bases⟩ := meaning placement
  have left : Interpretation.Represents (fun q => q ∈ cursor.block.out) (Tables.interpret after).source
      environment run.a.frames (sources placement).machine := by
    intro q member valid
    exact related.1 q (Or.inl (by rw [sourceOut]; exact member)) valid
  have right : Interpretation.Represents (fun q => q ∈ cursor.block.out) (Tables.interpret after).target
      environment run.a.frames target.machine := by
    intro q member valid
    exact related.2 q (Or.inl (by rw [targetOut]; exact member)) valid
  exact ValueInterpretation.output cursor.block (Tables.interpret after) environment run.a.frames
    (sources placement).machine target.machine left right checked q member
    (DataDemand.no_lr q (List.all_eq_true.mp cursor.source_data.2 q (by rw [sourceOut]; exact member))) allowed

theorem meaning_restrict (run : Run) (sourceLive targetLive sourceNext targetNext : List Nat)
    (values : Symbolic.Pair) (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (meaning : Meaning run sourceLive targetLive values sources target)
    (sourceSubset : ∀ q ∈ sourceNext, q ∈ sourceLive) (targetSubset : ∀ q ∈ targetNext, q ∈ targetLive) :
    Meaning run sourceNext targetNext values sources target := by
  intro placement
  obtain ⟨environment,related,bases⟩ := meaning placement
  exact ⟨environment,⟨fun q member valid => related.1 q (member.elim (fun m => Or.inl (sourceSubset q m)) Or.inr) valid,
    fun q member valid => related.2 q (member.elim (fun m => Or.inl (targetSubset q m)) Or.inr) valid⟩,bases⟩

#print axioms Cursor.output_live
end SClean.Split.Control
