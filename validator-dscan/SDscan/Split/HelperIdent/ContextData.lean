import SDscan.Split.HelperIdent.TypeEntry

/-! [observed] Untrusted liveness data for ordinary words, byte-at calls and
the vendor gate. [inferred] Every use requires the separate checker and
semantic macro interpretation.
-- @ref LLP 0002.003#34-producers — quote finite data without trusting the producer.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Row where
  reachable : Bool
  live : List Nat
  homes : List Nat
  next : List Nat
  deriving Inhabited, Repr

deriving instance ToExpr for Row

syntax (name := contextRows) "context_rows%" : term
open Meta Elab Term in
@[term_elab contextRows] unsafe def elabContextRows : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "SDscan/Split/HelperIdent/context-proposal.json"))
  let rows ← (← IO.ofExcept (fromJson? json : Except String (Array Json))).mapM fun row => do
    return Row.mk (← IO.ofExcept (row.getObjValAs? Bool "reachable"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "live"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "homes"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "next"))
  return toExpr ((Array.range ((rows.size+63)/64)).map fun c => rows.extract (64*c) (64*(c+1)))

def proposal : Array (Array Row) := context_rows%
def row (index : Nat) : Row := (proposal[index/64]?.getD #[])[index%64]?.getD default

def privateHomes : List Nat := [2224,2272,2280,2288,2808]
def atClobbers : List Nat := [0,1,9,10,12,30,32]
def gateInputs : List Nat := [6,9,10,11,12,13,14,15,19,20,21,22,23,24,25,26,27,28]
def gateClobbers : List Nat := [0,1,3,4,5,8,9,10,11,12,13,14,15,17,19,20,21,22,23,24,25,26,27,28,30,32]
def exitLive : List Nat := [0,1,2,19,20,21,22,23,24,25,26,27,28,29,30]

def atCall (index : Nat) : Bool := match Typing.instruction index with
  | .branch true off => Typing.branchPoint index off == 1267
  | _ => false

def gate (index : Nat) : Bool := index == 2127

def next (index : Nat) : List Nat :=
  if gate index then [2195,2245] else if atCall index then [index+1] else (Typing.row index).next

def uses (index : Nat) : List Nat :=
  if gate index then gateInputs else if atCall index then [6] else
    (((SPromote.Static.effects (Typing.instruction index)).map (·.uses)).getD []).filter (· < 34)

def definitions (index : Nat) : List Nat :=
  if gate index then gateClobbers else if atCall index then atClobbers else
    match Typing.instruction index with
    | .branch true _ => [30]
    | _ => (((SPromote.Static.effects (Typing.instruction index)).map (·.definitions)).getD []).filter (· < 34)

def homeUses (index : Nat) : List Nat :=
  if gate index then [] else if atCall index then [2224,2272,2280] else
    match Typing.instruction index with
    | .memory true _ _ 6 (.offset off) => if off.toNat ∈ privateHomes then [off.toNat] else []
    | _ => []

def homeDefinitions (index : Nat) : List Nat :=
  if gate index then privateHomes else if atCall index then [2288,2808] else
    match Typing.instruction index with
    | .memory false _ _ 6 (.offset off) => if off.toNat ∈ privateHomes then [off.toNat] else []
    | _ => []

end SDscan.Split.HelperIdent.Contextual
