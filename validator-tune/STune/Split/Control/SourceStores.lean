import STune.Split.Control.SourceDomain

/-!
[inferred] Actual ordinary stores cannot overwrite a saved link cell. The
indirect case is justified by the independently admitted clean witnesses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve real saved-link memory through data stores.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal bundle SClean.bundle SClean.Position.source SPromote.Context.proposal

theorem source_store_outside (old : SClean.Split.Run) (head tail : List Instr) (state : FragmentV1Machine.State)
    (index : Nat) (indexBound : index < 6027) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (ordinary : rt.val ≠ 30)
    (actual : source index = .memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (split : old.cleaned = head++source index::tail) (prefixState : state = Word.execute head old.target)
    (frameBase : state.machine.x 6 = old.a.frames) :
    SPromote.Scope.Outside old.a.frames SPromote.Context.links (state.machine.x rn+offset) size.bytes := by
  by_cases frame : rn.val = 6
  · have register : rn = (6 : Fin 31) := Fin.ext frame
    subst rn
    have form := source_frame_form index indexBound
    rw [actual] at form
    change (decide (size = .x) && (decide (offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904) &&
      (if Recipe.reg rt = 30 then SPromote.Context.links.contains offset.toNat else !SPromote.Context.links.contains offset.toNat))) = true at form
    simp only [Bool.and_eq_true] at form
    have sizeEq : size = .x := of_decide_eq_true form.1
    subst size
    have remaining := form.2
    have notLink : offset.toNat ∉ SPromote.Context.links := by
      have rtne : Recipe.reg rt ≠ (30 : Reg) := by
        intro same
        have := congrArg BitVec.toNat same
        simp only [Recipe.reg_toNat] at this
        exact ordinary this
      simpa only [rtne,↓reduceIte,Bool.not_eq_true',List.contains_eq_mem,decide_eq_false_iff_not] using remaining.2
    have domain := frame_data_domain old.a old.memory old.contract old.entry.frameNoWrap offset
      (of_decide_eq_true remaining.1).1 (of_decide_eq_true remaining.1).2 notLink
    intro byte bound off member k small
    have outside := (domain byte bound).2 off member k small
    simpa only [frameBase,BitVec.ofNat_add,BitVec.add_assoc] using outside
  · obtain ⟨cursor,sources,invariant,chosen⟩ := clean_prefix_witness old head tail (source index) split
    rw [actual] at chosen
    rw [←prefixState] at invariant
    have sourceEq := old_memory_source cursor false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) chosen
    have same := old_indirect_check cursor false size rt rn offset scalar frame sourceEq chosen
    have address := old_common_address old cursor sources state invariant false size rt rn offset frame ordinary sourceEq chosen same.1
    have input := SClean.Split.Control.memory_input old cursor sources state invariant false size rt rn offset frame sourceEq
    let anchor := SClean.Split.Control.anchor old
    have scope := input.2 anchor
    rw [address anchor] at scope
    exact SPromote.ProtectedMemory.classified old.a.frames (BitVec.ofNat 64 anchor.val)
      ⟨false,state.machine.x rn+offset,size.bytes⟩ old.entry.frameNoWrap scope

end STune.Split.Control
