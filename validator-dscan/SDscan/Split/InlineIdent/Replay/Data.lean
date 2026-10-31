import SDscan.Split.InlineIdent.Code

/-! [inferred] Untrusted finite call-context proposal for whole-path replay.
The helper's scalar clobber set includes its lookahead register x13.
-- @ref LLP 0002.003#34-producers — quote proposed data and check it independently.
-/
namespace SDscan.Split.InlineIdent
open Validator Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure ReplayRow where
  context : List Nat
  index : Nat
  uses : Nat
  definitions : Nat
  live : Nat
  next : List Nat
  deriving Repr,Inhabited

structure ReplayData where
  homes : List Nat
  helperHomes : List Nat
  inlineHomes : List Nat
  rows : Array (Array ReplayRow)
  deriving Repr

deriving instance ToExpr for ReplayRow
deriving instance ToExpr for ReplayData

syntax (name := inlineReplayData) "inline_replay_data%" : term
open Meta Elab Term in
@[term_elab inlineReplayData] unsafe def elabInlineReplayData : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "SDscan/Split/InlineIdent/Data/replay-proposal.json"))
  let homes ← IO.ofExcept (json.getObjValAs? (List Nat) "candidate")
  let siteHomes ← IO.ofExcept (json.getObjVal? "site_homes")
  let helper ← IO.ofExcept (siteHomes.getObjValAs? (List Nat) "1832")
  let inlineHomes ← IO.ofExcept (siteHomes.getObjValAs? (List Nat) "3360")
  let rows ← (← IO.ofExcept (json.getObjVal? "rows" >>= Json.getArr?)).mapM fun row => do
    return ReplayRow.mk (← IO.ofExcept (row.getObjValAs? (List Nat) "context"))
      (← IO.ofExcept (row.getObjValAs? Nat "index"))
      (← IO.ofExcept (row.getObjValAs? Nat "use"))
      (← IO.ofExcept (row.getObjValAs? Nat "define"))
      (← IO.ofExcept (row.getObjValAs? Nat "live"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "next"))
  let chunks := (Array.range ((rows.size+63)/64)).map fun i => rows.extract (64*i) (64*(i+1))
  return toExpr (ReplayData.mk homes helper inlineHomes chunks)

def replayData : ReplayData := inline_replay_data%
def replayRow (number : Nat) : ReplayRow := (replayData.rows[number/64]?.getD #[])[number%64]?.getD default
def sourceInstruction (index : Nat) : Arm64.Instr := SShape.Certificate.target index

end SDscan.Split.InlineIdent
