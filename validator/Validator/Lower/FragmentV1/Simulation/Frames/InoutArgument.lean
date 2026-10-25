import Validator.Lower.FragmentV1.Simulation.Frames.ValueArgument

/-!
[inferred] Inout setup forwards a stable address, including an already
borrowed ancestor address. The encoded pointer load/address calculation and
parameter store preserve all old source data and all earlier callee slots.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve ancestor identity in nested inout forwarding.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem homePointer_no_stores (layout : FunctionFrame) (home : Home) :
    ∀ i ∈ compactHomePointer layout home, ∀ s, Arm64.Conformance.stores i s = [] := by
  unfold compactHomePointer
  split
  · exact compactLoad_no_stores 0 6 _
  · exact compactAddress_no_stores 0 6 _

theorem homePointer_other (layout : FunctionFrame) (home : Home) (s : Arm64.State)
    (r : Fin 31) (nonzero : r ≠ 0) (scratch : r ≠ 17) :
    (Lower.execList (compactHomePointer layout home) s).x r = s.x r := by
  unfold compactHomePointer
  split
  · exact compactMemoryAt_load_other s .x 0 6 r _ (by decide) nonzero scratch
  · exact compactAddress_other s 0 6 r _ nonzero

theorem encoded_homePointer (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (function : layout.function = ir.frame.function)
    (home : Home) (hm : home ∈ layout.homes)
    (located : Word.Located image (compactHomePointer layout home) s) :
    ∃ t, t = Word.execute (compactHomePointer layout home) s ∧ Word.Segment image s t ∧
      DataRel p image a ir t ∧ t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧
      t.machine.x 0 = (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8
        else homeAddress a layout home) := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  let code := compactHomePointer layout home
  have memory : (Word.execute code s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact homePointer_mem layout home s.machine
  have initialized := execute_no_stores code s (homePointer_no_stores layout home)
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨Word.execute code s, rfl, ⟨_, rfl, located, ?_⟩, ?_, memory, initialized, ?_⟩
  · refine homePointer_safe p a s layout home base ?_ related.artifactEntry.frameNoWrap
      (allocation_slot_bound p image.allocation static.allocation layout member home.offset (home_is_slot layout home hm))
      (related.homeStorage ir.frame (by simp) layout member function home hm).1
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  · apply dataRel_readOnly p image a ir (withPC s pc) _ related memory initialized (Word.execute_entry code s)
      ?_ reserved.2.1 reserved.1 reserved.2.2
    intro frame hf h hh r hr
    have bounds := (allocated_register_bounds p image.allocation static.allocation frame hf h hh r hr).1
    have nonzero : r ≠ (0 : Fin 31) := by
      intro equal
      have val := congrArg Fin.val equal
      change r.val = 0 at val
      omega
    have scratch : r ≠ (17 : Fin 31) := by
      intro equal
      have val := congrArg Fin.val equal
      change r.val = 17 at val
      omega
    rw [Word.execute_machine]
    exact homePointer_other layout home s.machine r nonzero scratch
  · rw [Word.execute_machine]
    simpa only [base, homeAddress] using compactHomePointer_value s.machine layout home

theorem encoded_inout_argument (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (source callee : FunctionFrame)
    (sourceMember : source ∈ image.allocation.frames) (sourceFunction : source.function = ir.frame.function)
    (home : Home) (hm : home ∈ source.homes) (calleeMember : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots) (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ forwardAddress source home callee offset ++ after)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 =
        (if home.indirect then s.machine.mem.readLE (homeAddress a source home) 8 else homeAddress a source home) ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) ∧
      ∀ previous ∈ callee.slots, previous ≠ offset →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := by
  obtain ⟨oldPC, original⟩ := data
  have fullLocated : Word.Located image (forwardAddress source home callee offset) s := by
    apply located_linear_append image s before _ after (forwardAddress_linear source home callee offset) instructions
    have input : s.entry.input = a := original.snapshot.1
    simpa only [input] using pc
  have parts := (Word.located_append image (compactHomePointer source home)
    (compactMemoryAt false .x 0 6 (callee.offset + offset)) s).mp fullLocated
  obtain ⟨middle, sameMiddle, prefixSegment, middleData, memory, initialized, pointer⟩ :=
    encoded_homePointer p candidate image static a ir s ⟨oldPC, original⟩ source sourceMember sourceFunction home hm parts.1
  have located : Word.Located image (compactMemoryAt false .x 0 6 (callee.offset + offset)) middle := by
    simpa only [sameMiddle] using parts.2
  obtain ⟨t, same, storeSegment, storedData, stored, targetInitialized⟩ :=
    encoded_argument_store p candidate image static a ir middle middleData callee calleeMember fresh offset slot located
  refine ⟨t, prefixSegment.trans storeSegment, storedData, stored.trans pointer, targetInitialized, ?_⟩
  intro previous hp different
  have base : middle.machine.x 6 = a.frames := by
    obtain ⟨_, related⟩ := middleData
    exact related.frameBase
  have before : SlotSame s middle (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := by
    exact ⟨congrArg (fun m : Mem => m.readLE (a.frames + BitVec.ofNat 64 (callee.offset + previous)) 8) memory,
      fun j hj => congrFun initialized _⟩
  have after : SlotSame middle t (a.frames + BitVec.ofNat 64 (callee.offset + previous)) := by
    rw [same]
    exact store_slotSame a middle 0 _ _ base (by decide)
      (allocation_local_slot_separate p image.allocation static.allocation a.frames original.artifactEntry.frameNoWrap
        callee calleeMember previous offset hp slot different)
  exact slotSame_trans s middle t _ before after

#print axioms encoded_homePointer
#print axioms encoded_inout_argument

end Validator.Lower.FragmentV1.Simulation.Frames
