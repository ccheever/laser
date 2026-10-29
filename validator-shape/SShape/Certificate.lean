import SShape.Placement
import STune.Lookup

/-! [inferred] Coordinates, liveness and variable-width emissions are proposals.
Typed source and target instructions come only from their image definitions.
-- @ref LLP 0002.003#34-producers — no Python Boolean enters a theorem.
-/
namespace SShape.Certificate
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Row where
  index : Nat
  point : Nat
  width : Bool
  emissions : List Nat
  live : List Nat
  successors : List Nat
  deriving Repr, Inhabited

structure Macro where
  start : Nat
  stop : Nat
  src : Nat
  dst : Nat
  tmp : Nat
  targetStart : Nat
  targetStop : Nat
  kind : String
  deriving Repr, Inhabited

structure Proposal where
  rows : Array (Array Row)
  points : Array (Array Nat)
  macros : Array Macro
  deriving Repr

deriving instance ToExpr for Row
deriving instance ToExpr for Macro
deriving instance ToExpr for Proposal

private def chunks (xs : Array α) : Array (Array α) :=
  (Array.range ((xs.size+63)/64)).map fun b => xs.extract (64*b) (64*(b+1))

syntax (name := shapeCertificate) "shape_certificate%" : term
open Meta Elab Term in
@[term_elab shapeCertificate] unsafe def elabShapeCertificate : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/shape/certificate.json"))
  let points ← IO.ofExcept (json.getObjValAs? (Array Nat) "points")
  let rows ← (← IO.ofExcept (json.getObjValAs? (Array Json) "rows")).mapM fun row => do
    return Row.mk (← IO.ofExcept (row.getObjValAs? Nat "index"))
      (← IO.ofExcept (row.getObjValAs? Nat "point"))
      (← IO.ofExcept (row.getObjValAs? Bool "width"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "emissions"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "live"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "successors"))
  let macros ← (← IO.ofExcept (json.getObjValAs? (Array Json) "macros")).mapM fun m => do
    return Macro.mk (← IO.ofExcept (m.getObjValAs? Nat "start"))
      (← IO.ofExcept (m.getObjValAs? Nat "stop"))
      (← IO.ofExcept (m.getObjValAs? Nat "src"))
      (← IO.ofExcept (m.getObjValAs? Nat "dst"))
      (← IO.ofExcept (m.getObjValAs? Nat "tmp"))
      (← IO.ofExcept (m.getObjValAs? Nat "targetStart"))
      (← IO.ofExcept (m.getObjValAs? Nat "targetStop"))
      (← IO.ofExcept (m.getObjValAs? String "kind"))
  return toExpr (Proposal.mk (chunks rows) (chunks points) macros)

def proposal : Proposal := shape_certificate%
def row (i : Nat) : Row := (proposal.rows[i/64]?.getD #[])[i%64]?.getD default
def point (i : Nat) : Nat := (proposal.points[i/64]?.getD #[])[i%64]?.getD 0
def source (i : Nat) : Arm64.Instr :=
  (STune.bundle.code[i/64]?.getD #[])[i%64]?.getD (.branch false 0)
def target (i : Nat) : Arm64.Instr :=
  (bundle.code[i/64]?.getD #[])[i%64]?.getD (.branch false 0)
def emitted (i : Nat) : List Arm64.Instr := (row i).emissions.map target

def macroAt (i : Nat) : Option Macro :=
  proposal.macros.find? (fun m => decide (m.start ≤ i ∧ i < m.stop))

def bytePoint (old : Nat) : Nat := if old < 17676 then 4*point (old/4)+old%4 else old

def displacement (index : Nat) (offset : Addr) : Addr :=
  BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat)-BitVec.ofNat 64 (4*point index)

end SShape.Certificate
