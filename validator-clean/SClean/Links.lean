import SClean.Demand
import SPromote.LinksSound
import SClean.ControlExecution

/-!
[inferred] Source and target LR values share call-site origins, with different
address interpretations under the shrinking map. Every return-matched edge,
saved-link instruction, and pointer-fact domain is checked against typed code.
-- @ref LLP 0002.003#34-producers — validate saved code pointers without equating relocated addresses.
-/
namespace SClean.Links
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

abbrev Facts := SPromote.Links.Facts

structure Proposal where
  blocks : Array (Array Facts)
  links : List Nat
  deriving Repr

deriving instance ToExpr for Proposal

syntax (name := linksSnapshot) "clean_links%" : term
open Meta Elab Term in
@[term_elab linksSnapshot] unsafe def elabLinksSnapshot : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/clean/links.json"))
  let proposed ← IO.ofExcept (json.getObjValAs? (Array Json) "rows")
  let rows ← proposed.mapM fun row => do
    return SPromote.Links.Facts.mk (← IO.ofExcept (row.getObjValAs? Nat "context"))
      (← IO.ofExcept (row.getObjValAs? Nat "index")) (← IO.ofExcept (row.getObjValAs? Bool "reachable"))
      (← IO.ofExcept (row.getObjValAs? (List (Nat × Nat)) "known"))
  let links ← IO.ofExcept (json.getObjValAs? (List Nat) "links")
  return toExpr (Proposal.mk ((Array.range ((rows.size+63)/64)).map fun b => rows.extract (64*b) (64*(b+1))) links)

def proposal : Proposal := clean_links%

def atRow (context index : Nat) : Facts :=
  let owner := Demand.frame context
  let position := owner.first+index-owner.entry
  (proposal.blocks[position/64]?.getD #[])[position%64]?.getD default

def after (facts : Facts) (row : Demand.Row) (instruction : Arm64.Instr) (q : Nat) : Option Nat :=
  match instruction with
  | .branch true _ => if q = 30 then some (row.index+1) else SPromote.Abstract.lookup q facts.known
  | .memory load .x 30 6 (.offset offset) =>
    let destination := if load then 30 else 100000+offset.toNat
    let operand := if load then 100000+offset.toNat else 30
    if q = destination then SPromote.Abstract.lookup operand facts.known else SPromote.Abstract.lookup q facts.known
  | _ => SPromote.Abstract.lookup q facts.known

def edgeCheck (facts : Facts) (row : Demand.Row) (instruction : Arm64.Instr) : Bool :=
  row.successors.all (fun (context,index) =>
    let next := atRow context index
    next.reachable && next.known.all (fun pair => after facts row instruction pair.1 == some pair.2))

def returnCheck (facts : Facts) (row : Demand.Row) (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .branchReg 30 true =>
    SPromote.Abstract.lookup 30 facts.known == some (((Demand.frame row.context).parent.map (fun pair => pair.2+1)).getD 0)
  | _ => true

def allowed (q : Nat) : Bool := q == 30 || decide (100000 ≤ q) && proposal.links.contains (q-100000)

def ordinary (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .memory _ .x rt 6 (.offset offset) => rt.toNat != 30 && !proposal.links.contains offset.toNat
  | .branch false _ | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
  | _ => match SPromote.Static.effects instruction with
    | none => false
    | some effects => !effects.uses.contains 30 && !effects.definitions.contains 30

def forms (index : Nat) : Bool :=
  let source := Position.source index
  let target := Position.target (Position.point index)
  match source with
  | .branch true _ => Position.kept index && (match target with | .branch true _ => true | _ => false)
  | .memory _ .x 30 6 (.offset offset) =>
    Position.kept index && decide (target = source) && proposal.links.contains offset.toNat &&
      decide (offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904)
  | _ => ordinary source && (!Position.kept index || ordinary target)

def rowCheck (facts : Facts) (row : Demand.Row) : Bool :=
  decide (facts.context = row.context ∧ facts.index = row.index) && forms row.index &&
  facts.known.all (fun pair => allowed pair.1 && decide (pair.2 ≤ 8985)) &&
  (!facts.reachable || edgeCheck facts row (Position.source row.index) && returnCheck facts row (Position.source row.index))

def blockCheck (index : Nat) : Bool :=
  match proposal.blocks[index]?,Demand.proposal.rows[index]? with
  | some facts,some rows => decide (facts.size = rows.size) &&
    (Array.range rows.size).all (fun offset => rowCheck (facts[offset]?.getD default) (rows[offset]?.getD default))
  | _,_ => false

def initialCheck : Bool := (atRow 0 0).reachable && (atRow 0 0).known.all (fun pair => decide (pair = (30,0))) &&
  decide (proposal.links = SPromote.Context.links)

#eval show IO Unit from do
  IO.println s!"Link domain proposed {proposal.links}; base {SPromote.Context.links}; root {repr (atRow 0 0)}"
  let failed := (Array.range proposal.blocks.size).filter (fun i => !blockCheck i)
  IO.println s!"Clean link origins: {proposal.blocks.size} chunks; failures {failed.toList}; initial {initialCheck}"
  IO.FS.writeFile "raw/clean/link-result.json" (Json.mkObj [("chunks",toJson proposal.blocks.size),("failed",toJson failed.toList),("initial",toJson initialCheck)]).pretty

end SClean.Links

-- Origin proposal SHA-256: c4897a0431989635ff28e9e122919b0c5b6eace5c394615ee55c382cab355fc4
