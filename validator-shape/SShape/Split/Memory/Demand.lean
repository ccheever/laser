import SShape.Split.Rows
import STune.Split.Memory.Metadata

/-! [inferred] This is an untrusted demand proposal over actual call edges
and conservative returns. The whole changed regions are atomic boundaries.
-- @ref LLP 0002.003#34-producers — independently check liveness instead of interpreting call-clobber summaries as actual machine writes.
-/
namespace SShape.Split.Memory.Demand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Row where
  index : Nat
  uses : List Nat
  defs : List Nat
  next : List Nat
  live : List Nat
  deriving Inhabited

structure Proposal where
  rows : Array (Array Row)
  calls : List Nat

deriving instance ToExpr for Row
deriving instance ToExpr for Proposal

syntax (name := memoryDemand) "memory_demand%" : term
open Meta Elab Term in
@[term_elab memoryDemand] unsafe def elabMemoryDemand : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/memory/demand.json"))
  let rows ← (← IO.ofExcept (json.getObjValAs? (Array Json) "rows")).mapM fun r => do
    return Row.mk (← IO.ofExcept (r.getObjValAs? Nat "index"))
      (← IO.ofExcept (r.getObjValAs? (List Nat) "uses"))
      (← IO.ofExcept (r.getObjValAs? (List Nat) "defs"))
      (← IO.ofExcept (r.getObjValAs? (List Nat) "next"))
      (← IO.ofExcept (r.getObjValAs? (List Nat) "live"))
  let calls ← IO.ofExcept (json.getObjValAs? (List Nat) "calls")
  let chunks := (Array.range ((rows.size+63)/64)).map fun b => rows.extract (64*b) (64*(b+1))
  return toExpr (Proposal.mk chunks calls)

def proposal : Proposal := memory_demand%
def row (i : Nat) : Row := (proposal.rows[i/64]?.getD #[])[i%64]?.getD default

def interior (i : Nat) : Bool := decide (
  (76 < i ∧ i < 91) ∨ (1844 < i ∧ i < 1867) ∨
  (3362 < i ∧ i < 3376) ∨ (3390 < i ∧ i < 3413) ∨ (3934 < i ∧ i < 3967))

def special (i : Nat) : Bool := decide (i ∈ [76,1844,3362,3390,3934])

def effects (instruction : Instr) : Option (List Nat × List Nat) :=
  match instruction with
  | .branch true _ | .branchReg 30 true => some ([],[])
  | _ => (STune.Checker.effects instruction).map fun (uses,defs) =>
      (uses.filter (· != 30),defs.filter (· != 30))

def expectedEffects (i : Nat) : Option (List Nat × List Nat) :=
  if interior i then some ([],[])
  else if i == 76 then some ([6,9,13],[0,1,3,13,32])
  else if i == 1844 || i == 3362 then some ([12],[0,17,32])
  else if i == 3390 then some ([4],[0,17,32])
  else if i == 3934 then some ([4],[5,7,17,32])
  else effects (Certificate.source i)

def next (i : Nat) : List Nat :=
  if interior i then []
  else if i == 76 then [76,91]
  else if i == 1844 then [1867]
  else if i == 3362 then [3376]
  else if i == 3390 then [3413]
  else if i == 3934 then [3967]
  else match Certificate.source i with
  | .branch true off => [(BitVec.ofNat 64 (4*i)+off).toNat/4]
  | .branchReg .. => proposal.calls
  | instruction => Checker.next i instruction

def sourceForm (instruction : Instr) : Bool := match instruction with
  | .memory _ .x 30 6 (.offset off) =>
    decide (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∈ SClean.Links.proposal.links)
  | _ => STune.Split.Memory.Metadata.targetForm instruction

def check (i : Nat) : Bool :=
  let r := row i
  decide (r.index = i ∧ expectedEffects i = some (r.uses,r.defs) ∧ r.next = next i) &&
  r.live.all (fun q => decide ((q < 31 ∧ q ≠ 30) ∨ q = 32)) &&
  Checker.subset r.uses r.live &&
  r.next.all (fun j => decide (j < 4419) && Checker.subset ((row j).live.filter (· ∉ r.defs)) r.live) &&
  (if interior i || special i then true else
    sourceForm (Certificate.source i) &&
    (match Certificate.source i with
      | .adr false _ off => decide ((BitVec.ofNat 64 (4*i)+off).toNat = 24108)
      | .branch true _ => decide (i+1 ∈ proposal.calls)
      | _ => true) && decide ((Certificate.row i).width = true ∧
      Certificate.emitted i = [Checker.relocated i]))

def chunk (n : Nat) : Bool :=
  (List.range (min 64 (4419-64*n))).all (fun j => check (64*n+j))

#eval show IO Unit from do
  let failed := (List.range 4419).filter (fun i => !check i)
  IO.println s!"Memory boundary demand: 4419 sites; failures {failed}"

end SShape.Split.Memory.Demand
