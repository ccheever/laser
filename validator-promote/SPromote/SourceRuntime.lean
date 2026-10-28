import SPromote.SourceExecution
import SPromote.SuccessorBounds

/-!
[inferred] Source placement and immutable entry metadata persist at each
actual source step. The host address is excluded from every source code PC.
-- @ref LLP 0002.003#118-s4-the-route — retain the encoded-source facts needed by the trace induction.
-/
namespace SPromote.SourceRuntime
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

structure Valid (code host : Addr) (source : FragmentV1Machine.State) : Prop where
  entryCode : source.entry.input.imageBase = code+72
  placed : Placed SInline.inlineRecipeImage.words source.entry.input.imageBase source.machine.mem
  compatible : Word.CompatibleRegions source
  regions : source.entry.regions = entryRegions lexerS3 source.entry.input
  nowrap : source.entry.input.imageBase.toNat+4*SInline.inlineRecipeImage.words.length ≤ 2^64
  extent : source.entry.input.imageBytes = 4*SInline.inlineRecipeImage.words.length
  hostOutside : ¬ InsideImage SInline.inlineRecipeImage.words (code+72) host
  hostNotCode : ∀ index, index < 8967 → host ≠ (code+72)+BitVec.ofNat 64 (4*index)

theorem after (code host : Addr) (source : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (valid : Valid code host source)
    (safe : ∀ event ∈ Lower.accesses instruction source.machine, AccessAllowed source event) :
    Valid code host (Word.exec instruction source) := by
  exact ⟨valid.entryCode,Word.placed_exec lexerS3 SInline.inlineRecipeImage source instruction valid.placed valid.compatible
    valid.regions valid.nowrap valid.extent safe,valid.compatible,valid.regions,valid.nowrap,valid.extent,valid.hostOutside,valid.hostNotCode⟩

theorem entry (a : EntryInput) (source : FragmentV1Machine.State) (code : Addr)
    (contract : InputContract lexerS3 a source.machine.mem)
    (entry : ArtifactEntryFor lexerS3 SInline.inlineRecipeImage.toArtifact a source)
    (base : a.imageBase = code+72) : Valid code (source.machine.x 30) source := by
  have snapshot : source.entry.input = a ∧ source.entry.regions = entryRegions lexerS3 a := by
    rw [entry.canonical]
    exact ⟨rfl,rfl⟩
  have nowrap : a.imageBase.toNat+4*SInline.inlineRecipeImage.words.length ≤ 2^64 := by rw [←entry.extent]; exact entry.noWrap
  refine ⟨(congrArg EntryInput.imageBase snapshot.1).trans base,by simpa only [snapshot.1] using entry.placed,?_,?_,?_,?_,?_,?_⟩
  · rw [Word.CompatibleRegions,snapshot.2]
    exact contract.2.2.2.2.2.2.2.1
  · rw [snapshot.1]
    exact snapshot.2
  · simpa only [snapshot.1] using nowrap
  · simpa only [snapshot.1] using entry.extent
  · simpa only [base] using entry.returnOutside
  · intro index bound equal
    have inside : index < SInline.inlineRecipeImage.intentions.length := by rw [SourcePlacement.instruction_count]; exact bound
    have pc := Word.codePC_index SInline.inlineProgram SInline.inlineRecipeImage a SourcePlacement.placement entry.aligned nowrap index inside
    rw [base,←equal] at pc
    apply entry.returnOutside
    rw [base]
    exact pc.2.1

#print axioms after
#print axioms entry
end SPromote.SourceRuntime
