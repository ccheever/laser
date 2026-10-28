import SPromote.CopyBoundary
import SPromote.LinkSlots

/-!
[inferred] Saved-link memory copies preserve independently relocated pointer
origins while ordinary data ignores their payloads.
-- @ref LLP 0002.003#118-s4-the-route — prove actual saved-link stores and reloads at generic private offsets.
-/
namespace SPromote.LinkBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (load : Bool) (slot : Fin 3238)
    (position : Nat) (row : Context.Row) (raw : Static.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context)
    (valid : Checked.RowValid position row (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))))
    (rawShape : Static.effects (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) = some ⟨raw.uses,raw.definitions⟩)
    (constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw
      (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) (index+1) = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row
      (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) = true)
    (next : (context,index+1) ∈ row.successors) (point : Target.point (index+1) = Target.point index+1)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  let operation : Copy 3238 := if load then .load 30 slot else .store 30 slot
  have instruction : operation.instruction = .memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))) := by
    cases load <;> rfl
  have placed := ContextRetained.link position row frame source.machine target.machine load slot valid
    related.sourceBase related.targetBase nowrap (LinkSlots.outside position row load slot valid)
    (by simpa only [rowAt,rowContext] using related.live)
  have sourceOrigins : ∀ location tag, Links.after (Links.atRow context index) row
      (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) location = some tag →
      Links.view frame (Arm64.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine) location =
        Links.sourceValue (code+72) host tag := by
    cases load with
    | false => exact LinksSound.store_after _ frame _ row source.machine slot related.sourceLinks related.sourceBase nowrap
    | true => exact LinksSound.load_after _ frame _ row source.machine slot related.sourceLinks related.sourceBase
  have targetOrigins : ∀ location tag, Links.after (Links.atRow context index) row
      (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) location = some tag →
      Links.view frame (Arm64.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target.machine) location =
        Links.targetValue code host tag := by
    cases load with
    | false => exact LinksSound.store_after _ frame _ row target.machine slot related.targetLinks related.targetBase nowrap
    | true => exact LinksSound.load_after _ frame _ row target.machine slot related.targetLinks related.targetBase
  have step := CopyBoundary.execute frame code host context index source target operation position row raw rowContext
    (by simpa only [instruction] using valid)
    (by cases load <;> simp [operation,Copy.baseSafe,CopyRegisters.Avoids]) (by cases load <;> simp [operation,Copy.baseSafe,CopyRegisters.Avoids]) (by cases load <;> simp [operation,Copy.baseSafe,CopyRegisters.Avoids])
    (by simpa only [instruction] using rawShape) (by simpa only [instruction] using constantEdge)
    (by simpa only [instruction] using linkEdge) next point nowrap related
    (by simpa only [rowContext,instruction,Word.exec] using placed)
    (by simpa only [instruction,Word.exec] using sourceOrigins)
    (by simpa only [instruction,Word.exec] using targetOrigins)
  simpa only [instruction] using step

#print axioms execute
end SPromote.LinkBoundary
