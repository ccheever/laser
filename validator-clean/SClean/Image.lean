import SPromote.Headline
import SPromote.Target

/-!
[inferred] Quote the complete candidate words and decoded intentions. The
elaborator only proposes literals; decoder and placement are proved separately.
-- @ref LLP 0002.003#34-producers — pin the exact existing cleanup without trusting its Python producer.
-/
namespace SClean
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure ImageBundle where
  words : Array (Array (BitVec 32))
  code : Array (Array Arm64.Instr)
  deriving Repr

deriving instance ToExpr for ImageBundle

syntax (name := cleanSnapshot) "clean_image%" : term
open Meta Elab Term in
@[term_elab cleanSnapshot] unsafe def elabCleanSnapshot : TermElab := fun _ _ => do
  let data ← IO.FS.readBinFile "raw/clean/promotion-clean.bin"
  unless data.size == 4*6105 do throwError "wrong complete cleanup image extent"
  let words := (Array.range 6105).map fun i => BitVec.ofNat 32
    ((List.range 4).foldl (fun n j => n + (data[4*i+j]!).toNat * 2^(8*j)) 0)
  let code ← (words.extract 0 6027).mapM fun word => do
    match Arm64.decode word with
    | some instruction => pure instruction
    | none => throwError "candidate instruction does not decode"
  return toExpr (ImageBundle.mk
    ((Array.range ((words.size+63)/64)).map fun b => words.extract (64*b) (64*(b+1)))
    ((Array.range ((code.size+63)/64)).map fun b => code.extract (64*b) (64*(b+1))))

def bundle : ImageBundle := clean_image%

def cleanImage : Image := {
  words := bundle.words.toList.flatMap Array.toList
  entryOffset := 0
  codeBitmap := List.replicate 6027 true ++ List.replicate 78 false
  poolOffsets := SPromote.promotedImage.poolOffsets.map (fun pool => {pool with offset := pool.offset-11832})
  codeWords := 6027
  frameBytes := 25904
  frameAlign := 16
  allocation := SInline.Stage.allocation
  nodes := []
  calls := []
  intentions := bundle.code.toList.flatMap Array.toList }

end SClean
