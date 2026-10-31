import SDscan.Split.InlineIdent.Origins.FrameClass
import STune.Split.Control.SourceStores

/-! [inferred] Recover the stronger clean-source indirect-access classification.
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

theorem clean_indirect_memory_class (old : SClean.Split.Run) (head tail : List Instr)
    (state : FragmentV1Machine.State) (index : Nat) (indexBound : index < 6027)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (ordinary : rt.val ≠ 30) (nonframe : rn.val ≠ 6)
    (actual : STune.Certificate.source index = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (split : old.cleaned = head++STune.Certificate.source index::tail)
    (prefixState : state = Word.execute head old.target) :
    FrameClass old.a.frames (state.machine.x rn+offset) size.bytes := by
  open STune.Split.Control in
  obtain ⟨cursor,sources,invariant,chosen⟩ := clean_prefix_witness old head tail (STune.Certificate.source index) split
  rw [actual] at chosen
  rw [←prefixState] at invariant
  have sourceEq := STune.Split.Control.old_memory_source cursor load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) chosen
  have same := STune.Split.Control.old_indirect_check cursor load size rt rn offset scalar nonframe sourceEq chosen
  have common (equal : SClean.Symbolic.same ((SClean.Tables.interpret cursor.before).source rn.val)
      ((SClean.Tables.interpret cursor.before).target rn.val) = true) :
      FrameClass old.a.frames (state.machine.x rn+offset) size.bytes := by
    have address := STune.Split.Control.old_common_address old cursor sources state invariant load size rt rn offset nonframe ordinary sourceEq chosen equal
    have input := SClean.Split.Control.memory_input old cursor sources state invariant load size rt rn offset nonframe sourceEq
    let anchor := SClean.Split.Control.anchor old
    have scope := input.2 anchor
    rw [address anchor] at scope
    exact forget_class old.a.frames (BitVec.ofNat 64 anchor.val) _ scope
  cases load with
  | false => exact common same.1
  | true =>
    rcases same with equal | ⟨rfl,rfl,pool⟩
    · exact common equal
    · obtain ⟨byte,small,address⟩ := STune.Split.Control.old_pool_read_domain old cursor sources state invariant rt rn nonframe ordinary sourceEq chosen pool
      have separate := privateFrameRegion_disjoint old.contract
        (SPromote.ShiftedRegions.image_mem lexerS3 old.a) (by change BufferRole.constant ≠ .frames; decide)
      have extent : old.a.imageBytes = 24420 := by
        rw [old.entry.extent,SClean.DecodeFacts.word_count]
      have nowrap : old.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact old.entry.noWrap
      have numeric := Lower.add_toNat old.a.imageBase (24108+byte) (by omega)
      apply Or.inl
      intro k limit inside
      have zero : k = 0 := by change k < 1 at limit; omega
      subst k
      simp only [Arm64.Size.bytes,BitVec.add_zero] at inside
      rw [address] at inside
      have translated : old.a.imageBase+24108+BitVec.ofNat 64 byte = old.a.imageBase+BitVec.ofNat 64 (24108+byte) := by
        rw [BitVec.ofNat_add,BitVec.add_assoc]
        rfl
      rw [translated] at inside
      have zeroFrame : ∀ value : Addr, value+(0 : Addr) = value := by intro value; bv_omega
      rw [zeroFrame,numeric] at inside
      change old.a.frames.toNat+25904 ≤ old.a.imageBase.toNat ∨
        old.a.imageBase.toNat+old.a.imageBytes ≤ old.a.frames.toNat at separate
      rw [extent] at separate
      rcases separate with left | right <;> omega


end SDscan.Split.InlineIdent
