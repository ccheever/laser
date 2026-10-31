import SDscan.Split.Quote.SourceChecks
import SDscan.Split.Quote.Source

/-! [inferred] Add truthful decoded intentions to a local view of the frozen
predecessor. Artifact bytes, bitmap, entry, pools and machine model are unchanged.
This annotation allows generic actual-prefix facts to apply without another row.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive source framing from real decoded instructions.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 def sourceImage : Image := {before 2 with intentions := (List.range 4359).map Dead.code}

 theorem source_artifact : sourceImage.toArtifact = (before 2).toArtifact := rfl

 theorem source_placement : ImagePlacement lexerS3 sourceImage := by
  obtain ⟨hc,hb,hw,hp,laws⟩ := static (2 : Fin 5)
  have bitmap : ∀ j, j < sourceImage.words.length →
      sourceImage.codeBitmap[j]? = some (decide (j < sourceImage.codeWords)) := by
    intro j bound
    have inside : j < (imageAt 2).codeBitmap.length := by rw [hc.2.2.1]; exact bound
    change (imageAt 2).codeBitmap[j]? = some (decide (j < 4359))
    simpa only [Nat.zero_add] using bitmapPrefix_get 4359 0 (imageAt 2).codeBitmap hb j inside
  have shared : PlacementLaws sourceImage.toArtifact sourceImage.codeWords := {
    codeNonempty := laws.1
    codeBound := hw
    bitmap := bitmap
    pools := fun off member => ⟨hp off member,laws.2.1 off member⟩
    disjoint := laws.2.2 }
  refine ⟨compatible (2 : Fin 5),?_,hw,rfl,rfl,bitmap,?_,by simp [sourceImage,before,imageAt],
    by simp [sourceImage,before,imageAt],hp,?_,shared⟩
  · change 4359 = ((List.range 4359).map Dead.code).length
    simp
  · intro i bound
    have short : i < 4359 := by simpa [sourceImage] using bound
    change Arm64.decode ((before 2).words[i]!) = some (((List.range 4359).map Dead.code)[i])
    simpa only [List.getElem_map,List.getElem_range] using (source_decode_reserved i short).1
  · intro instruction member
    change instruction ∈ (List.range 4359).map Dead.code at member
    obtain ⟨i,indexMember,rfl⟩ := List.mem_map.mp member
    exact (source_decode_reserved i (List.mem_range.mp indexMember)).2

 theorem source_located (run : Run 2) (path : SourcePath run) :
    Word.Located sourceImage path.instructions (sourceInitial run) := by
  apply SClean.ExecutablePath.located lexerS3 sourceImage path.instructions (sourceInitial run)
    source_placement _ path.decoded path.safe path.inCode
  have runtime := source_runtime run [] trivial
  exact ⟨runtime.placed,runtime.compatible,runtime.regions,runtime.aligned,runtime.nowrap,runtime.extent⟩

 theorem source_prefix_frame (run : Run 2) (path : SourcePath run)
    (head tail : List Arm64.Instr) (split : path.instructions = head++tail) :
    (Word.execute head (sourceInitial run)).machine.x 6 = run.a.frames := by
  have located := source_located run path
  rw [split,Word.located_append] at located
  have reserved : ∀ instruction ∈ head, ReservedInstruction instruction := by
    intro instruction member
    apply source_placement.2.2.2.2.2.2.2.2.2.2.1
    exact Word.located_member sourceImage head (sourceInitial run) located.1 instruction member
  have frame := (Word.reserved_execute head (sourceInitial run) reserved).2.1
  exact frame.trans run.machine.2.2.2.2.2.2.2.2

#print axioms source_placement
#print axioms source_prefix_frame
end SDscan.Split.Quote
