import SPromote.AdrBoundary
import SPromote.Sequential
import SPromote.LoadRegisters

/-!
[inferred] The actual canonical-pool ADR discharges every local relocation and
reserved-register premise from the source and rewrite certificates.
-- @ref LLP 0002.003#118-s4-the-route — instantiate pool-pointer relocation on the exact image.
-/
namespace SPromote.InstanceAdr
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (destination : Fin 31) (offset : Addr)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .adr false (Recipe.reg destination) offset)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (Context.sourceInstruction index) source) (Word.exec (Target.instructionAt (Target.point index)) target) := by
  obtain ⟨position,raw,checked⟩ := Sequential.checked context index _ contextBound lower upper actual rfl related.reachable related.linkReachable
  have writes := ShapeWrites.adr destination false offset _ checked.rawShape
  have excludes := LoadRegisters.excludes_write raw _ destination checked.sourceShape checked.notCall writes
  have ordinary : destination.val ≠ 30 := by
    have link := (ShapeSound.valid raw _ checked.sourceShape).linkUse
    change (if !raw.uses.contains 30 && !raw.definitions.contains 30 then true else false) = true at link
    have guard : (!raw.uses.contains 30 && !raw.definitions.contains 30) = true := by
      cases guard : (!raw.uses.contains 30 && !raw.definitions.contains 30) <;> simp_all
    simp only [Bool.and_eq_true] at guard
    intro same
    exact ShapeSound.not_contains _ _ guard.2 (same ▸ writes)
  have step := AdrBoundary.execute frame code host context index source target destination offset position _ raw rfl
    checked.rowContext checked.rowIndex checked.valid ordinary excludes.1 excludes.2.1 excludes.2.2 checked.rawShape
    checked.constantEdge checked.linkEdge checked.names checked.next checked.point related
  have rewritten := RewriteSound.main raw _ checked.rewrite
  rw [checked.rawIndex,checked.empty,List.length_nil,Nat.add_zero] at rewritten
  rw [actual,rewritten]
  exact step

#print axioms execute
end SPromote.InstanceAdr
