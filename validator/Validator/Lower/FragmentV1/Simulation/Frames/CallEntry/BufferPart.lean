import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Pools
import Validator.Lower.FragmentV1.Simulation.Frames.BufferArgument
import Validator.Lower.FragmentV1.Simulation.Expressions.ControlPost

/-!
[inferred] Buffer setup reads an explicit parameter descriptor or the
canonical immutable pool address/length. Forwarded constants retain explicit
descriptor homes under their parameter names.
-- @ref LLP 0002.003#34-producers — connect both descriptor words to the actual source buffer.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate Recipe
open Showcase.FragmentV1.Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 1500000

theorem descriptor_input (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (context : ContextAt p image ir ctx) (data : DataRel p image a ir s)
    (name : Name) (buffer : Buffer) (home : DescriptorHome)
    (found : ir.frame.buffer name = .ok buffer) (notFrameArea : name ≠ p.entry.frameArea)
    (homeFound : descriptor ctx.frame name = .ok home) :
    home ∈ ctx.frame.descriptors ∧
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (ctx.frame.offset + home.baseOffset)) 8 = buffer.base ∧
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (ctx.frame.offset + home.lengthOffset)) 8 = BitVec.ofNat 64 buffer.length ∧
      SlotInitialized s (a.frames + BitVec.ofNat 64 (ctx.frame.offset + home.baseOffset)) ∧
      SlotInitialized s (a.frames + BitVec.ofNat 64 (ctx.frame.offset + home.lengthOffset)) := by
  have homeFacts := descriptor_lookup ctx.frame name home homeFound
  have descriptors := context_descriptors p candidate image static a ir s ctx context data
  obtain ⟨actual, member, actualName, base, length, baseInit, lengthInit⟩ := descriptors buffer
    (buffer_member found) (buffer_not_frames p image a ir s data name buffer found notFrameArea)
    (Or.inr (List.mem_map.mpr ⟨home, homeFacts.1, homeFacts.2.trans (buffer_name found).symm⟩))
  have unique := (List.nodup_append.mp (Expressions.context_buffer_names p candidate image static ir ctx context)).1
  have equal := key_injective (·.name) ctx.frame.descriptors unique actual home member homeFacts.1
    (actualName.trans ((buffer_name found).trans homeFacts.2.symm))
  subst actual
  refine ⟨homeFacts.1, ?_, ?_, ?_, ?_⟩
  · simpa only [BitVec.ofNat_add, BitVec.add_assoc] using base
  · simpa only [BitVec.ofNat_add, BitVec.add_assoc] using length
  · simpa only [BitVec.ofNat_add, BitVec.add_assoc, SlotInitialized] using baseInit
  · simpa only [BitVec.ofNat_add, BitVec.add_assoc, SlotInitialized] using lengthInit

theorem pure_adr (offset : Addr) : Expressions.PureCode [.adr false 0 offset] where
  linear := rfl
  mem _ := rfl
  sp _ := rfl
  v _ := rfl
  other s r h0 _ := by
    change (s.writeX (reg 0) (s.pc + offset)).x r = s.x r
    exact write_reg_other s 0 r _ h0
  access instruction member _ := by
    have same := List.mem_singleton.mp member
    subst instruction
    rfl

theorem encoded_pure (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (code : List Arm64.Instr) (pureCode : Expressions.PureCode code)
    (located : Word.Located image code s) :
    Word.Segment image s (Word.execute code s) ∧ DataRel p image a ir (Word.execute code s) ∧
      (Word.execute code s).machine.mem = s.machine.mem ∧
      (Word.execute code s).initialized = s.initialized := by
  have memory : (Word.execute code s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact pureCode.mem s.machine
  have initialized := pureCode.initialized s
  refine ⟨⟨code, rfl, located, Word.safe_of_no_access code s pureCode.access⟩, ?_, memory, initialized⟩
  apply Expressions.dataRel_readOnly p image a ir s _ static.allocation data memory initialized
    (Word.execute_entry code s)
  · rw [Word.execute_machine]; exact pureCode.sp s.machine
  · rw [Word.execute_machine]; exact pureCode.v s.machine
  · intro r h0 h1 _ _
    rw [Word.execute_machine]
    exact pureCode.other s.machine r h0 h1

theorem buffer_part (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (name : Name) (buffer : Buffer) (found : ir.frame.buffer name = .ok buffer)
    (length : Bool) (start finish : Nat)
    (window : Window whole (bufferPart ctx name length 0) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.x 0 = (if length then BitVec.ofNat 64 buffer.length else buffer.base) ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized := by
  have notFrameArea : name ≠ p.entry.frameArea := by
    intro same
    obtain ⟨_, _, _, _, _, run, _⟩ := window
    simp only [bufferPart, context.1, same, beq_self_eq_true, ite_true] at run
    cases run
  have notPrivate : (name == ctx.program.entry.frameArea) = false := by
    simpa only [context.1, beq_eq_false_iff_ne] using notFrameArea
  have notPrivateP : (name == p.entry.frameArea) = false := by simpa only [context.1] using notPrivate
  have snapshot : s.entry.input = a := by obtain ⟨_, related⟩ := data; exact related.snapshot.1
  cases constant : p.constants.find? (·.name == name) with
  | none =>
    have recipe : bufferPart ctx name length 0 = (do
        let home ← liftM (descriptor ctx.frame name)
        slot true 0 ctx.frame (if length then home.lengthOffset else home.baseOffset)) := by
      simp only [bufferPart, context.1, notPrivateP, Bool.false_eq_true, ite_false, constant]
    rw [recipe] at window
    obtain ⟨home, homeFound, loadWindow⟩ := window_lift whole _ _ start finish window
    obtain ⟨homeMember, base, len, baseInit, lenInit⟩ :=
      descriptor_input p candidate image static a ir s ctx context data name buffer home found notFrameArea homeFound
    let offset := if length then home.lengthOffset else home.baseOffset
    have slotMember : offset ∈ ctx.frame.slots := by
      cases length
      · exact live_is_slot ctx.frame _ (live_descriptor ctx.frame home homeMember).1
      · exact live_is_slot ctx.frame _ (live_descriptor ctx.frame home homeMember).2
    have init : SlotInitialized s (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset)) := by
      cases length with
      | false => simpa only [offset, Bool.false_eq_true, ite_false] using baseInit
      | true => simpa only [offset, ite_true] using lenInit
    have value : s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset)) 8 =
        (if length then BitVec.ofNat 64 buffer.length else buffer.base) := by
      cases length with
      | false => simpa only [offset, Bool.false_eq_true, ite_false] using base
      | true => simpa only [offset, ite_true] using len
    have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved
      _ start finish loadWindow
    obtain ⟨finishAt, aligned, _, instructions⟩ := Expressions.ActionSlice.code image _ start finish _
      (action_memoryAt true .x 0 6 (ctx.frame.offset + offset))
      (Expressions.ActionSliceAt.forget image labels all _ _ _ slice)
    have located := Expressions.located_slice image a s start _ (compactMemoryAt_linear _ _ _ _ _)
      instructions aligned snapshot pc
    obtain ⟨t, same, segment, tData, memory, initialized, loaded⟩ := encoded_scratch_load p candidate image static
      a ir s data (ctx.frame.offset + offset)
      (allocation_slot_bound p image.allocation static.allocation ctx.frame context.2.2.2.2.1 offset slotMember) init located
    refine ⟨t, segment, tData, ?_, loaded.trans value, memory, initialized⟩
    rw [same, Word.execute_machine, linear_pc _ _ (compactMemoryAt_linear _ _ _ _ _), pc, finishAt]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  | some pool =>
    obtain ⟨offset, member, offsetName, bufferBase, bufferLength⟩ :=
      pool_input p candidate image static a ir s ctx context data name buffer pool found notFrameArea constant
    cases length with
    | true =>
      have recipe : bufferPart ctx name true 0 = Certificate.constant 0 (BitVec.ofNat 64 pool.bytes.length) := by
        simp only [bufferPart, context.1, notPrivateP, Bool.false_eq_true, ite_false, constant]
        rfl
      rw [recipe] at window
      have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
      obtain ⟨finishAt, aligned, _, instructions⟩ := Expressions.ActionSlice.code image _ start finish _
        (action_constant 0 (BitVec.ofNat 64 pool.bytes.length))
        (Expressions.ActionSliceAt.forget image labels all _ _ _ slice)
      have located := Expressions.located_slice image a s start _ (compactConstant_linear _ _) instructions aligned snapshot pc
      obtain ⟨segment, tData, memory, initialized⟩ := encoded_pure p candidate image static a ir s data _
        (Expressions.PureCode.constant 0 (Or.inl rfl) _) located
      refine ⟨_, segment, tData, ?_, ?_, memory, initialized⟩
      · rw [Word.execute_machine, linear_pc _ _ (compactConstant_linear _ _), pc, finishAt]
        rw [BitVec.ofNat_add, BitVec.add_assoc]
      · rw [Word.execute_machine, compactConstant_value, bufferLength]
        rfl
    | false =>
      have recipe : bufferPart ctx name false 0 = emit (.adr 0 pool.name) := by
        simp only [bufferPart, context.1, notPrivateP, Bool.false_eq_true, ite_false, constant]
      rw [recipe] at window
      have labelValue : all[pool.name]? = some offset.offset := by
        rw [← offsetName]
        exact pool_label labels image.poolOffsets all
          (gatherLabels_wf whole.items 0 {} labels bytes .empty gathered) pools offset member
      have offsetFound : labelOffset all pool.name = .ok offset.offset := by
        simp only [labelOffset, requireSome, Std.TreeMap.Raw.get?_eq_getElem?, labelValue]
      let displacement := BitVec.ofInt 64 (Int.ofNat offset.offset - Int.ofNat start)
      have instruction : resolveItem labels all start (.adr 0 pool.name) = .ok (some (.adr false 0 displacement)) := by
        simp only [resolveItem, relativeLabel, offsetFound, bind, Except.bind, pure, Except.pure, displacement]
      have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
      obtain ⟨finishAt, aligned, _, instructions⟩ := Expressions.ActionSliceAt.emit_instruction image labels all
        (.adr 0 pool.name) (.adr false 0 displacement) start finish instruction slice
      have located := Expressions.located_single image a s start (.adr false 0 displacement) instructions aligned snapshot pc
      obtain ⟨segment, tData, memory, initialized⟩ := encoded_pure p candidate image static a ir s data _ (pure_adr displacement) located
      refine ⟨_, segment, tData, ?_, ?_, memory, initialized⟩
      · change s.machine.pc + 4 = a.imageBase + BitVec.ofNat 64 finish
        rw [pc, finishAt, BitVec.ofNat_add, BitVec.add_assoc]
        rfl
      · change (s.machine.writeX (reg 0) (s.machine.pc + displacement)).x 0 = buffer.base
        rw [write_reg_same, pc, bufferBase]
        exact Expressions.jump_address a.imageBase start offset.offset

#print axioms buffer_part
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
