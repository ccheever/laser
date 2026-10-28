import SPromote.Transform

/-!
[inferred] Quote candidate words and instructions in bounded blocks. These are
untrusted data; decoder, rewrite, placement and execution certificates are
separate kernel obligations. No old compiler theorem is claimed for this image.
-- @ref LLP 0002.003#34-producers — exact post-optimization image with bounded certificate consumers.
-/
namespace SPromote.Target
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Bundle where
  words : Array (Array (BitVec 32))
  code : Array (Array Arm64.Instr)
  deriving Repr

structure CallSite where
  index : Nat
  crossing : List Nat
  deriving Repr, DecidableEq

deriving instance ToExpr for Bundle
deriving instance ToExpr for CallSite

syntax (name := targetSnapshot) "promotion_target%" : term
open Meta Elab Term in
@[term_elab targetSnapshot] unsafe def elabTargetSnapshot : TermElab := fun _ _ => do
  let image ← evalExpr PromotedImage (mkConst ``PromotedImage) (mkConst ``proposedImage)
  let words := image.words.toArray
  let code := image.intentions.toArray
  let wordBlocks := (Array.range ((words.size+63)/64)).map fun block => words.extract (64*block) (64*(block+1))
  let codeBlocks := (Array.range ((code.size+63)/64)).map fun block => code.extract (64*block) (64*(block+1))
  return toExpr (Bundle.mk wordBlocks codeBlocks)

syntax (name := callsSnapshot) "promotion_calls%" : term
open Meta Elab Term in
@[term_elab callsSnapshot] unsafe def elabCallsSnapshot : TermElab := fun _ _ => do
  let code ← evalExpr (Array Arm64.Instr) (mkApp (mkConst ``Array [0]) (mkConst ``Arm64.Instr))
    (mkConst ``Static.sourceCode)
  let mut result := []
  for index in [:code.size] do
    if Static.isCall (code[index]?.getD (.branch false 0)) then
      let expression := mkApp (mkConst ``Transform.crossing) (toExpr index)
      let crossing ← evalExpr (List Nat) (mkApp (mkConst ``List [0]) (mkConst ``Nat)) expression
      result := result ++ [CallSite.mk index crossing]
  return toExpr result

def bundle : Bundle := promotion_target%
def calls : List CallSite := promotion_calls%

def wordAt (index : Nat) : BitVec 32 := (bundle.words[index/64]?.getD #[])[index%64]?.getD 0
def instructionAt (index : Nat) : Arm64.Instr :=
  (bundle.code[index/64]?.getD #[])[index%64]?.getD (.branch false 0)

def callAt (index : Nat) : List Nat :=
  ((calls.find? (fun site => site.index == index)).map (·.crossing)).getD []

def point (index : Nat) : Nat :=
  index + calls.foldl (fun delta site => if site.index < index then delta+2*site.crossing.length else delta) 0

def returnLanding (index : Nat) : Nat := point index+(callAt index).length+1

def decodeBlock (index : Nat) : Bool :=
  match bundle.words[index]?, bundle.code[index]? with
  | some words, some code => code.zipIdx.all (fun pair =>
      match words[pair.2]? with
      | some word => decide (Arm64.decode word = some pair.1)
      | none => false)
  | _, _ => false

end SPromote.Target

namespace SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1

/-- The allocation retains source home/descriptor offsets. The separate live
placement checker describes promoted registers; no old StateRel or compiler
success assertion is attached to these post-optimized instructions. -/
def promotedImage : Image := {
  words := Target.bundle.words.toList.flatMap Array.toList
  entryOffset := 0
  codeBitmap := List.replicate 8985 true ++ List.replicate 78 false
  poolOffsets := SInline.inlineRecipeImage.poolOffsets.map (fun pool => {pool with offset := pool.offset+72})
  codeWords := 8985
  frameBytes := 25904
  frameAlign := 16
  allocation := SInline.Stage.allocation
  nodes := []
  calls := []
  intentions := Target.bundle.code.toList.flatMap Array.toList }

end SPromote
