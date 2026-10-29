import SClean.LinksSound

/-!
[inferred] Reuse the existing actual LR copy/call semantics on both sides of
the new return-matched graph. Address interpretations differ, while the checked
origin tags and saved-link offsets are shared.
-- @ref LLP 0002.003#34-producers — compose generic saved-link rules through the checked cleanup graph.
-/
namespace SClean.JointOrigins
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem edge (sourceValues targetValues : Nat → Addr) (frame : Addr) (facts : Links.Facts) (row : Demand.Row)
    (instruction : Instr) (source target : Arm64.State) (checked : Links.edgeCheck facts row instruction = true)
    (sourceAfter : ∀ q tag, Links.after facts row instruction q = some tag → SPromote.WordView.view 3238 frame source q = sourceValues tag)
    (targetAfter : ∀ q tag, Links.after facts row instruction q = some tag → SPromote.WordView.view 3238 frame target q = targetValues tag)
    (next : Nat × Nat) (member : next ∈ row.successors) :
    (Links.atRow next.1 next.2).reachable = true ∧ LinksSound.Holds sourceValues frame (Links.atRow next.1 next.2) source ∧
      LinksSound.Holds targetValues frame (Links.atRow next.1 next.2) target := by
  have left := LinksSound.edge facts row instruction sourceValues frame source checked sourceAfter next member
  have right := LinksSound.edge facts row instruction targetValues frame target checked targetAfter next member
  exact ⟨left.1,left.2,right.2⟩

theorem call (sourceValues targetValues : Nat → Addr) (frame : Addr) (facts : Links.Facts) (row : Demand.Row)
    (source target : Arm64.State) (sourceOffset targetOffset : Addr)
    (sourceHolds : LinksSound.Holds sourceValues frame facts source) (targetHolds : LinksSound.Holds targetValues frame facts target)
    (sourcePointer : source.pc+4 = sourceValues (row.index+1)) (targetPointer : target.pc+4 = targetValues (row.index+1))
    (checked : Links.edgeCheck facts row (.branch true sourceOffset) = true) (next : Nat × Nat) (member : next ∈ row.successors) :
    (Links.atRow next.1 next.2).reachable = true ∧
      LinksSound.Holds sourceValues frame (Links.atRow next.1 next.2) (Arm64.exec (.branch true sourceOffset) source) ∧
      LinksSound.Holds targetValues frame (Links.atRow next.1 next.2) (Arm64.exec (.branch true targetOffset) target) := by
  exact edge sourceValues targetValues frame facts row (.branch true sourceOffset) _ _ checked
    (LinksSound.call sourceValues frame facts row source sourceOffset sourceHolds sourcePointer)
    (by simpa only [Links.after] using LinksSound.call targetValues frame facts row target targetOffset targetHolds targetPointer) next member

theorem load (sourceValues targetValues : Nat → Addr) (frame : Addr) (facts : Links.Facts) (row : Demand.Row)
    (source target : Arm64.State) (slot : Fin 3238)
    (sourceHolds : LinksSound.Holds sourceValues frame facts source) (targetHolds : LinksSound.Holds targetValues frame facts target)
    (sourceBase : source.x 6 = frame) (targetBase : target.x 6 = frame)
    (checked : Links.edgeCheck facts row (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) = true)
    (next : Nat × Nat) (member : next ∈ row.successors) :
    (Links.atRow next.1 next.2).reachable = true ∧
      LinksSound.Holds sourceValues frame (Links.atRow next.1 next.2) (Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source) ∧
      LinksSound.Holds targetValues frame (Links.atRow next.1 next.2) (Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  exact edge sourceValues targetValues frame facts row _ _ _ checked
    (LinksSound.load sourceValues frame facts row source slot sourceHolds sourceBase)
    (LinksSound.load targetValues frame facts row target slot targetHolds targetBase) next member

theorem store (sourceValues targetValues : Nat → Addr) (frame : Addr) (facts : Links.Facts) (row : Demand.Row)
    (source target : Arm64.State) (slot : Fin 3238)
    (sourceHolds : LinksSound.Holds sourceValues frame facts source) (targetHolds : LinksSound.Holds targetValues frame facts target)
    (sourceBase : source.x 6 = frame) (targetBase : target.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (checked : Links.edgeCheck facts row (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) = true)
    (next : Nat × Nat) (member : next ∈ row.successors) :
    (Links.atRow next.1 next.2).reachable = true ∧
      LinksSound.Holds sourceValues frame (Links.atRow next.1 next.2) (Arm64.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source) ∧
      LinksSound.Holds targetValues frame (Links.atRow next.1 next.2) (Arm64.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  exact edge sourceValues targetValues frame facts row _ _ _ checked
    (LinksSound.store sourceValues frame facts row source slot sourceHolds sourceBase nowrap)
    (LinksSound.store targetValues frame facts row target slot targetHolds targetBase nowrap) next member

#print axioms call
#print axioms load
#print axioms store
end SClean.JointOrigins
