import SClean.PositionSound

/-!
[inferred] Value equivalence alone cannot authorize an introduced read from
uninitialized memory. Check that every retained target load is exactly its
source instruction; erased source loads create no target access.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — certify the actual read schedule independently of value forwarding.
-/
namespace SClean.ReadShape
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def reads : Arm64.Instr → Bool
  | .memory load .. | .pair load .. => load
  | _ => false

def rowCheck (index : Nat) : Bool := !Position.kept index || !reads (Position.target (Position.point index)) ||
  decide (Position.target (Position.point index) = Position.source index)

def blockCheck (chunk : Nat) : Bool := (Array.range (min 64 (8985-64*chunk))).all (fun offset => rowCheck (64*chunk+offset))

#eval show IO Unit from do
  let failed := (Array.range 141).filter (fun chunk => !blockCheck chunk)
  IO.println s!"Retained load schedule: 141 chunks; failures {failed.toList}"
  IO.FS.writeFile "raw/clean/read-shape-result.json" (Lean.Json.mkObj [("chunks",Lean.toJson (141 : Nat)),("failed",Lean.toJson failed.toList)]).pretty

end SClean.ReadShape
