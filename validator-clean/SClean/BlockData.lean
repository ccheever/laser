import SClean.Position
import SClean.Normalize

/-!
[inferred] Quote proposed return-matched basic blocks. Instruction arrays are
read from the typed images; correspondence and demand remain checker facts.
-- @ref LLP 0002.003#34-producers — propose bounded data without granting per-site assumptions.
-/
namespace SClean.BlockData
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Block where
  context : Nat
  start : Nat
  stop : Nat
  live : List Nat
  out : List Nat
  afters : Array (List Nat)
  source : Array Arm64.Instr
  target : Array (Option Arm64.Instr)
  deriving Repr, Inhabited

deriving instance ToExpr for Block

syntax (name := blocksSnapshot) "clean_blocks%" : term
open Meta Elab Term in
@[term_elab blocksSnapshot] unsafe def elabBlocksSnapshot : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/clean/analysis.json"))
  let proposed ← IO.ofExcept (json.getObjValAs? (Array Json) "blocks")
  let rows ← IO.ofExcept (json.getObjValAs? (Array Json) "rows")
  let positions ← evalExpr Position.Proposal (mkConst ``Position.Proposal) (mkConst ``Position.proposal)
  let source ← evalExpr SPromote.Target.Bundle (mkConst ``SPromote.Target.Bundle) (mkConst ``SPromote.Target.bundle)
  let target ← evalExpr ImageBundle (mkConst ``ImageBundle) (mkConst ``bundle)
  let mut blocks : Array Block := #[]
  for block in proposed do
    let context ← IO.ofExcept (block.getObjValAs? Nat "context")
    let start ← IO.ofExcept (block.getObjValAs? Nat "start")
    let stop ← IO.ofExcept (block.getObjValAs? Nat "stop")
    let live ← IO.ofExcept (block.getObjValAs? (List Nat) "live")
    let out ← IO.ofExcept (block.getObjValAs? (List Nat) "out")
    let mut afters := #[]
    let mut sourceCode := #[]
    let mut targetCode := #[]
    for index in [start:stop] do
      let some row := rows.find? (fun row => (row.getObjValAs? Nat "context").toOption == some context &&
          (row.getObjValAs? Nat "index").toOption == some index)
        | throwError "missing demand row"
      afters := afters.push (← IO.ofExcept (row.getObjValAs? (List Nat) "out"))
      sourceCode := sourceCode.push ((source.code[index/64]?.getD #[])[index%64]?.getD (.branch false 0))
      let point := (positions.points[index/64]?.getD #[])[index%64]?.getD 0
      let kept := (positions.widths[index/64]?.getD #[])[index%64]?.getD false
      targetCode := targetCode.push (if kept then some ((target.code[point/64]?.getD #[])[point%64]?.getD (.branch false 0)) else none)
    blocks := blocks.push ⟨context,start,stop,live,out,afters,sourceCode,targetCode⟩
  return toExpr blocks

def blocks : Array Block := clean_blocks%

end SClean.BlockData

-- Analysis proposal SHA-256: 076e65e8e0ccb4a73fd481441f1cd165bdd4f6a71c6518b048cd577747c76f3f
