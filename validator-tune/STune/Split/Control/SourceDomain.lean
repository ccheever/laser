import STune.Split.Control.SourceReads
import SPromote.Scope

/-!
[inferred] Instantiate the clean provenance witnesses at each actual prefixState.
Private data words use the checked alignment and saved-link exclusion.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the read domain required by control replay.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] proposal bundle SClean.bundle SClean.Position.source

theorem frame_data_domain (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) (offset : Addr)
    (alignment : offset.toNat%8 = 0) (bound : offset.toNat+8 ≤ 25904)
    (ordinary : offset.toNat ∉ SPromote.Context.links) :
    ∀ byte, byte < 8 → dataByte a (a.frames+offset+BitVec.ofNat 64 byte) := by
  let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
  have numeric : 8*slot.val = offset.toNat := by dsimp only [slot]; omega
  have encoded : BitVec.ofNat 64 (8*slot.val) = offset := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have outside := SPromote.Scope.direct_slot a.frames 3238 SPromote.Context.links nowrap
    (fun off member => (SPromote.ProtectedMemory.link_bounds off member).1)
    (fun off member => (SPromote.ProtectedMemory.link_bounds off member).2) slot (by simpa only [numeric] using ordinary)
  intro byte small
  constructor
  · let frame := privateFrameRegion lexerS3 a
    refine ⟨frame,?_,?_⟩
    · simp [frame,privateFrameRegion,SPromote.ShiftedRegions.fixedRegions]
    · have count : frame.bytes = 25904 := by rfl
      have regionNoWrap := (contract.2.2.2.2.2.2.1 frame (privateFrameRegion_mem lexerS3 a)).1
      have range := Hoare.CoreRules.region_offset_contains frame regionNoWrap (offset.toNat+byte) (by rw [count]; omega)
      simpa only [frame,privateFrameRegion,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc] using range
  · rw [←encoded]
    exact outside_not_link _ _ (outside byte small)

theorem source_data_domain (old : SClean.Split.Run) (head tail : List Instr) (state : FragmentV1Machine.State)
    (index : Nat) (indexBound : index < 6027) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (ordinary : rt.val ≠ 30)
    (actual : source index = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (split : old.cleaned = head++source index::tail) (prefixState : state = Word.execute head old.target)
    (frameBase : state.machine.x 6 = old.a.frames) :
    ∀ byte, byte < size.bytes → readByte old.a (state.machine.x rn+offset+BitVec.ofNat 64 byte) := by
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
      have rtne : Recipe.reg rt ≠ (30 : Reg) := by intro same; have := congrArg BitVec.toNat same; simp only [Recipe.reg_toNat] at this; exact ordinary this
      simpa only [rtne,↓reduceIte,Bool.not_eq_true',List.contains_eq_mem,decide_eq_false_iff_not] using remaining.2
    have region := frame_data_domain old.a old.memory old.contract old.entry.frameNoWrap offset
      (of_decide_eq_true remaining.1).1 (of_decide_eq_true remaining.1).2 notLink
    intro byte small
    exact Or.inl (by rw [frameBase]; exact region byte small)
  · obtain ⟨cursor,sources,invariant,chosen⟩ := clean_prefix_witness old head tail (source index) split
    rw [actual] at chosen
    rw [←prefixState] at invariant
    have sourceEq := old_memory_source cursor true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) chosen
    have check := old_indirect_check cursor true size rt rn offset scalar frame sourceEq chosen
    rcases check with common | ⟨rfl,rfl,pool⟩
    · intro byte small
      exact Or.inl (old_common_read_domain old cursor sources state invariant size rt rn offset frame ordinary sourceEq chosen common byte small)
    · obtain ⟨byte,small,address⟩ := old_pool_read_domain old cursor sources state invariant rt rn frame ordinary sourceEq chosen pool
      intro k limit
      have zero : k = 0 := by change k < 1 at limit; omega
      subst k
      exact Or.inr ⟨byte,small,by rw [address]; bv_omega⟩

end STune.Split.Control
