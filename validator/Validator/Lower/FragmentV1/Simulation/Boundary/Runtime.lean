import Validator.Lower.FragmentV1.Simulation.Contracts

/-!
[inferred] Return-expression and result-copy code executes between source
nodes. Its safety and completion monitors need the data relation, while its
actual PC is supplied by the located instruction path.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose boundary segments at their actual machine PCs.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine
set_option Elab.async false

theorem dataRel_prefix (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (hp : ImagePlacement p image)
    (hr : DataRel p image a ir s) (hs : Word.Segment image s t) :
    ∃ n, Word.Prefix image a n s t := by
  obtain ⟨pc, h⟩ := hr
  obtain ⟨instructions, rfl, hl, hsafe⟩ := hs
  have hn : a.imageBase.toNat + 4*image.words.length ≤ 2^64 := by
    rw [← h.extent]
    exact h.artifactEntry.noWrap
  exact ⟨instructions.length, Word.prefix_of_path p image a instructions s hp
    h.placed h.snapshot.1 h.snapshot.2
    (Word.compatibleRegions_of_stateRel p image a ir (withPC s pc) h)
    h.artifactEntry.aligned hn h.extent hl hsafe⟩

theorem dataRel_completion_of_located (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (instructions : List Arm64.Instr) (o : Observation)
    (hp : ImagePlacement p image) (hr : DataRel p image a ir s)
    (hl : Word.Located image instructions s) (hs : Word.Safe instructions s)
    (he : (Word.execute instructions s).machine.pc = s.entry.machine.x 30)
    (ho : image.machine.observation a (Word.execute instructions s) = some o)
    (habi : ABIFrame s.entry.machine (Word.execute instructions s).machine) :
    MachineCompletion image a s o := by
  obtain ⟨pc,h⟩ := hr
  have hn : a.imageBase.toNat+4*image.words.length ≤ 2^64 := by
    rw [← h.extent]
    exact h.artifactEntry.noWrap
  have hsnap : s.entry.input = a := h.snapshot.1
  have hregions : s.entry.regions = entryRegions p s.entry.input := by
    rw [hsnap]
    exact h.snapshot.2
  have compat : Word.CompatibleRegions s :=
    Word.compatibleRegions_of_stateRel p image a ir (withPC s pc) h
  have hd := Word.path_fetched p image instructions s hp
    (by simpa only [hsnap, withPC_mem] using h.placed) compat hregions
    (by simpa only [hsnap] using h.artifactEntry.aligned)
    (by simpa only [hsnap] using hn) (by simpa only [hsnap] using h.extent) hl hs
  apply Word.completion_of_path image a s instructions o hd.1 hs hd.2
    (fun i hi => hp.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image instructions s hl i hi))
    compat hsnap he h.artifactEntry.returnAligned ?_ ho habi
  simpa only [hsnap, FragmentV1Machine.lift, withPC_entry] using h.artifactEntry.returnOutside

#print axioms dataRel_prefix
#print axioms dataRel_completion_of_located
end Validator.Lower.FragmentV1.Simulation.Boundary
