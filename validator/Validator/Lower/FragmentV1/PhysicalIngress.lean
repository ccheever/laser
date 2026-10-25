import Validator.Lower.FragmentV1.RawPrefix
import Validator.Lower.FragmentV1.DescriptorSafety
import Validator.Lower.FragmentV1.ZeroInit

/-!
[inferred] Complete physical entry-prefix composition: capture, derive
descriptors, zero nonparameter homes, reload assigned value parameters.
All execution monitors follow from public entry facts and a static intention
prefix. The remaining StateRel v2 obligation is Simulation.entry_stateRel.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose the entire physical prologue before body simulation.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

namespace DescriptorInit
theorem Op.linear (op : Op) : Recipe.linear op.code = true := by
  cases op <;> simp [Op.code, constantSlot, copySlot, addSlot,
    compactMemoryAt_linear, Recipe.add, sequential]

theorem code_linear (ops : List Op) : linear (code ops) = true := by
  induction ops with
  | nil => rfl
  | cons op rest ih => simp only [code_cons, linear_append, Op.linear, ih, Bool.and_self]
end DescriptorInit

/-- Static slot references and bounds; this record asserts no execution or
source-to-machine refinement. All offsets are absolute from x6. -/
structure EntryPreparation (p : Program) where
  arguments : Fin 7 → Nat
  link : Nat
  descriptors : List DescriptorInit.Op
  zeroed : List Nat
  parameters : List RegisterSlot
  captureBounds : ∀ slot ∈ rawSaveSlots arguments link, slot.2+8 ≤ p.entry.frameBytes
  descriptorBounds : ∀ op ∈ descriptors, op.target+8 ≤ p.entry.frameBytes
  descriptorSources : ∀ op ∈ descriptors, ∀ source, op.source = some source →
    ∃ r, (r,source) ∈ rawSaveSlots arguments link
  zeroBounds : ∀ off ∈ zeroed, off+8 ≤ p.entry.frameBytes
  parameterSources : ∀ slot ∈ parameters, ∃ r, (r,slot.2) ∈ rawSaveSlots arguments link
  parameterRegisters : ∀ slot ∈ parameters, slot.1 ≠ 6

def EntryPreparation.code (prep : EntryPreparation p) : List Arm64.Instr :=
  rawSave prep.arguments prep.link ++ DescriptorInit.code prep.descriptors ++
    zeroHomes prep.zeroed ++ restoreSlots prep.parameters

theorem EntryPreparation.linear (prep : EntryPreparation p) : linear prep.code = true := by
  simp only [EntryPreparation.code, linear_append, rawSave_linear, DescriptorInit.code_linear,
    zeroHomes_linear, restoreSlots_linear, Bool.and_self]

theorem EntryPreparation.safe (prep : EntryPreparation p) (a : EntryInput) (raw : Arm64.State)
    (hb : raw.x 6 = a.frames) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64) :
    Word.Safe prep.code (lift p a raw) := by
  let s0 := lift p a raw
  let s1 := Word.execute (rawSave prep.arguments prep.link) s0
  let s2 := Word.execute (DescriptorInit.code prep.descriptors) s1
  let s3 := Word.execute (zeroHomes prep.zeroed) s2
  have hregions : frameRegion p a ∈ s0.entry.regions := by simp [s0, frameRegion, privateFrameRegion, lift, entryRegions]
  have hbase1 : s1.machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact (saveSlots_x _ raw 6).trans hb
  have hbase2 : s2.machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact (DescriptorInit.code_base _ s1.machine).trans hbase1
  have hbase3 : s3.machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact (zeroHomes_base _ s2.machine).trans hbase2
  have hinit1 : ∀ slot ∈ rawSaveSlots prep.arguments prep.link,
      SlotInitialized s1 (a.frames+BitVec.ofNat 64 slot.2) := by
    intro slot hm
    have hi := saveSlots_initialized (rawSaveSlots prep.arguments prep.link) s0 slot hm
    change SlotInitialized s1 (raw.x 6+BitVec.ofNat 64 slot.2) at hi
    simpa only [hb] using hi
  have hs0 : Word.Safe (rawSave prep.arguments prep.link) s0 :=
    saveSlots_safe p a _ s0 hb hregions hn prep.captureBounds
  have hs1 : Word.Safe (DescriptorInit.code prep.descriptors) s1 := by
    refine DescriptorInit.safe prep.descriptors p a s1 hbase1 ?_ hn prep.descriptorBounds ?_ ?_
    · simpa only [s1, Word.execute_entry] using hregions
    · intro op hm source hs
      obtain ⟨r,hr⟩ := prep.descriptorSources op hm source hs
      exact prep.captureBounds (r,source) hr
    · intro op hm source hs
      obtain ⟨r,hr⟩ := prep.descriptorSources op hm source hs
      exact hinit1 (r,source) hr
  have hs2 : Word.Safe (zeroHomes prep.zeroed) s2 :=
    zeroHomes_safe prep.zeroed p a s2 hbase2
      (by simpa only [s2, s1, Word.execute_entry] using hregions) hn prep.zeroBounds
  have hs3 : Word.Safe (restoreSlots prep.parameters) s3 := by
    refine restoreSlots_safe p a prep.parameters s3 hbase3 ?_ hn prep.parameterRegisters ?_ ?_
    · simpa only [s3,s2,s1,Word.execute_entry] using hregions
    · intro slot hm
      obtain ⟨r,hr⟩ := prep.parameterSources slot hm
      exact prep.captureBounds (r,slot.2) hr
    · intro slot hm j hj
      obtain ⟨r,hr⟩ := prep.parameterSources slot hm
      exact Word.execute_initialized _ _ _ (Word.execute_initialized _ _ _ (hinit1 (r,slot.2) hr j hj))
  have hs01 := (Word.safe_append _ _ s0).mpr ⟨hs0,hs1⟩
  have hs012 := (Word.safe_append _ _ s0).mpr ⟨hs01, by
    simpa only [Word.execute_append] using hs2⟩
  exact (Word.safe_append _ _ s0).mpr ⟨hs012, by
    simpa only [Word.execute_append] using hs3⟩

theorem EntryPreparation.prefix (prep : EntryPreparation p) (image : Image) (a : EntryInput)
    (raw : Arm64.State) (rest : List Arm64.Instr)
    (hcontract : InputContract p a raw.mem)
    (hentry : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (hartifact : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hp : ImagePlacement p image) (he : image.entryOffset = 0)
    (hcode : image.intentions = prep.code++rest) :
    Word.Prefix image a prep.code.length (lift p a raw) (Word.execute prep.code (lift p a raw)) := by
  have hb : raw.x 6 = a.frames := hentry.2.2.2.2.2.2.2.2
  have hl := Word.located_of_linear_prefix image prep.code rest (lift p a raw) prep.linear hcode
    (by simpa [he,lift] using hartifact.pc)
  exact Word.prefix_of_path p image a prep.code (lift p a raw) hp hartifact.placed rfl rfl
    hcontract.2.2.2.2.2.2.2.1 hartifact.aligned
    (by rw [← hartifact.extent]; exact hartifact.noWrap) hartifact.extent hl
    (prep.safe a raw hb hartifact.frameNoWrap)

#print axioms EntryPreparation.safe
#print axioms EntryPreparation.prefix
end Recipe
end Validator.Lower.FragmentV1
