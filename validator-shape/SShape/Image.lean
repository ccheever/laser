import STune.Headline
import STune.Placement

/-!
[inferred] Quote the proposed bytes; kernel decoder and placement checks live
in separate modules. Padding preserves the source pool and caller extent.
-- @ref LLP 0002.003#34-producers — an unsafe elaborator proposes literals, never a proof.
-- @ref LLP 0002.003.001#72-promotion-and-inlining-on-v2-and-the-table-free-control — table-free post-tune recipes.
-/
namespace SShape
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 0

structure ImageBundle where
  words : Array (Array (BitVec 32))
  code : Array (Array Arm64.Instr)
  deriving Repr

deriving instance ToExpr for ImageBundle

syntax (name := shapeSnapshot) "shape_image%" : term
open Meta Elab Term in
@[term_elab shapeSnapshot] unsafe def elabShapeSnapshot : TermElab := fun _ _ => do
  let data ← IO.FS.readBinFile "raw/shape/shaped.bin"
  unless data.size == 24420 do throwError "wrong complete tuned image extent"
  let words := (Array.range 6105).map fun i => BitVec.ofNat 32
    ((List.range 4).foldl (fun n j => n+(data[4*i+j]!).toNat*2^(8*j)) 0)
  let code ← (words.extract 0 4359).mapM fun word => do
    match Arm64.decode word with
    | some instruction => pure instruction
    | none => throwError "tuned instruction does not decode"
  return toExpr (ImageBundle.mk
    ((Array.range ((words.size+63)/64)).map fun b => words.extract (64*b) (64*(b+1)))
    ((Array.range ((code.size+63)/64)).map fun b => code.extract (64*b) (64*(b+1))))

def bundle : ImageBundle := shape_image%

def shapedImage : Image := {
  words := bundle.words.toList.flatMap Array.toList
  entryOffset := 0
  codeBitmap := List.replicate 4359 true ++ List.replicate 1746 false
  poolOffsets := STune.tunedImage.poolOffsets
  codeWords := 4359
  frameBytes := 25904
  frameAlign := 16
  allocation := SInline.Stage.allocation
  nodes := []
  calls := []
  intentions := bundle.code.toList.flatMap Array.toList }

end SShape
