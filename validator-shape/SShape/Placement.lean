import SShape.DecodeAssembly
import Validator.S3.Source

/-! [inferred] The earlier reserved-register checker permits only shifted
logical operands. Four new ORR immediates need a local semantic extension;
the frozen ImagePlacement contract and all existing proofs stay unchanged.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — prove static placement against the existing semantic contract.
-/
namespace SShape
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

/-- The only two new typed logical-immediate forms in the pinned image. -/
def or32 (source : Reg) : Instr := .logical .x64 .orr false 17 source (.imm 32)

theorem or32_reserved (source : Reg) : ReservedInstruction (or32 source) := by
  intro state
  change (execLogical state .x64 .orr false 17 source (.imm 32)).sp = state.sp ∧
    (execLogical state .x64 .orr false 17 source (.imm 32)).x 6 = state.x 6 ∧
    (execLogical state .x64 .orr false 17 source (.imm 32)).x 18 = state.x 18 ∧
    (execLogical state .x64 .orr false 17 source (.imm 32)).x 29 = state.x 29 ∧
    ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 →
      (execLogical state .x64 .orr false 17 source (.imm 32)).v r = state.v r
  have six : (6 : Fin 31).val ≠ 17 := by decide
  have eighteen : (18 : Fin 31).val ≠ 17 := by decide
  have twentyNine : (29 : Fin 31).val ≠ 17 := by decide
  simp [execLogical,State.write,State.writeX,six,eighteen,twentyNine]

def shapeReserved (instruction : Instr) : Bool := Encode.reserved instruction ||
  decide (instruction = or32 4 ∨ instruction = or32 12)

theorem shapeReserved_sound (instruction : Instr) (checked : shapeReserved instruction = true) :
    ReservedInstruction instruction := by
  rcases Bool.or_eq_true_iff.mp checked with old | extra
  · exact Encode.reserved_sound instruction old
  · have options := of_decide_eq_true extra
    rcases options with rfl | rfl <;> exact or32_reserved _

def ShapePlacement : Prop :=
  Encode.CompatibleCheck lexerS3 shapedImage ∧ shapedImage.codeWords = shapedImage.intentions.length ∧
  shapedImage.codeWords ≤ shapedImage.words.length ∧ shapedImage.frameBytes = lexerS3.entry.frameBytes ∧ shapedImage.frameAlign = 16 ∧
  bitmapPrefix shapedImage.codeWords 0 shapedImage.codeBitmap ∧ decodePrefix shapedImage.words shapedImage.intentions ∧
  (∀ node ∈ shapedImage.nodes, node.code.startByte%4 = 0 ∧ node.code.startByte+4*node.code.wordLength ≤ 4*shapedImage.codeWords) ∧
  (∀ site ∈ shapedImage.calls, site.returnByte%4 = 0 ∧ site.returnByte < 4*shapedImage.codeWords) ∧
  (∀ pool ∈ shapedImage.poolOffsets, 4*shapedImage.codeWords ≤ pool.offset) ∧
  (∀ instruction ∈ shapedImage.intentions, shapeReserved instruction = true) ∧ Encode.PlacementLawsCheck shapedImage

instance : Decidable ShapePlacement := by unfold ShapePlacement; infer_instance

theorem shaped_static : ShapePlacement := by
  refine ⟨?_,?_,?_,?_,?_,?_,DecodeAssembly.image_decodePrefix,?_,?_,?_,?_,?_⟩
  all_goals decide +kernel

theorem shaped_placement : ImagePlacement lexerS3 shapedImage := by
  obtain ⟨hc,hi,hw,hf,ha,hb,hd,hn,hs,hp,hr,laws⟩ := shaped_static
  have bitmap : ∀ j, j < shapedImage.words.length →
      shapedImage.codeBitmap[j]? = some (decide (j < shapedImage.codeWords)) := by
    intro j hj
    have bound : j < shapedImage.codeBitmap.length := by rw [hc.2.2.1]; exact hj
    simpa using bitmapPrefix_get shapedImage.codeWords 0 shapedImage.codeBitmap hb j bound
  have shared : FragmentV1Machine.PlacementLaws shapedImage.toArtifact shapedImage.codeWords := {
    codeNonempty := laws.1
    codeBound := hw
    bitmap := bitmap
    pools := fun off member => ⟨hp off member,laws.2.1 off member⟩
    disjoint := laws.2.2 }
  refine ⟨?_,hi,hw,hf,ha,bitmap,?_,hn,hs,hp,?_,shared⟩
  · rcases hc with ⟨h1,h2,h3,h4,h5,h6,pools⟩
    refine ⟨h1,h2,h3,h4,h5,h6,?_,shapedImage.codeWords,shared⟩
    intro pair member
    obtain ⟨name,bytes,extent,align,offset,data⟩ := pools pair member
    exact ⟨name,bytes,extent,align,offset,fun j bound => data ⟨j,bound⟩⟩
  · intro j bound
    exact decodePrefix_get shapedImage.words shapedImage.intentions hd j bound
  · intro instruction member
    exact shapeReserved_sound instruction (hr instruction member)

theorem shaped_compatible : FragmentV1Machine.Compatible shapedImage.toArtifact lexerS3 := shaped_placement.1

theorem shaped_coverage : FragmentV1Machine.Coverage lexerS3 shapedImage.toArtifact :=
  FragmentV1Machine.universal_coverage shapedImage.toArtifact shaped_compatible

#print axioms or32_reserved
#print axioms shaped_placement
#print axioms shaped_coverage
end SShape
