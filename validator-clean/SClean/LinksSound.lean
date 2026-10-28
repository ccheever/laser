import SClean.Links
import SPromote.LinksSound

/-!
[inferred] Reuse the promotion proof's generic LR copy/write semantics. Only
the demand-row adapter and checked-graph lookup use the new cleanup proposal.
-- @ref LLP 0002.003#34-producers — give checked return origins their actual machine meaning.
-/
namespace SClean.LinksSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev Holds := SPromote.Links.Holds

def row (demand : Demand.Row) : SPromote.Context.Row :=
  ⟨demand.context,demand.index,demand.live,demand.out,demand.uses,demand.definitions,demand.successors⟩

theorem after (facts : Links.Facts) (demand : Demand.Row) (instruction : Arm64.Instr) (q : Nat) :
    Links.after facts demand instruction q = SPromote.Links.after facts (row demand) instruction q := rfl

theorem edge (facts : Links.Facts) (demand : Demand.Row) (instruction : Arm64.Instr)
    (values : Nat → Addr) (frame : Addr) (state : Arm64.State)
    (checked : Links.edgeCheck facts demand instruction = true)
    (preserved : ∀ q tag, Links.after facts demand instruction q = some tag →
      SPromote.WordView.view 3238 frame state q = values tag)
    (next : Nat × Nat) (member : next ∈ demand.successors) :
    (Links.atRow next.1 next.2).reachable = true ∧ Holds values frame (Links.atRow next.1 next.2) state := by
  have nextChecked := List.all_eq_true.mp checked next member
  simp only [Bool.and_eq_true] at nextChecked
  refine ⟨nextChecked.1,?_⟩
  intro q tag known
  have present := SPromote.AbstractSound.lookup_member q tag _ known
  have equal := List.all_eq_true.mp nextChecked.2 (q,tag) present
  exact preserved q tag (beq_iff_eq.mp equal)

theorem call (values : Nat → Addr) (frame : Addr) (facts : Links.Facts) (demand : Demand.Row)
    (state : Arm64.State) (offset : Addr) (holds : Holds values frame facts state)
    (pointer : state.pc+4 = values (demand.index+1)) :
    ∀ q tag, Links.after facts demand (.branch true offset) q = some tag →
      SPromote.WordView.view 3238 frame (Arm64.exec (.branch true offset) state) q = values tag := by
  simpa only [after,row,SPromote.Links.view] using SPromote.LinksSound.call_after values frame facts (row demand) state offset holds pointer

theorem load (values : Nat → Addr) (frame : Addr) (facts : Links.Facts) (demand : Demand.Row)
    (state : Arm64.State) (slot : Fin 3238) (holds : Holds values frame facts state) (frameBase : state.x 6 = frame) :
    ∀ q tag, Links.after facts demand (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) q = some tag →
      SPromote.WordView.view 3238 frame (Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state) q = values tag := by
  simpa only [after,SPromote.Links.view] using SPromote.LinksSound.load_after values frame facts (row demand) state slot holds frameBase

theorem store (values : Nat → Addr) (frame : Addr) (facts : Links.Facts) (demand : Demand.Row)
    (state : Arm64.State) (slot : Fin 3238) (holds : Holds values frame facts state) (frameBase : state.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64) :
    ∀ q tag, Links.after facts demand (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) q = some tag →
      SPromote.WordView.view 3238 frame (Arm64.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state) q = values tag := by
  simpa only [after,SPromote.Links.view] using SPromote.LinksSound.store_after values frame facts (row demand) state slot holds frameBase nowrap

#print axioms edge
#print axioms call
#print axioms load
#print axioms store
end SClean.LinksSound
