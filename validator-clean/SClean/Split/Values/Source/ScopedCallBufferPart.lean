/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallBufferPart.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.FreeRecipes
import SClean.Split.Values.Source.ScopedExpressions
import S4Homes.Recipe.CallRows.CallEntry.BufferPart

/-!
[inferred] Strengthen actual call-entry storage paths with public scope while
retaining the configured source, allocation and complete home-relation proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through private call setup and callee ingress.
-/
namespace SClean.Split.Values.Source.ScopedCall
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.CallEntry
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.CallEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem encoded_scratch_load (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (offset : Nat) (bound : offset + 8 ≤ p.entry.frameBytes) (addressAligned : offset%8 = 0)
    (initialized : SlotInitialized s (a.frames + BitVec.ofNat 64 offset))
    (located : Word.Located image (compactMemoryAt true .x 0 6 offset) s) :
    ∃ t, t = Word.execute (compactMemoryAt true .x 0 6 offset) s ∧ PublicSegments.Segment image scopeFrame codeBase s t ∧
      DataRel p image a ir t ∧ t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧
      t.machine.x 0 = s.machine.mem.readLE (a.frames + BitVec.ofNat 64 offset) 8 := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  let code := compactMemoryAt true .x 0 6 offset
  have memory : (Word.execute code s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact compactMemoryAt_load_mem _ _ _ _ _ (by decide)
  have init := execute_no_stores code s (compactLoad_no_stores 0 6 offset)
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  have scope := EntryScope.free_path scopeFrame codeBase code s (FreeRecipes.frame true 0 offset addressAligned (by omega))
  refine ⟨Word.execute code s,rfl,⟨_,rfl,located,?_,scope⟩, ?_, memory, init, ?_⟩
  · refine compactSlot_safe p a s 0 offset true base ?_ related.artifactEntry.frameNoWrap bound (fun _ => initialized)
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  · apply dataRel_readOnly p image a ir (withPC s pc) _ related memory init (Word.execute_entry code s)
      ?_ reserved.2.1 reserved.1 reserved.2.2
    intro frame hf home hh r hr
    have bounds := (allocated_register_bounds p image.allocation static.allocation frame hf home hh r hr).1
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
    exact compactMemoryAt_load_other _ _ _ _ _ _ (by decide) nonzero scratch
  · rw [Word.execute_machine]
    simpa only [base, Arm64.Size.bytes, BitVec.setWidth_eq] using compactMemoryAt_load s.machine .x 0 6 offset (by decide) (by decide)

theorem encoded_pure (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (code : List Arm64.Instr) (pureCode : Simulation.Expressions.PureCode code)
    (located : Word.Located image code s) :
    PublicSegments.Segment image scopeFrame codeBase s (Word.execute code s) ∧ DataRel p image a ir (Word.execute code s) ∧
      (Word.execute code s).machine.mem = s.machine.mem ∧
      (Word.execute code s).initialized = s.initialized := by
  obtain ⟨pc, related⟩ := data
  have memory : (Word.execute code s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact pureCode.mem s.machine
  have initialized := pureCode.initialized s
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨⟨code, rfl, located, Word.safe_of_no_access code s pureCode.access,FreeRecipes.no_access scopeFrame codeBase code s pureCode.access⟩, ?_, memory, initialized⟩
  apply R3.dataRel_readOnly p image a ir (withPC s pc) _ related memory initialized
    (Word.execute_entry code s) ?_ reserved.2.1 reserved.1 reserved.2.2
  intro layout hl home hm r hr
  have bounds := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r hr).1
  have h0 : r ≠ (0 : Fin 31) := by intro e; have := congrArg Fin.val e; change r.val = 0 at this; omega
  have h1 : r ≠ (1 : Fin 31) := by intro e; have := congrArg Fin.val e; change r.val = 1 at this; omega
  rw [Word.execute_machine]
  exact pureCode.other s.machine r h0 h1
theorem buffer_part (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : S4Homes.Context) (context : S4Homes.Recipe.CallRows.ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (name : Name) (buffer : Buffer) (found : ir.frame.buffer name = .ok buffer)
    (length : Bool) (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (S4Homes.bufferPart ctx name length 0) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.x 0 = (if length then BitVec.ofNat 64 buffer.length else buffer.base) ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized := by
  have notFrameArea : name ≠ p.entry.frameArea := by
    intro same
    obtain ⟨_, _, _, _, _, run, _⟩ := window
    simp only [S4Homes.bufferPart, context.2.1, same, beq_self_eq_true, ite_true] at run
    cases run
  have notPrivate : (name == ctx.program.entry.frameArea) = false := by
    simpa only [context.2.1, beq_eq_false_iff_ne] using notFrameArea
  have notPrivateP : (name == p.entry.frameArea) = false := by simpa only [context.2.1] using notPrivate
  have snapshot : s.entry.input = a := by obtain ⟨_, related⟩ := data; exact related.snapshot.1
  cases constant : p.constants.find? (·.name == name) with
  | none =>
    have recipe : S4Homes.bufferPart ctx name length 0 = (do
        let home ← liftM (descriptor ctx.frame name)
        slot true 0 ctx.frame (if length then home.lengthOffset else home.baseOffset)) := by
      simp only [S4Homes.bufferPart, context.2.1, notPrivateP, Bool.false_eq_true, ite_false, constant]
    rw [recipe] at window
    obtain ⟨home, homeFound, loadWindow⟩ := S4Homes.Recipe.CallRows.CallEntry.window_lift whole _ _ start finish window
    obtain ⟨homeMember, base, len, baseInit, lenInit⟩ :=
      S4Homes.Recipe.CallRows.CallEntry.descriptor_input p candidate image static a ir s ctx context data name buffer home found notFrameArea homeFound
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
    have slice := S4Homes.Recipe.CallRows.CallEntry.window_resolved p candidate image static whole labels all bytes gathered pools resolved
      _ start finish loadWindow
    obtain ⟨finishAt, aligned, _, instructions⟩ := S4Homes.Recipe.CallRows.CallEntry.ActionSliceAt.code image labels all _ start finish _
      (R3.action_memoryAt true .x 0 6 (ctx.frame.offset + offset))
      slice
    have located := Simulation.Expressions.located_slice image a s start _ (compactMemoryAt_linear _ _ _ _ _)
      instructions aligned snapshot pc
    obtain ⟨t, same, segment, tData, memory, initialized, loaded⟩ := encoded_scratch_load scopeFrame codeBase p candidate image static smallFrame smallImage
      a ir s data (ctx.frame.offset + offset)
      (allocation_slot_bound p image.allocation static.allocation ctx.frame context.2.2.2.2.2.1 offset slotMember)
      (FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame ctx.frame context.2.2.2.2.2.1 offset slotMember).1 init located
    refine ⟨t, segment, tData, ?_, loaded.trans value, memory, initialized⟩
    rw [same, Word.execute_machine, linear_pc _ _ (compactMemoryAt_linear _ _ _ _ _), pc, finishAt]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  | some pool =>
    obtain ⟨offset, member, offsetName, bufferBase, bufferLength⟩ :=
      S4Homes.Recipe.CallRows.CallEntry.pool_input p candidate image static a ir s ctx context data name buffer pool found notFrameArea constant
    cases length with
    | true =>
      have recipe : S4Homes.bufferPart ctx name true 0 = FragmentV1Alloc.constant 0 (BitVec.ofNat 64 pool.bytes.length) := by
        simp only [S4Homes.bufferPart, context.2.1, notPrivateP, Bool.false_eq_true, ite_false, constant]
        rfl
      rw [recipe] at window
      have slice := S4Homes.Recipe.CallRows.CallEntry.window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
      obtain ⟨finishAt, aligned, _, instructions⟩ := S4Homes.Recipe.CallRows.CallEntry.ActionSliceAt.code image labels all _ start finish _
        (R3.action_constant 0 (BitVec.ofNat 64 pool.bytes.length))
        slice
      have located := Simulation.Expressions.located_slice image a s start _ (compactConstant_linear _ _) instructions aligned snapshot pc
      obtain ⟨segment, tData, memory, initialized⟩ := encoded_pure scopeFrame codeBase p candidate image static smallFrame smallImage a ir s data _
        (Simulation.Expressions.PureCode.constant 0 (Or.inl rfl) _) located
      refine ⟨_, segment, tData, ?_, ?_, memory, initialized⟩
      · rw [Word.execute_machine, linear_pc _ _ (compactConstant_linear _ _), pc, finishAt]
        rw [BitVec.ofNat_add, BitVec.add_assoc]
      · rw [Word.execute_machine, compactConstant_value, bufferLength]
        rfl
    | false =>
      have recipe : S4Homes.bufferPart ctx name false 0 = emit (.adr 0 pool.name) := by
        simp only [S4Homes.bufferPart, context.2.1, notPrivateP, Bool.false_eq_true, ite_false, constant]
      rw [recipe] at window
      have labelValue : all[pool.name]? = some offset.offset := by
        rw [← offsetName]
        exact pool_label labels image.poolOffsets all
          (S4Homes.Recipe.CallRows.CallEntry.gatherLabels_wf whole.items 0 {} labels bytes .empty gathered) pools offset member
      have offsetFound : labelOffset all pool.name = .ok offset.offset := by
        simp only [labelOffset, requireSome, Std.TreeMap.Raw.get?_eq_getElem?, labelValue]
      let displacement := BitVec.ofInt 64 (Int.ofNat offset.offset - Int.ofNat start)
      have instruction : resolveItem labels all start (.adr 0 pool.name) = .ok (some (.adr false 0 displacement)) := by
        simp only [resolveItem, relativeLabel, offsetFound, bind, Except.bind, pure, Except.pure, displacement]
      have slice := S4Homes.Recipe.CallRows.CallEntry.window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
      obtain ⟨finishAt, aligned, _, instructions⟩ := S4Homes.Recipe.CallRows.CallEntry.ActionSliceAt.emit_instruction image labels all
        (.adr 0 pool.name) (.adr false 0 displacement) start finish instruction slice
      have located := Simulation.Expressions.located_single image a s start (.adr false 0 displacement) instructions aligned snapshot pc
      obtain ⟨segment, tData, memory, initialized⟩ := encoded_pure scopeFrame codeBase p candidate image static smallFrame smallImage a ir s data _ (pure_adr displacement) located
      refine ⟨_, segment, tData, ?_, ?_, memory, initialized⟩
      · change s.machine.pc + 4 = a.imageBase + BitVec.ofNat 64 finish
        rw [pc, finishAt, BitVec.ofNat_add, BitVec.add_assoc]
        rfl
      · change (s.machine.writeX (reg 0) (s.machine.pc + displacement)).x 0 = buffer.base
        rw [write_reg_same, pc, bufferBase]
        exact Simulation.Expressions.jump_address a.imageBase start offset.offset

#print axioms buffer_part
end SClean.Split.Values.Source.ScopedCall
