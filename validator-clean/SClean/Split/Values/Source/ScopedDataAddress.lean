/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataAddress.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.AddressCode

/-!
[inferred] Strengthen the existing field-address proof with private scope;
its descriptor/pool values, safety and home relation are reused unchanged.

[inferred] Execute a field-address builder slice at its actual recipeExpression
endpoint, deriving descriptor reads and pool addresses from DataRel.
-- @ref LLP 0002.003#34-producers — connect actual field-address slices to safe encoded segments.
-/
namespace SClean.Split.Values.Source.ScopedData
open SPromote
open Validator
open Validator.Lower
open Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.Data
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem address_segment (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (stream : S4Homes.Recipe.Data.Stream image)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : S4Homes.Context) (context : S4Homes.Recipe.ContextAt S4Homes.atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (name : Name) (buffer : Buffer) (lookup : ir.frame.buffer name = .ok buffer)
    (layout : Layout) (field : Field) (fresh : Nat) (output : BuildState)
    (run : (S4Homes.fieldAddress ctx name layout field).run {fresh} = .ok ((), output))
    (before after : List Validator.Lower.FragmentV1.Encode.Item) (whole : stream.symbolic.items = before++output.items.reverse++after)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (itemBytes before)) :
    name ≠ p.entry.frameArea ∧ ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.x 0 = buffer.base+s.machine.x 0*BitVec.ofNat 64 layout.stride+BitVec.ofNat 64 field.offset ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (itemBytes before+itemBytes output.items.reverse) ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized := by
  have runs : S4Homes.Recipe.Data.BuildRuns (S4Homes.fieldAddress ctx name layout field) := ⟨{fresh}, (), output, run⟩
  have baseRuns := fieldAddress_runs_base ctx name layout field runs
  have notPrivate := bufferPart_nonprivate ctx name baseRuns
  have nonprivate : name ≠ p.entry.frameArea := by simpa only [context.2.1] using notPrivate
  have privateName : (name == ctx.program.entry.frameArea) = false := beq_eq_false_iff_ne.mpr notPrivate
  obtain ⟨oldPC, related⟩ := data
  have data : DataRel p image a ir s := ⟨oldPC, related⟩
  have base : s.machine.x 6 = a.frames := related.frameBase
  refine ⟨nonprivate, ?_⟩
  cases selectedPool : ctx.program.constants.find? (·.name == name) with
  | none =>
    obtain ⟨home, selected⟩ := descriptor_runs ctx name privateName selectedPool baseRuns
    obtain ⟨hm, baseValue, baseInit⟩ := S4Homes.Recipe.Data.descriptor_base static ctx context data name buffer lookup nonprivate home selected
    let code := S4Homes.Recipe.Data.addressPrefix layout ++ compactMemoryAt true .x 1 6 (ctx.frame.offset+home.baseOffset) ++ S4Homes.Recipe.Data.addressSuffix field
    have scratch : S4Homes.Recipe.Data.Scratch code := ((S4Homes.Recipe.Data.Scratch.addressPrefix layout).append
      (S4Homes.Recipe.Data.Scratch.load .x 1 6 _ (by decide) (Or.inr (Or.inl rfl)))).append (S4Homes.Recipe.Data.Scratch.addressSuffix field)
    have symbolicShape := S4Homes.Recipe.Data.symbolic_items (S4Homes.Recipe.Data.address_symbolic (layout := layout) (field := field)
      (S4Homes.Recipe.Data.descriptor_symbolic ctx name home privateName selectedPool selected)) run
    have itemEq : output.items.reverse = code.map Validator.Lower.FragmentV1.Encode.Item.instruction := by
      simpa only [code, List.map_append, List.nil_append, List.reverse_nil] using symbolicShape
    have slice := S4Homes.Recipe.Data.codeSlice_of_stream static stream before after code (by simpa only [itemEq] using whole)
    have located := S4Homes.Recipe.Data.CodeSlice.located (s := s) slice scratch.linear related.snapshot.1 pc
    let middle := Word.execute (S4Homes.Recipe.Data.addressPrefix layout) s
    have middleBase : middle.machine.x 6 = a.frames := by
      rw [Word.execute_machine]
      exact ((S4Homes.Recipe.Data.Scratch.addressPrefix layout).other s.machine 6 (by decide) (by decide) (by decide) (by decide) (by decide)).trans related.frameBase
    have middleInit : middle.initialized = s.initialized := execute_no_stores _ _ (S4Homes.Recipe.Data.Scratch.addressPrefix layout).noStores
    have safeLoad : Word.Safe (compactMemoryAt true .x 1 6 (ctx.frame.offset+home.baseOffset)) middle := by
      refine compactSlot_safe p a middle 1 _ true middleBase ?_ related.artifactEntry.frameNoWrap ?_ ?_
      · rw [show middle.entry = s.entry from Word.execute_entry _ _]
        rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
        exact privateFrameRegion_mem p a
      · apply allocation_slot_bound p image.allocation static.allocation ctx.frame context.2.2.2.2.2.1
        apply Simulation.Statements.Data.nonHome_slot
        simp [Simulation.Statements.Data.nonHomes, List.mem_flatMap]
        exact Or.inl ⟨home, hm, by simp⟩
      · intro _
        simpa only [SlotInitialized, middleInit] using baseInit
    have safe : Word.Safe code s := by
      apply (Word.safe_append _ _ s).mpr
      refine ⟨(Word.safe_append _ _ s).mpr ⟨addressPrefix_safe layout s, safeLoad⟩, addressSuffix_safe field _⟩
    obtain ⟨segment, data'⟩ := scratch.execute static data located safe
    have slot : home.baseOffset ∈ ctx.frame.slots := by
      have member : home.baseOffset ∈ ctx.frame.descriptors.flatMap (fun home => [home.baseOffset,home.lengthOffset]) :=
        List.mem_flatMap.mpr ⟨home,hm,by simp⟩
      simp only [FunctionFrame.slots,List.mem_append,member,or_true,true_or]
    have bounds := FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame ctx.frame context.2.2.2.2.2.1 home.baseOffset slot
    have scope := EntryScope.free_path scopeFrame codeBase code s (FreeRecipes.descriptor_address layout field _ bounds.1 bounds.2)
    have bytes : itemBytes output.items.reverse = 4*code.length := by rw [itemEq, S4Homes.Recipe.Data.itemBytes_instructions]
    refine ⟨Word.execute code s, ⟨code,rfl,located,safe,scope⟩, data', ?_, ?_, ?_, execute_no_stores _ _ scratch.noStores⟩
    · rw [Word.execute_machine, show code = fieldAddressFromDescriptor (ctx.frame.offset+home.baseOffset) layout.stride field.offset from
        descriptorAddress_code layout field _, fieldAddressFromDescriptor_value, base, baseValue]
    · rw [Word.execute_machine, linear_pc _ _ scratch.linear, pc, bytes, BitVec.ofNat_add, BitVec.add_assoc]
    · rw [Word.execute_machine]; exact scratch.memory _
  | some pool =>
    obtain ⟨_, offset, offsetMember, offsetName, baseValue⟩ := S4Homes.Recipe.Data.pool_base static ctx context data name buffer lookup nonprivate pool
      (by simpa only [context.2.1] using selectedPool)
    have labelsWF := (S4Homes.Recipe.Data.gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty stream.gathered).1
    have poolLookup : stream.allLabels.get? pool.name = some offset.offset := by
      have poolName : pool.name = name := by simpa only [beq_iff_eq] using List.find?_some selectedPool
      have same : pool.name = offset.name := poolName.trans offsetName.symm
      rw [same]
      exact (S4Homes.Recipe.Data.withPools_properties _ _ _ labelsWF stream.pools).2.2 offset offsetMember
    let code := poolAddressCode layout field (itemBytes before) offset.offset
    have scratch : S4Homes.Recipe.Data.Scratch code := ((S4Homes.Recipe.Data.Scratch.addressPrefix layout).append (S4Homes.Recipe.Data.Scratch.adr _)).append (S4Homes.Recipe.Data.Scratch.addressSuffix field)
    have symbolicShape := S4Homes.Recipe.Data.symbolic_items (S4Homes.Recipe.Data.address_symbolic (layout := layout) (field := field)
      (S4Homes.Recipe.Data.pool_symbolic ctx name pool privateName selectedPool)) run
    have itemEq : output.items.reverse = (S4Homes.Recipe.Data.addressPrefix layout).map Validator.Lower.FragmentV1.Encode.Item.instruction ++ [.adr 1 pool.name] ++
        (S4Homes.Recipe.Data.addressSuffix field).map Validator.Lower.FragmentV1.Encode.Item.instruction := by simpa only [List.reverse_nil, List.nil_append] using symbolicShape
    have resolved : resolveItems stream.labels stream.allLabels output.items.reverse (itemBytes before) = .ok code := by
      rw [itemEq]
      exact resolve_poolAddress stream layout field pool.name offset.offset (itemBytes before) poolLookup
    have slice := S4Homes.Recipe.Data.codeSlice_of_resolved_stream static stream before after output.items.reverse code whole resolved
    have located := S4Homes.Recipe.Data.CodeSlice.located (s := s) slice scratch.linear related.snapshot.1 pc
    have safe : Word.Safe code s := by
      apply (Word.safe_append _ _ s).mpr
      refine ⟨(Word.safe_append _ _ s).mpr ⟨addressPrefix_safe layout s, ?_⟩, addressSuffix_safe field _⟩
      exact Word.safe_of_no_access _ _ (by intro i hi state; have same := List.mem_singleton.mp hi; subst i; rfl)
    obtain ⟨segment, data'⟩ := scratch.execute static data located safe
    have scope := EntryScope.free_path scopeFrame codeBase code s (FreeRecipes.pool_address layout field _ _)
    have bytes := S4Homes.Recipe.Data.resolveItems_length output.items.reverse (itemBytes before) stream.labels stream.allLabels code resolved
    refine ⟨Word.execute code s, ⟨code,rfl,located,safe,scope⟩, data', ?_, ?_, ?_, execute_no_stores _ _ scratch.noStores⟩
    · rw [Word.execute_machine, poolAddress_value a layout field _ _ s.machine pc, baseValue]
    · rw [Word.execute_machine, linear_pc _ _ scratch.linear, pc, bytes, BitVec.ofNat_add, BitVec.add_assoc]
    · rw [Word.execute_machine]; exact scratch.memory _

#print axioms address_segment
end SClean.Split.Values.Source.ScopedData
