import SClean.PathCompletion
import SPromote.SourceExecution

/-!
[inferred] Recover a located path from an actual safe fetched execution for
any completely placed image. Placement persists after each safe store, and
the code bitmap identifies every decoded instruction with its intention.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — obtain real source paths for cleanup simulation rather than assuming a location trace.
-/
namespace SClean.ExecutablePath
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure Runtime (p : Program) (image : Image) (source : FragmentV1Machine.State) : Prop where
  placed : Placed image.words source.entry.input.imageBase source.machine.mem
  compatible : Word.CompatibleRegions source
  regions : source.entry.regions = entryRegions p source.entry.input
  aligned : source.entry.input.imageBase.toNat%4 = 0
  nowrap : source.entry.input.imageBase.toNat+4*image.words.length ≤ 2^64
  extent : source.entry.input.imageBytes = 4*image.words.length

theorem Runtime.after {p : Program} {image : Image} {source : FragmentV1Machine.State} (runtime : Runtime p image source)
    (instruction : Arm64.Instr) (safe : ∀ event ∈ Lower.accesses instruction source.machine, FragmentV1Machine.AccessAllowed source event) :
    Runtime p image (Word.exec instruction source) :=
  ⟨Word.placed_exec p image source instruction runtime.placed runtime.compatible runtime.regions runtime.nowrap runtime.extent safe,
    runtime.compatible,runtime.regions,runtime.aligned,runtime.nowrap,runtime.extent⟩

theorem Runtime.entry (p : Program) (image : Image) (a : EntryInput) (source : FragmentV1Machine.State)
    (contract : InputContract p a source.machine.mem) (entry : ArtifactEntryFor p image.toArtifact a source) : Runtime p image source := by
  have snapshot : source.entry.input = a ∧ source.entry.regions = entryRegions p a := by rw [entry.canonical]; exact ⟨rfl,rfl⟩
  refine ⟨?_,?_,?_,?_,?_,?_⟩
  · rw [snapshot.1]; exact entry.placed
  · rw [Word.CompatibleRegions,snapshot.2]; exact contract.2.2.2.2.2.2.2.1
  · rw [snapshot.1]; exact snapshot.2
  · rw [snapshot.1]; exact entry.aligned
  · rw [snapshot.1,←entry.extent]; exact entry.noWrap
  · rw [snapshot.1]; exact entry.extent

theorem current (p : Program) (image : Image) (source : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (placement : ImagePlacement p image) (runtime : Runtime p image source)
    (inCode : CodePC image.words image.codeBitmap source.entry.input.imageBase source.machine.pc)
    (decoded : Arm64.decode (source.machine.mem.readLE source.machine.pc 4) = some instruction) :
    ∃ index, index < image.intentions.length ∧ image.intentions[index]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index) := by
  let index := (source.machine.pc.toNat-source.entry.input.imageBase.toNat)/4
  have wordBound : index < image.words.length := by
    have lower := inCode.2.1.1
    have upper := inCode.2.1.2
    dsimp [index]
    omega
  have bitmap := inCode.2.2
  change image.codeBitmap[index]? = some true at bitmap
  rw [placement.2.2.2.2.2.1 index wordBound] at bitmap
  have codeBound : index < image.codeWords := by simpa only [Option.some.injEq,decide_eq_true_eq] using bitmap
  have bound : index < image.intentions.length := by rw [←placement.2.1]; exact codeBound
  have pc : source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index) := by
    apply BitVec.eq_of_toNat_eq
    rw [Lower.add_toNat _ (4*index) (by have := runtime.nowrap; omega)]
    have aligned := runtime.aligned
    have pcAligned := inCode.1
    have lower := inCode.2.1.1
    dsimp [index]
    omega
  rw [pc,runtime.placed index wordBound] at decoded
  have expected := placement.2.2.2.2.2.2.1 index bound
  have same : image.intentions[index] = instruction := by
    have actual : Arm64.decode image.words[index] = some image.intentions[index] := by
      simpa only [List.getElem!_eq_getElem?_getD,List.getElem?_eq_getElem wordBound,Option.getD_some] using expected
    exact Option.some.inj (actual.symm.trans decoded)
  exact ⟨index,bound,(by simp only [List.getElem?_eq_getElem bound,same]),pc⟩

theorem located (p : Program) (image : Image) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (placement : ImagePlacement p image) (runtime : Runtime p image source)
    (decoded : Word.Decodes instructions source) (safe : Word.Safe instructions source)
    (inCode : Word.InCode image.toArtifact instructions source) : Word.Located image instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction tail ih =>
    exact ⟨current p image source instruction placement runtime inCode.1 decoded.1,
      ih (Word.exec instruction source) (runtime.after instruction safe.1) decoded.2 safe.2 inCode.2⟩

theorem in_code (image : Image) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (decoded : Word.Decodes instructions source)
    (fetched : FetchedPCsValid image.words image.codeBitmap instructions.length source) : Word.InCode image.toArtifact instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction tail ih =>
    refine ⟨fetched 0 (by simp) source.machine rfl,?_⟩
    apply ih (Word.exec instruction source) decoded.2
    intro k bound state run
    have combined : Arm64.run (k+1) source.machine = some state := by
      simpa [Arm64.run,Arm64.step,decoded.1,Word.exec] using run
    exact fetched (k+1) (by simp only [List.length_cons]; omega) state combined

theorem from_completion (p : Program) (image : Image) (a : EntryInput) (source : FragmentV1Machine.State) (observation : Observation)
    (placement : ImagePlacement p image) (contract : InputContract p a source.machine.mem)
    (entry : ArtifactEntryFor p image.toArtifact a source) (completion : MachineCompletion image a source observation) :
    ∃ instructions, Word.Located image instructions source ∧ Word.Safe instructions source ∧
      (Word.execute instructions source).machine.pc = source.entry.machine.x 30 ∧
      image.machine.observation a (Word.execute instructions source) = some observation ∧
      ABIFrame source.entry.machine (Word.execute instructions source).machine ∧ ReservedConstant instructions.length source := by
  obtain ⟨fuel,final,ran,normal,observed,dataSafe,fetched,_external,_sp,_link,_immutable,abi,reserved⟩ := completion
  change FragmentV1Machine.DataSafe a fuel source at dataSafe
  change FragmentV1Machine.FetchedPCsValid image.words image.codeBitmap fuel source at fetched
  obtain ⟨instructions,length,decoded,executed⟩ := SPromote.SourceExecution.path fuel source final ran
  have safe := SPromote.SourceExecution.safe a instructions source decoded (by simpa only [length] using dataSafe)
  have code := in_code image instructions source decoded (by simpa only [length] using fetched)
  have located := located p image instructions source placement (Runtime.entry p image a source contract entry) decoded safe code
  have finalEntry := Word.run_entry ran
  change final.machine.pc = final.entry.machine.x 30 at normal
  rw [finalEntry] at normal
  refine ⟨instructions,located,safe,?_,?_,?_,?_⟩
  · rw [executed]; exact normal
  · rw [executed]; exact observed
  · rw [executed]; exact abi
  · simpa only [length] using reserved

#print axioms located
#print axioms from_completion
end SClean.ExecutablePath

