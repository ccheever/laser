import STune.Image
import SPromote.Static
import SClean.Normalize

/-!
[inferred] All fields are untrusted. Typed source and target words are read
from their image definitions, never from disassembly strings in the JSON.
-- @ref LLP 0002.003#34-producers — finite proposed coordinates and demands have no semantic authority.
-/
namespace STune.Certificate
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Row where
  index : Nat
  point : Nat
  kept : Bool
  sourceUses : List Nat
  sourceDefs : List Nat
  targetUses : List Nat
  targetDefs : List Nat
  sourceLive : List Nat
  targetLive : List Nat
  sourceNext : List Nat
  targetNext : List Nat
  deriving Repr, Inhabited

structure Block where
  start : Nat
  stop : Nat
  flagsEqual : Bool
  claims : List (Nat × Nat)
  deriving Repr, Inhabited

structure Proposal where
  points : Array (Array Nat)
  widths : Array (Array Bool)
  rows : Array (Array Row)
  blocks : Array Block
  deriving Repr

deriving instance ToExpr for Row
deriving instance ToExpr for Block
deriving instance ToExpr for Proposal

private def chunks (values : Array α) : Array (Array α) :=
  (Array.range ((values.size+63)/64)).map fun b => values.extract (64*b) (64*(b+1))

syntax (name := certificateSnapshot) "tune_certificate%" : term
open Meta Elab Term in
@[term_elab certificateSnapshot] unsafe def elabCertificateSnapshot : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/tune/certificate.json"))
  let points ← IO.ofExcept (json.getObjValAs? (Array Nat) "points")
  let widths ← IO.ofExcept (json.getObjValAs? (Array Bool) "widths")
  let inputRows ← IO.ofExcept (json.getObjValAs? (Array Json) "rows")
  let rows ← inputRows.mapM fun row => do
    return Row.mk (← IO.ofExcept (row.getObjValAs? Nat "index"))
      (← IO.ofExcept (row.getObjValAs? Nat "point"))
      (← IO.ofExcept (row.getObjValAs? Bool "kept"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "sourceUses"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "sourceDefs"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "targetUses"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "targetDefs"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "sourceLive"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "targetLive"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "sourceNext"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "targetNext"))
  let inputBlocks ← IO.ofExcept (json.getObjValAs? (Array Json) "blocks")
  let blocks ← inputBlocks.mapM fun block => do
    return Block.mk (← IO.ofExcept (block.getObjValAs? Nat "start"))
      (← IO.ofExcept (block.getObjValAs? Nat "stop"))
      (← IO.ofExcept (block.getObjValAs? Bool "flagsEqual"))
      (← IO.ofExcept (block.getObjValAs? (List (Nat × Nat)) "claims"))
  return toExpr (Proposal.mk (chunks points) (chunks widths) (chunks rows) blocks)

def proposal : Proposal := tune_certificate%

def point (index : Nat) : Nat := (proposal.points[index/64]?.getD #[])[index%64]?.getD 0

def kept (index : Nat) : Bool := (proposal.widths[index/64]?.getD #[])[index%64]?.getD false

def row (index : Nat) : Row := (proposal.rows[index/64]?.getD #[])[index%64]?.getD default

def source (index : Nat) : Arm64.Instr :=
  (SClean.bundle.code[index/64]?.getD #[])[index%64]?.getD (.branch false 0)

def target (index : Nat) : Arm64.Instr :=
  (bundle.code[index/64]?.getD #[])[index%64]?.getD (.branch false 0)

def selected (index : Nat) : Option Arm64.Instr :=
  if kept index then some (target (point index)) else none

/-- Pool and padding bytes retain their original absolute image coordinates. -/
def bytePoint (old : Nat) : Nat := if old < 24108 then 4*point (old/4)+old%4 else old

def displacement (index : Nat) (offset : Addr) : Addr :=
  BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat)-BitVec.ofNat 64 (4*point index)

end STune.Certificate
