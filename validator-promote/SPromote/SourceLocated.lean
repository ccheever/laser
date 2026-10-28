import SPromote.SourceRuntime
import SPromote.ImageTail

/-!
[inferred] Actual fetched source PCs recover literal instruction positions.
No separate location trace is assumed when consuming source completions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — recover located paths from checked fetch validity and preserved placement.
-/
namespace SPromote.SourceLocated
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem index (code host : Addr) (source : FragmentV1Machine.State)
    (runtime : SourceRuntime.Valid code host source)
    (aligned : source.entry.input.imageBase.toNat%4 = 0)
    (fetched : CodePC SInline.inlineRecipeImage.words SInline.inlineRecipeImage.codeBitmap source.entry.input.imageBase source.machine.pc) :
    ∃ index, index < 8967 ∧ source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index) := by
  let index := (source.machine.pc.toNat-source.entry.input.imageBase.toNat)/4
  have laws := SourcePlacement.placement.2.2.2.2.2.2.2.2.2.2.2
  have bound := laws.codePC fetched
  have size : SInline.inlineRecipeImage.codeWords = 8967 := SInline.Stage.lexerImage_codeWords
  rw [size] at bound
  refine ⟨index,bound,?_⟩
  apply BitVec.eq_of_toNat_eq
  have nowrap := runtime.nowrap
  rw [ImageTail.source_words] at nowrap
  rw [Lower.add_toNat source.entry.input.imageBase (4*index) (by dsimp [index]; omega)]
  have inside := fetched.2.1
  change source.entry.input.imageBase.toNat ≤ source.machine.pc.toNat ∧
    source.machine.pc.toNat < source.entry.input.imageBase.toNat+4*SInline.inlineRecipeImage.words.length at inside
  have pcAligned := fetched.1
  dsimp [index]
  omega

theorem path (code host : Addr) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (runtime : SourceRuntime.Valid code host source) (aligned : source.entry.input.imageBase.toNat%4 = 0)
    (decoded : Word.Decodes instructions source) (safe : Word.Safe instructions source)
    (inCode : Word.InCode SInline.inlineRecipeImage.toArtifact instructions source) :
    Word.Located SInline.inlineRecipeImage instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction rest ih =>
    obtain ⟨index,bound,pc⟩ := index code host source runtime aligned inCode.1
    have actualPC : source.machine.pc = (code+72)+BitVec.ofNat 64 (4*index) := by rw [←runtime.entryCode]; exact pc
    have current := SourceExecution.current source code index instruction bound runtime.entryCode actualPC runtime.placed decoded.1
    have inside : index < SInline.inlineRecipeImage.intentions.length := by rw [SourcePlacement.instruction_count]; exact bound
    have literal := SourceLookup.instruction index bound
    rw [List.getElem?_eq_getElem inside,Option.getD_some] at literal
    have word : SInline.inlineRecipeImage.intentions[index]? = some instruction := by
      rw [List.getElem?_eq_getElem inside,literal.symm,current]
    exact ⟨⟨index,inside,word,pc⟩,
      ih (Word.exec instruction source) (SourceRuntime.after code host source instruction runtime safe.1) aligned decoded.2 safe.2 inCode.2⟩

#print axioms index
#print axioms path
end SPromote.SourceLocated
