import SClean.Demand
import SClean.Interpretation
import SClean.Tables

/-!
[inferred] Forwarding changes target register reads. A second, local backwards
certificate checks the target read sets against the actual retained instructions.
It proves target entry demand is covered by the shared source block boundary,
and a target-live unknown load has a source-live result at the same site.
-- @ref LLP 0002.003#34-producers — rederive both sides of dead-value demand from typed instructions.
-/
namespace SClean.TargetDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Row where
  live : List Nat
  out : List Nat
  deriving Repr, DecidableEq, Inhabited

deriving instance ToExpr for Row

syntax (name := targetDemandSnapshot) "clean_target_demand%" : term
open Meta Elab Term in
@[term_elab targetDemandSnapshot] unsafe def elabTargetDemandSnapshot : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/clean/target-demand.json"))
  let blocks ← IO.ofExcept (fromJson? (α := Array (Array Json)) json)
  let blocks ← blocks.mapM fun rows => rows.mapM fun row => do
    return Row.mk (← IO.ofExcept (row.getObjValAs? (List Nat) "live"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "out"))
  return toExpr blocks

def proposal : Array (Array Row) := clean_target_demand%

def rowCheck (source : Demand.Row) (next : List Nat) (row : Row) (instruction : Option Arm64.Instr) : Bool :=
  decide (row.out = next) && row.live.all Interpretation.valid && row.out.all Interpretation.valid &&
  match instruction with
  | none => row.out.all row.live.contains
  | some instruction =>
    let demand : Demand.Row := {source with live := row.live, out := row.out}
    match Demand.effects demand instruction with
    | none => false
    | some effect =>
      effect.uses.all row.live.contains &&
      row.out.all (fun q => effect.definitions.contains q || row.live.contains q) &&
      match instruction with
      | .memory true _ rt rn _ => rn == 6 || !row.out.contains rt.toNat || source.out.contains rt.toNat
      | _ => true

def check (index : Nat) : Bool :=
  match BlockData.blocks[index]?,proposal[index]? with
  | some block,some rows =>
    decide (rows.size = block.source.size) &&
    (rows[0]?.getD default).live.all block.live.contains &&
    rows.zipIdx.all (fun (row,offset) =>
      row.live.all (Tables.keys block).contains && row.out.all (Tables.keys block).contains && rowCheck (Demand.rowAt block.context (block.start+offset))
      (if offset+1 < rows.size then (rows[offset+1]?.getD default).live else block.out)
      row (block.target[offset]?.getD none))
  | _,_ => false

#eval show IO Unit from do
  let failed := (Array.range BlockData.blocks.size).filter (fun i => !check i)
  IO.println s!"Target demand: {BlockData.blocks.size} blocks; failures {failed.toList}"
  IO.FS.writeFile "raw/clean/target-demand-result.json" (Lean.Json.mkObj [("blocks",Lean.toJson BlockData.blocks.size),("failed",Lean.toJson failed.toList)]).pretty
end SClean.TargetDemand

-- Target-demand proposal SHA-256: 1acb07b391184719e7509e289c306346cc1c32d7a102177e65c932ad8e3e897d
