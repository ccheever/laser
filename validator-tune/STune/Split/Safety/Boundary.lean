import STune.Split.Safety.Invariant

/-! [inferred] A reached replay's final symbolic output supplies the next
block's actual common values and Boolean entry claims. The next local table
then starts with a fresh valuation of its fixed input names.
-- @ref LLP 0002.003#34-producers — restart local interpretations only from proved incoming machine facts.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem entry_extras (cursor : Cursor) (zero : cursor.offset = 0) :
    Local.extras cursor.demand.owner cursor.index =
      ((if (Local.tuneBlock cursor.block).flagsEqual then [32] else []) ++ (Local.tuneBlock cursor.block).claims.map Prod.fst,
       if (Local.tuneBlock cursor.block).flagsEqual || !(Local.tuneBlock cursor.block).claims.isEmpty then [32] else []) := by
  unfold Local.extras
  rw [cursor.owner,cursor.blockFound,Option.getD_some]
  have index : cursor.index = cursor.block.start := by simp only [SClean.Split.Control.Cursor.index,zero,Nat.add_zero]
  rw [index,if_pos rfl]

theorem entry_source_extra (cursor : Cursor) (zero : cursor.offset = 0) (q : Nat)
    (member : q ∈ (Local.extras cursor.demand.owner cursor.index).1) : q ∈ cursor.demand.sourceLive := by
  have facts := cursor.facts.sourceNeeds
  simp only [cursor.coordinates.1,cursor.coordinates.2] at facts
  unfold Cursor.demand
  apply facts q
  apply union_member_right
  exact union_member_left _ _ q member

theorem entry_target_extra (cursor : Cursor) (zero : cursor.offset = 0) (q : Nat)
    (member : q ∈ (Local.extras cursor.demand.owner cursor.index).2) : q ∈ cursor.demand.targetLive := by
  have facts := cursor.facts.targetNeeds
  simp only [cursor.coordinates.1,cursor.coordinates.2] at facts
  unfold Cursor.demand
  apply facts q
  apply union_member_right
  exact union_member_left _ _ q member

theorem entry_claim_live (cursor : Cursor) (zero : cursor.offset = 0) (claim : Nat × Nat)
    (member : claim ∈ (Local.tuneBlock cursor.block).claims) :
    claim.1 ∈ cursor.demand.sourceLive ∧ 32 ∈ cursor.demand.targetLive := by
  constructor
  · apply entry_source_extra cursor zero
    rw [entry_extras cursor zero]
    exact List.mem_append_right _ (List.mem_map.mpr ⟨claim,member,rfl⟩)
  · apply entry_target_extra cursor zero
    rw [entry_extras cursor zero]
    have nonempty : (Local.tuneBlock cursor.block).claims.isEmpty = false := by
      cases found : (Local.tuneBlock cursor.block).claims with
      | nil => rw [found] at member; cases member
      | cons _ _ => rfl
    simp only [nonempty,Bool.not_false,Bool.or_true,↓reduceIte,List.mem_singleton]

theorem entry_flags_live (cursor : Cursor) (zero : cursor.offset = 0)
    (shared : (Local.tuneBlock cursor.block).flagsEqual = true) :
    32 ∈ cursor.demand.sourceLive ∧ 32 ∈ cursor.demand.targetLive := by
  constructor
  · apply entry_source_extra cursor zero
    rw [entry_extras cursor zero]
    exact List.mem_append_left _ (by simp [shared])
  · apply entry_target_extra cursor zero
    rw [entry_extras cursor zero]
    simp [shared]

theorem incoming_start (run : Run) (next : Cursor) (zero : next.offset = 0)
    (source target : FragmentV1Machine.State) (values : Replay.Pair) (environment : Variable → Addr)
    (sourceOut targetOut : List Nat)
    (left : Meaning sourceOut values.source environment run.a.frames source.machine)
    (right : Meaning targetOut values.target environment run.a.frames target.machine)
    (sourceSubset : ∀ q ∈ next.demand.sourceLive, q ∈ sourceOut)
    (targetSubset : ∀ q ∈ next.demand.targetLive, q ∈ targetOut)
    (stack : source.machine.sp = target.machine.sp)
    (checked : Replay.incoming next.block values = true) : Start run.a next.block source.machine target.machine := by
  have index : next.index = next.block.start := by simp only [SClean.Split.Control.Cursor.index,zero,Nat.add_zero]
  have demand : next.demand = Local.rowAt next.block.context next.block.start := by rw [Cursor.demand,index]
  simp only [Replay.incoming,Bool.and_eq_true] at checked
  obtain ⟨⟨common,flags⟩,claims⟩ := checked
  refine ⟨stack,?_,?_,?_⟩
  · intro q sourceMember targetMember valid
    have member := union_member_left _ (Local.rowAt next.block.context next.block.start).targetLive q sourceMember
    have equal := List.all_eq_true.mp common q member
    rw [if_pos ⟨sourceMember,targetMember⟩] at equal
    have terms := of_decide_eq_true equal
    have first := left q (Or.inl (sourceSubset q (demand.symm ▸ sourceMember))) valid
    have second := right q (Or.inl (targetSubset q (demand.symm ▸ targetMember))) valid
    rw [terms] at first
    exact first.symm.trans second
  · intro shared
    rw [shared,Bool.not_true,Bool.false_or] at flags
    have terms := of_decide_eq_true flags
    have members := entry_flags_live next zero shared
    have first := left 32 (Or.inl (sourceSubset 32 members.1)) (by decide)
    have second := right 32 (Or.inl (targetSubset 32 members.2)) (by decide)
    change (values.source 32).eval environment = SPromote.WordView.flagsWord source.machine.flags at first
    change (values.target 32).eval environment = SPromote.WordView.flagsWord target.machine.flags at second
    rw [terms] at first
    exact SPromote.WordView.flagsWord_injective _ _ (first.symm.trans second)
  · intro claim member
    have row := List.all_eq_true.mp claims claim member
    have boolean := (Bool.and_eq_true_iff.mp row).1
    have guard := of_decide_eq_true (Bool.and_eq_true_iff.mp row).2
    have members := entry_claim_live next zero claim member
    have bound := of_decide_eq_true (List.all_eq_true.mp next.replay.1 claim member)
    have first := left claim.1 (Or.inl (sourceSubset claim.1 members.1)) (by
      simp [SClean.Interpretation.valid,SPromote.WordView.valid,bound.1])
    have second := right 32 (Or.inl (targetSubset 32 members.2)) (by decide)
    change (values.target 32).eval environment = SPromote.WordView.flagsWord target.machine.flags at second
    exact first.symm.trans (incoming_claim values environment claim.1 claim.2 bound.1 boolean guard second)

theorem entry_values (run : Run) (cursor : Cursor) (zero : cursor.offset = 0)
    (source target : FragmentV1Machine.State) (start : Start run.a cursor.block source.machine target.machine) :
    InputValues run cursor (Replay.reify (Replay.initial cursor.block)) source target := by
  have initial := initial_meaning run.a cursor.block source.machine target.machine start
  have index : cursor.index = cursor.block.start := by simp only [SClean.Split.Control.Cursor.index,zero,Nat.add_zero]
  refine ⟨initialEnvironment run.a source.machine target.machine,?_,?_,initial_bases _ _ _⟩
  · apply meaning_reify _ _ _ _ _ _ cursor.source_bounds
    simpa only [Cursor.demand,index] using initial.1
  · apply meaning_reify_target _ _ _ _ _ _ cursor.target_bounds
    simpa only [Cursor.demand,index] using initial.2

theorem boundary_incoming (cursor next : Cursor) (zero : next.offset = 0)
    (last : cursor.offset+1 = cursor.block.source.size) (after : Replay.State)
    (reached : Replay.prefixRun cursor.block (cursor.offset+1) = some after)
    (member : (next.block.context,next.index) ∈ cursor.row.successors) :
    Replay.incoming next.block (Replay.interpret after) = true := by
  have checked := cursor.replay_final after last reached
  have finalIndex := cursor.last_index last
  change (SClean.Demand.rowAt cursor.block.context (cursor.block.stop-1)).successors.all _ = true at checked
  have successor : (next.block.context,next.index) ∈ (SClean.Demand.rowAt cursor.block.context (cursor.block.stop-1)).successors := by
    simpa only [SClean.Split.Control.Cursor.row,finalIndex] using member
  have selected := List.all_eq_true.mp checked (next.block.context,next.index) successor
  dsimp only at selected
  have owner := next.owner
  change (Local.rowAt next.block.context next.index).owner = next.blockIndex at owner
  rw [owner,next.blockFound,Option.getD_some] at selected
  exact (Bool.and_eq_true_iff.mp selected).2

end STune.Split.Safety
