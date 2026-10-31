/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.BaselineShared
import SShape.Lookup

/-! [observed] Untrusted descriptor and return-type data. All uses require
the separate instruction/edge checker, rather than trusting the Python analysis.
-- @ref LLP 0002.003#34-producers — quote proposed finite data; prove its interpretation independently.
-/
namespace SDscan.Split.Line.ScalarTyping.Typing
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Row where
  reachable : Bool
  regs : List (Nat × Nat)
  next : List Nat
  deriving Inhabited, Repr

structure Proposal where
  slots : List (Nat × Nat)
  entries : Array Nat
  returns : Array (List Nat)
  rows : Array (Array Row)
  deriving Repr

deriving instance ToExpr for Row
deriving instance ToExpr for Proposal

syntax (name := helperTypes) "scalar_types%" : term
open Meta Elab Term in
@[term_elab helperTypes] unsafe def elabHelperTypes : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "SDscan/Split/Line/ScalarTyping/type-proposal.json"))
  let slots ← IO.ofExcept (json.getObjValAs? (List (Nat × Nat)) "slots")
  let entries ← IO.ofExcept (json.getObjValAs? (Array Nat) "entries")
  let returns ← IO.ofExcept (json.getObjValAs? (Array (List Nat)) "returns")
  let rows ← (← IO.ofExcept (json.getObjValAs? (Array Json) "rows")).mapM fun row => do
    return Row.mk (← IO.ofExcept (row.getObjValAs? Bool "reachable"))
      (← IO.ofExcept (row.getObjValAs? (List (Nat × Nat)) "live"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "next"))
  let chunks := (Array.range ((rows.size+63)/64)).map fun c => rows.extract (64*c) (64*(c+1))
  return toExpr (Proposal.mk slots entries returns chunks)

def proposal : Proposal := scalar_types%
def row (index : Nat) : Row := (proposal.rows[index/64]?.getD #[])[index%64]?.getD default
def regType (r : Row) (register : Nat) : Nat :=
  ((r.regs.find? (·.1 == register)).map (·.2)).getD 0
def slotType (offset : Nat) : Nat :=
  ((proposal.slots.find? (·.1 == offset)).map (·.2)).getD 0
def instruction (index : Nat) : Instr := SShape.Certificate.target index
def returnSites (tag : Nat) : List Nat := proposal.returns[tag-100]?.getD []

structure Environment where
  input : Showcase.FragmentV1.EntryInput
  host : Addr

def Tag (env : Environment) (tag : Nat) (value : Addr) : Prop :=
  if tag = 0 then True
  else if tag = 1 then value = env.input.source
  else if tag = 2 then value = BitVec.ofNat 64 env.input.n
  else if tag = 3 then value = BitVec.ofNat 64 (env.input.n+64)
  else if tag = 100 then value = env.host
  else ∃ point ∈ returnSites tag, value = env.input.imageBase+BitVec.ofNat 64 (4*point)

def Registers (env : Environment) (r : Row) (s : Arm64.State) : Prop :=
  ∀ register : Fin 31, Tag env (regType r register.val) (s.x register)

def Homes (env : Environment) (s : Showcase.FragmentV1.FragmentV1Machine.State) : Prop :=
  ∀ cell ∈ proposal.slots,
    s.initialized (env.input.frames+BitVec.ofNat 64 cell.1) = true →
    Tag env cell.2 (s.machine.mem.readLE (env.input.frames+BitVec.ofNat 64 cell.1) 8)

end SDscan.Split.Line.ScalarTyping.Typing
