import SPromote.Checked
import SPromote.FrameKeys

/-!
[inferred] Checked successor rows remain inside both their context and the
complete source instruction list.
-- @ref LLP 0002.003#118-s4-the-route — preserve executable address bounds across checked control edges.
-/
namespace SPromote.SuccessorBounds
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Valid (context index : Nat) : Prop where
  contextBound : context < Context.frames.size
  lower : (Context.frame context).entry ≤ index
  upper : index < (Context.frame context).stop

theorem checked (row : Context.Row) (checked : Context.edgeCheck row = true)
    (context index : Nat) (member : (context,index) ∈ row.successors) : Valid context index := by
  have next := List.all_eq_true.mp checked (context,index) member
  simp only [Bool.and_eq_true,decide_eq_true_eq] at next
  exact ⟨next.1.1.1,next.1.1.2,next.1.2⟩

theorem source (context index : Nat) (valid : Valid context index) : index < 8967 := by
  have bound := (FrameKeys.source_bound context valid.contextBound).2
  have upper := valid.upper
  omega

#print axioms source
end SPromote.SuccessorBounds
