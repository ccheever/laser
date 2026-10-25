import S4Homes.R4.DescriptorSeparation
import Validator.Lower.FragmentV1.Simulation.Boundary.DescriptorValues

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/DescriptorValues.lean`; S3 source stays unchanged.
[inferred] The six derived descriptor values follow from captured scalar
inputs and the shared descriptor recipe. The immediately following parameter
reloads preserve every descriptor byte.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive descriptor values through the complete actual prologue.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false

attribute [local irreducible] preparationCode Word.execute Lower.execList DescriptorInit.Separate

theorem descriptor_final_frame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (hb : raw.x 6 = a.frames) (slot : SlotOwner × Nat) (hm : slot ∈ descriptorTargets entry.homes) :
    (Lower.execList (preparationCode entry.homes) raw).mem.readLE (a.frames+BitVec.ofNat 64 (entry.ctx.frame.offset+slot.2)) 8 =
      (Lower.execList entry.homes.ingressCode raw).mem.readLE (a.frames+BitVec.ofNat 64 (entry.ctx.frame.offset+slot.2)) 8 := by
  simp only [preparationCode, Lower.execList_append, reload_mem]

theorem preparation_derived_values (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    DerivedValues entry.homes a (Word.execute (preparationCode entry.homes) (lift p a raw)).machine.mem := by
  let slots := rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)
  let captured := Lower.execList (capture slots) raw
  have hb : raw.x 6 = a.frames := he.2.2.2.2.2.2.2.2
  have hbc : captured.x 6 = a.frames := (capture_other slots raw 6 (by decide)).trans hb
  have disjoint := raw_capture_disjoint p candidate image h entry a raw.mem ir ha.frameNoWrap hir
  have capValue (j : Fin 7) := capture_value slots raw a.frames hb disjoint (rawSaveSlots_no_scratch _ _)
    (⟨j.val,by omega⟩,entry.homes.arguments j) (rawSave_arg entry.homes.arguments _ j)
  have lengthValue : captured.mem.readLE
      (a.frames+BitVec.ofNat 64 (entry.ctx.frame.offset+entry.homes.logicalLength.offset)) 8 = BitVec.ofNat 64 a.n :=
    (capValue 1).trans he.2.2.2.1
  have capacityValue : captured.mem.readLE
      (a.frames+BitVec.ofNat 64 (entry.ctx.frame.offset+entry.homes.tokenCapacity.offset)) 8 = BitVec.ofNat 64 a.tokenCapacity :=
    (capValue 3).trans he.2.2.2.2.2.1
  have levelsValue : captured.mem.readLE
      (a.frames+BitVec.ofNat 64 (entry.ctx.frame.offset+entry.homes.levels.baseOffset)) 8 = a.scratch :=
    (capValue 5).trans he.2.2.2.2.2.2.2.1
  obtain ⟨targets,sources⟩ := descriptor_separation p candidate image h entry a raw.mem ir ha.frameNoWrap hir
  have derived := DescriptorInit.ingress_values entry.ctx.program.entry entry.homes.source entry.homes.tokens
    entry.homes.refusals entry.homes.levels entry.homes.saved entry.ctx.frame.offset
    entry.homes.logicalLength.offset entry.homes.tokenCapacity.offset captured a.frames a.scratch a.n a.tokenCapacity
    hbc lengthValue capacityValue levelsValue targets sources
  have ingressMemory : (Lower.execList entry.homes.ingressCode raw).mem =
      (Lower.execList (DescriptorInit.code (descriptorOps entry.homes)) captured).mem := by
    have actual : entry.homes.ingressCode = capture slots ++ derivedCode entry.homes := by
      simp only [EntryHomes.ingressCode,derivedCode,slots,List.append_assoc]
    rw [actual,Lower.execList_append]
    exact derivedCode_mem entry.homes captured
  have ingressValues : DerivedValues entry.homes a (Lower.execList entry.homes.ingressCode raw).mem := by
    rw [ingressMemory]
    exact derived
  have frame (slot : SlotOwner × Nat) (hm : slot ∈ descriptorTargets entry.homes) :=
    descriptor_final_frame p candidate image h entry a raw ha.frameNoWrap hb slot hm
  unfold DerivedValues at ingressValues ⊢
  rw [Word.execute_machine]
  obtain ⟨hs,ht,hr,hl,hv,hb'⟩ := ingressValues
  refine ⟨?_,?_,?_,?_,?_,?_⟩
  · exact (frame (.descriptorLength entry.homes.source.name,entry.homes.source.lengthOffset) (by simp [descriptorTargets])).trans hs
  · exact (frame (.descriptorLength entry.homes.tokens.name,entry.homes.tokens.lengthOffset) (by simp [descriptorTargets])).trans ht
  · exact (frame (.descriptorLength entry.homes.refusals.name,entry.homes.refusals.lengthOffset) (by simp [descriptorTargets])).trans hr
  · exact (frame (.descriptorLength entry.homes.levels.name,entry.homes.levels.lengthOffset) (by simp [descriptorTargets])).trans hl
  · exact (frame (.descriptorLength entry.homes.saved.name,entry.homes.saved.lengthOffset) (by simp [descriptorTargets])).trans hv
  · exact (frame (.descriptorBase entry.homes.saved.name,entry.homes.saved.baseOffset) (by simp [descriptorTargets])).trans hb'

#print axioms preparation_derived_values
end Validator.Lower.FragmentV1.S4Homes.R4
