import SDscan.ImageData
import SShape.Placement

/-! [inferred] Four single-site image steps freeze independent completion transfers.
The canonical fetch prefix includes zero holes. No fake decoded intentions or
blanket ImagePlacement proof is supplied; rows must establish actual Decodes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact bytes, canonical contract, explicit fetch obligations.
-/
namespace SDscan
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 0

def codePrefix (stage : Fin 5) : Nat := if stage.val < 3 then 4359 else 4423

def imageAt (stage : Fin 5) : Image := {
  words := (ImageData.chunks stage).toList.flatMap Array.toList
  entryOffset := 0
  codeBitmap := List.replicate (codePrefix stage) true ++
    List.replicate (6105-codePrefix stage) false
  poolOffsets := SShape.shapedImage.poolOffsets
  codeWords := codePrefix stage
  frameBytes := 25904
  frameAlign := 16
  allocation := SInline.Stage.allocation
  nodes := []
  calls := []
  intentions := [] }

def dscanImage : Image := imageAt 4
def before (cut : Fin 4) : Image := imageAt ⟨cut.val,by omega⟩
def after (cut : Fin 4) : Image := imageAt ⟨cut.val+1,by omega⟩

theorem shape_artifact : (imageAt 0).toArtifact = SShape.shapedImage.toArtifact := rfl

theorem word_count : ∀ stage : Fin 5, (imageAt stage).words.length = 6105 := by decide +kernel

def Static (stage : Fin 5) : Prop :=
  Encode.CompatibleCheck lexerS3 (imageAt stage) ∧
  bitmapPrefix (codePrefix stage) 0 (imageAt stage).codeBitmap ∧
  codePrefix stage ≤ (imageAt stage).words.length ∧
  (∀ pool ∈ (imageAt stage).poolOffsets, 4*codePrefix stage ≤ pool.offset) ∧
  Encode.PlacementLawsCheck (imageAt stage)

instance (stage : Fin 5) : Decidable (Static stage) := by unfold Static; infer_instance

theorem static : ∀ stage : Fin 5, Static stage := by decide +kernel

theorem compatible (stage : Fin 5) :
    FragmentV1Machine.Compatible (imageAt stage).toArtifact lexerS3 := by
  obtain ⟨hc,hb,hw,hp,laws⟩ := static stage
  have bitmap : ∀ j, j < (imageAt stage).words.length →
      (imageAt stage).codeBitmap[j]? = some (decide (j < codePrefix stage)) := by
    intro j hj
    have bound : j < (imageAt stage).codeBitmap.length := by rw [hc.2.2.1]; exact hj
    simpa using bitmapPrefix_get (codePrefix stage) 0 (imageAt stage).codeBitmap hb j bound
  have shared : FragmentV1Machine.PlacementLaws (imageAt stage).toArtifact (codePrefix stage) := {
    codeNonempty := laws.1
    codeBound := hw
    bitmap := bitmap
    pools := fun off member => ⟨hp off member,laws.2.1 off member⟩
    disjoint := laws.2.2 }
  rcases hc with ⟨h1,h2,h3,h4,h5,h6,pools⟩
  refine ⟨h1,h2,h3,h4,h5,h6,?_,codePrefix stage,shared⟩
  intro pair member
  obtain ⟨name,bytes,extent,align,offset,data⟩ := pools pair member
  exact ⟨name,bytes,extent,align,offset,fun j bound => data ⟨j,bound⟩⟩

theorem coverage (stage : Fin 5) :
    FragmentV1Machine.Coverage lexerS3 (imageAt stage).toArtifact :=
  FragmentV1Machine.universal_coverage _ (compatible stage)

/-- [observed] True only on the exact changed ranges, in physical word indices. -/
def changedAt (cut : Fin 4) (index : Nat) : Bool :=
  match cut.val with
  | 0 => decide (1832 ≤ index ∧ index < 1875)
  | 1 => decide (index = 3361 ∨ (3363 ≤ index ∧ index < 3403))
  | 2 => decide (index = 3669 ∨ (4392 ≤ index ∧ index < 4423))
  | _ => decide (index = 76 ∨ (4360 ≤ index ∧ index < 4376))

#print axioms compatible
#print axioms coverage
end SDscan
