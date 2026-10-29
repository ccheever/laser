import STune.Split.Control.Routes
import STune.Split.Control.Incoming
import STune.Split.Control.Partition
import STune.Split.Control.WriteMeaning

/-!
[inferred] Internal rows retain the block valuation. At a real edge, checked
incoming equalities reset it from the actual next source and target states.
-- @ref LLP 0002.003#34-producers — compose the actual checked block graph across calls and returns.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem Cursor.claim_bound (cursor : Cursor) (claim : Nat × Nat) (member : claim ∈ cursor.block.claims) : claim.1 < 31 := by
  have checked := cursor.accepted
  simp only [Symbolic.check,Bool.and_eq_true] at checked
  exact (of_decide_eq_true (List.all_eq_true.mp checked.1.1 claim member)).1

theorem Cursor.claim_ordinary (cursor : Cursor) (claim : Nat × Nat) (member : claim ∈ cursor.block.claims) : claim.1 ≠ 30 := by
  have checked := cursor.replayed
  change replayCheck cursor.block = true at checked
  simp only [replayCheck,Bool.and_eq_true] at checked
  exact of_decide_eq_true (List.all_eq_true.mp checked.1 claim member)

theorem graph_advance (verified : ∀ n, n < 964 → replayCheck (blockAt n) = true)
    (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (after : Symbolic.Pair)
    (reached : blockPrefix cursor.block (cursor.offset+1) = some after)
    (result : CoreResult run cursor.index source target invariant.meaning.environment after)
    (outcome : Outcome run cursor.index (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target)) :
    Active run (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target) ∨
      Finished run (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target) := by
  rcases outcome with ⟨next,member,pcs⟩ | finished
  · left
    by_cases inside : cursor.offset+1 < cursor.block.stop-cursor.block.start
    · have nextBound : cursor.index+1 < 6027 := by
        have limits : cursor.block.start < cursor.block.stop ∧ cursor.block.stop ≤ 6027 := block_bounds cursor.number cursor.bound
        have index : cursor.index = cursor.block.start+cursor.offset := rfl
        omega
      have followingIndex : next = cursor.index+1 := by
        rw [internal_next cursor.index (cursor.internal inside),if_pos nextBound] at member
        exact List.mem_singleton.mp member
      let following := cursor.next inside after reached
      have index : following.index = next := by
        rw [followingIndex]
        change cursor.block.start+(cursor.offset+1) = cursor.block.start+cursor.offset+1
        omega
      refine ⟨following,⟨⟨result.heap,?_,?_⟩⟩⟩
      · rw [index]
        exact pcs
      · refine ⟨invariant.meaning.left,invariant.meaning.right,?_,result.sourceData,result.targetData⟩
        change Word.exec (Certificate.source cursor.index) source =
          linearPrefix cursor.block (cursor.offset+1) invariant.meaning.left
        rw [linear_next cursor.block cursor.offset cursor.inside invariant.meaning.left,←invariant.meaning.prefixRun]
        rfl
    · have last : cursor.offset+1 = cursor.block.stop-cursor.block.start := by
        have within : cursor.offset < cursor.block.stop-cursor.block.start := cursor.inside
        omega
      obtain ⟨block,found,incoming⟩ := cursor.output_successor after last reached next member
      obtain ⟨following,blockEq,index,zero,initial⟩ := cursor_at verified next block found
      have bounds : ∀ claim ∈ block.claims, claim.1 < 31 := by
        rw [←blockEq]
        exact following.claim_bound
      have ordinary : ∀ claim ∈ block.claims, claim.1 ≠ 30 := by
        rw [←blockEq]
        exact following.claim_ordinary
      have common := incoming_common block after invariant.meaning.environment _ _ result.sourceData result.targetData incoming
      have flags := incoming_flags block after invariant.meaning.environment _ _ result.sourceData result.targetData incoming
      have claims := incoming_claims block after invariant.meaning.environment _ _ result.sourceData result.targetData incoming bounds ordinary
      let left := Word.exec (Certificate.source cursor.index) source
      let right := optional (selected cursor.index) target
      have meanings := initial_meaning block left.entry.input.imageBase left.machine right.machine
        (freshValue block left) bounds common flags claims
      refine ⟨following,⟨⟨result.heap,?_,?_⟩⟩⟩
      · rw [index]
        exact pcs
      · refine ⟨left,right,?_,?_,?_⟩
        · rw [zero]
          rfl
        · rw [initial]
          change DataHolds (replayInitial block).source (blockEnvironment following.block left right) left.machine
          rw [blockEq]
          exact meanings.1
        · rw [initial]
          change DataHolds (replayInitial block).target (blockEnvironment following.block left right) right.machine
          rw [blockEq]
          exact meanings.2
  · exact Or.inr finished

end STune.Split.Control
