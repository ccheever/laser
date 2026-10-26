import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.StoreRegister
import S4Homes.R3.ReadOnly

/-!
[observed] Port of S3 buffer-word reads transport through memory-preserving S4 data.
-- @ref LLP 0002.003#118-s4-the-route — recover explicit and immutable buffer descriptors without home backing.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Showcase.FragmentV1.Hoare.CoreRules
open Simulation.Frames
open Simulation.Frames.CallEntry (pool_label pure_adr)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 1500000

theorem context_descriptors (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (context : ContextAt p image ir ctx) (data : DataRel p image a ir s) :
    DescriptorRel a ir.frame ctx.frame s := by
  obtain ⟨_, related⟩ := data
  obtain ⟨layout, member, function, _, descriptor⟩ := related.current
  have same := layout_unique p candidate image static layout ctx.frame member context.2.2.2.2.2.1
    (function.trans context.2.2.2.2.2.2.1.symm)
  simpa only [same, DescriptorRel, SlotInitialized, withPC] using descriptor

theorem buffer_not_frames (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (name : Name) (buffer : Buffer) (found : ir.frame.buffer name = .ok buffer)
    (notFrameArea : name ≠ p.entry.frameArea) : buffer.role ≠ .frames := by
  obtain ⟨_, related⟩ := data
  obtain ⟨_, _, _, _, _, _, _, privateName⟩ := related.frameShape.1
  intro frames
  exact notFrameArea ((buffer_name found).symm.trans (privateName buffer (buffer_member found) frames))

theorem pool_input (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (context : ContextAt p image ir ctx) (data : DataRel p image a ir s)
    (name : Name) (buffer : Buffer) (pool : Constant)
    (bufferFound : ir.frame.buffer name = .ok buffer) (notFrameArea : name ≠ p.entry.frameArea)
    (poolFound : p.constants.find? (·.name == name) = some pool) :
    ∃ offset ∈ image.poolOffsets, offset.name = pool.name ∧
      buffer.base = a.imageBase + BitVec.ofNat 64 offset.offset ∧ buffer.length = pool.bytes.length := by
  have poolMember := List.mem_of_find?_eq_some poolFound
  have poolName : pool.name = name := by simpa using List.find?_some poolFound
  have names := List.nodup_append.mp (context_buffer_names p candidate image static ir ctx context)
  have descriptors := context_descriptors p candidate image static a ir s ctx context data
  have notPrivate := buffer_not_frames p image a ir s data name buffer bufferFound notFrameArea
  have constant : buffer.role = .constant := by
    by_cases constant : buffer.role = .constant
    · exact constant
    · obtain ⟨home, hm, homeName, _⟩ := descriptors buffer (buffer_member bufferFound)
        notPrivate (Or.inl constant)
      exact False.elim (names.2.2 home.name (List.mem_map.mpr ⟨home, hm, rfl⟩)
        pool.name (List.mem_map.mpr ⟨pool, poolMember, rfl⟩)
        (homeName.trans ((buffer_name bufferFound).trans poolName.symm)))
  obtain ⟨_, related⟩ := data
  obtain ⟨region, regionMember, regionName, base, length, _, _, identity⟩ :=
    related.constants ir.frame (by simp) buffer (buffer_member bufferFound) constant
  have named : buffer.name = region.name := identity
    (List.mem_map.mpr ⟨pool, poolMember, poolName.trans (buffer_name bufferFound).symm⟩)
  obtain ⟨actual, actualMember, foundRegion⟩ := List.mem_filterMap.mp regionMember
  cases placementFound : a.pools.find? (·.name == actual.name) with
  | none => simp [poolRegions, placementFound] at foundRegion
  | some placement =>
    have regionEq : (⟨actual.name, .constant, placement.base, actual.bytes.length,
        actual.alignment, false⟩ : Showcase.FragmentV1.Region) = region := by
      simpa only [placementFound, Option.map_some, Option.some.injEq] using foundRegion
    have actualEq : actual = pool := key_injective (·.name) p.constants names.2.1 actual pool
      actualMember poolMember ((congrArg Showcase.FragmentV1.Region.name regionEq).trans
        (named.symm.trans ((buffer_name bufferFound).trans poolName.symm)))
    subst actual
    have placementMember := List.mem_of_find?_eq_some placementFound
    rw [related.artifactEntry.pools] at placementMember
    obtain ⟨offset, offsetMember, offsetEq⟩ := List.mem_map.mp placementMember
    have placementName : placement.name = pool.name := by simpa using List.find?_some placementFound
    refine ⟨offset, offsetMember, (congrArg PoolPlacement.name offsetEq).trans placementName, ?_, ?_⟩
    · rw [← regionEq] at base
      exact base.trans (congrArg PoolPlacement.base offsetEq).symm
    · simpa only [← regionEq] using length
theorem encoded_scratch_load (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (offset : Nat) (bound : offset + 8 ≤ p.entry.frameBytes)
    (initialized : SlotInitialized s (a.frames + BitVec.ofNat 64 offset))
    (located : Word.Located image (compactMemoryAt true .x 0 6 offset) s) :
    ∃ t, t = Word.execute (compactMemoryAt true .x 0 6 offset) s ∧ Word.Segment image s t ∧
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
  refine ⟨Word.execute code s, rfl, ⟨_, rfl, located, ?_⟩, ?_, memory, init, ?_⟩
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
theorem encoded_pure (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (code : List Arm64.Instr) (pureCode : Simulation.Expressions.PureCode code)
    (located : Word.Located image code s) :
    Word.Segment image s (Word.execute code s) ∧ DataRel p image a ir (Word.execute code s) ∧
      (Word.execute code s).machine.mem = s.machine.mem ∧
      (Word.execute code s).initialized = s.initialized := by
  obtain ⟨pc, related⟩ := data
  have memory : (Word.execute code s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact pureCode.mem s.machine
  have initialized := pureCode.initialized s
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨⟨code, rfl, located, Word.safe_of_no_access code s pureCode.access⟩, ?_, memory, initialized⟩
  apply R3.dataRel_readOnly p image a ir (withPC s pc) _ related memory initialized
    (Word.execute_entry code s) ?_ reserved.2.1 reserved.1 reserved.2.2
  intro layout hl home hm r hr
  have bounds := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r hr).1
  have h0 : r ≠ (0 : Fin 31) := by intro e; have := congrArg Fin.val e; change r.val = 0 at this; omega
  have h1 : r ≠ (1 : Fin 31) := by intro e; have := congrArg Fin.val e; change r.val = 1 at this; omega
  rw [Word.execute_machine]
  exact pureCode.other s.machine r h0 h1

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
  have unique := (List.nodup_append.mp (context_buffer_names p candidate image static ir ctx context)).1
  have equal := key_injective (·.name) ctx.frame.descriptors unique actual home member homeFacts.1
    (actualName.trans ((buffer_name found).trans homeFacts.2.symm))
  subst actual
  refine ⟨homeFacts.1, ?_, ?_, ?_, ?_⟩
  · simpa only [BitVec.ofNat_add, BitVec.add_assoc] using base
  · simpa only [BitVec.ofNat_add, BitVec.add_assoc] using length
  · simpa only [BitVec.ofNat_add, BitVec.add_assoc, SlotInitialized] using baseInit
  · simpa only [BitVec.ofNat_add, BitVec.add_assoc, SlotInitialized] using lengthInit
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
    simp only [bufferPart, context.2.1, same, beq_self_eq_true, ite_true] at run
    cases run
  have notPrivate : (name == ctx.program.entry.frameArea) = false := by
    simpa only [context.2.1, beq_eq_false_iff_ne] using notFrameArea
  have notPrivateP : (name == p.entry.frameArea) = false := by simpa only [context.2.1] using notPrivate
  have snapshot : s.entry.input = a := by obtain ⟨_, related⟩ := data; exact related.snapshot.1
  cases constant : p.constants.find? (·.name == name) with
  | none =>
    have recipe : bufferPart ctx name length 0 = (do
        let home ← liftM (descriptor ctx.frame name)
        slot true 0 ctx.frame (if length then home.lengthOffset else home.baseOffset)) := by
      simp only [bufferPart, context.2.1, notPrivateP, Bool.false_eq_true, ite_false, constant]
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
    obtain ⟨finishAt, aligned, _, instructions⟩ := ActionSliceAt.code image labels all _ start finish _
      (R3.action_memoryAt true .x 0 6 (ctx.frame.offset + offset))
      slice
    have located := Simulation.Expressions.located_slice image a s start _ (compactMemoryAt_linear _ _ _ _ _)
      instructions aligned snapshot pc
    obtain ⟨t, same, segment, tData, memory, initialized, loaded⟩ := encoded_scratch_load p candidate image static
      a ir s data (ctx.frame.offset + offset)
      (allocation_slot_bound p image.allocation static.allocation ctx.frame context.2.2.2.2.2.1 offset slotMember) init located
    refine ⟨t, segment, tData, ?_, loaded.trans value, memory, initialized⟩
    rw [same, Word.execute_machine, linear_pc _ _ (compactMemoryAt_linear _ _ _ _ _), pc, finishAt]
    rw [BitVec.ofNat_add, BitVec.add_assoc]
  | some pool =>
    obtain ⟨offset, member, offsetName, bufferBase, bufferLength⟩ :=
      pool_input p candidate image static a ir s ctx context data name buffer pool found notFrameArea constant
    cases length with
    | true =>
      have recipe : bufferPart ctx name true 0 = FragmentV1Alloc.constant 0 (BitVec.ofNat 64 pool.bytes.length) := by
        simp only [bufferPart, context.2.1, notPrivateP, Bool.false_eq_true, ite_false, constant]
        rfl
      rw [recipe] at window
      have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
      obtain ⟨finishAt, aligned, _, instructions⟩ := ActionSliceAt.code image labels all _ start finish _
        (R3.action_constant 0 (BitVec.ofNat 64 pool.bytes.length))
        slice
      have located := Simulation.Expressions.located_slice image a s start _ (compactConstant_linear _ _) instructions aligned snapshot pc
      obtain ⟨segment, tData, memory, initialized⟩ := encoded_pure p candidate image static a ir s data _
        (Simulation.Expressions.PureCode.constant 0 (Or.inl rfl) _) located
      refine ⟨_, segment, tData, ?_, ?_, memory, initialized⟩
      · rw [Word.execute_machine, linear_pc _ _ (compactConstant_linear _ _), pc, finishAt]
        rw [BitVec.ofNat_add, BitVec.add_assoc]
      · rw [Word.execute_machine, compactConstant_value, bufferLength]
        rfl
    | false =>
      have recipe : bufferPart ctx name false 0 = emit (.adr 0 pool.name) := by
        simp only [bufferPart, context.2.1, notPrivateP, Bool.false_eq_true, ite_false, constant]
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
      obtain ⟨finishAt, aligned, _, instructions⟩ := ActionSliceAt.emit_instruction image labels all
        (.adr 0 pool.name) (.adr false 0 displacement) start finish instruction slice
      have located := Simulation.Expressions.located_single image a s start (.adr false 0 displacement) instructions aligned snapshot pc
      obtain ⟨segment, tData, memory, initialized⟩ := encoded_pure p candidate image static a ir s data _ (pure_adr displacement) located
      refine ⟨_, segment, tData, ?_, ?_, memory, initialized⟩
      · change s.machine.pc + 4 = a.imageBase + BitVec.ofNat 64 finish
        rw [pc, finishAt, BitVec.ofNat_add, BitVec.add_assoc]
        rfl
      · change (s.machine.writeX (reg 0) (s.machine.pc + displacement)).x 0 = buffer.base
        rw [write_reg_same, pc, bufferBase]
        exact Simulation.Expressions.jump_address a.imageBase start offset.offset

#print axioms buffer_part
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
