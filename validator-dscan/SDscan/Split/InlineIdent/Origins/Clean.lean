import SDscan.Split.InlineIdent.Origins.FrameClass
import STune.Split.Control.SourceStores

/-! [inferred] Recover the stronger clean-source indirect-store classification.
The earlier control proof retained all required predecessor witnesses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive provenance from actual prefixes.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] STune.Certificate.proposal STune.bundle SClean.bundle
  SClean.Position.source SPromote.Context.proposal

theorem clean_indirect_store_class (old : SClean.Split.Run) (head tail : List Instr)
    (state : FragmentV1Machine.State) (index : Nat) (indexBound : index < 6027)
    (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (ordinary : rt.val ≠ 30) (nonframe : rn.val ≠ 6)
    (actual : STune.Certificate.source index = .memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (split : old.cleaned = head++STune.Certificate.source index::tail)
    (prefixState : state = Word.execute head old.target) :
    FrameClass old.a.frames (state.machine.x rn+offset) size.bytes := by
  open STune.Split.Control in
  obtain ⟨cursor,sources,invariant,chosen⟩ := clean_prefix_witness old head tail (STune.Certificate.source index) split
  rw [actual] at chosen
  rw [←prefixState] at invariant
  have sourceEq := STune.Split.Control.old_memory_source cursor false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) chosen
  have same := STune.Split.Control.old_indirect_check cursor false size rt rn offset scalar nonframe sourceEq chosen
  have address := STune.Split.Control.old_common_address old cursor sources state invariant false size rt rn offset nonframe ordinary sourceEq chosen same.1
  have input := SClean.Split.Control.memory_input old cursor sources state invariant false size rt rn offset nonframe sourceEq
  let anchor := SClean.Split.Control.anchor old
  have scope := input.2 anchor
  rw [address anchor] at scope
  exact forget_class old.a.frames (BitVec.ofNat 64 anchor.val) _ scope

end SDscan.Split.InlineIdent
