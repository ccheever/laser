import SDscan.Split.InlineIdent.Origins.Proposal
import SDscan.Split.InlineIdent.Replay.Data

/-! [inferred] Propose a correspondence between origin contexts and atomic replay contexts.
-- @ref LLP 0002.003#34-producers — a quoted map has no authority until every used row and edge is checked.
-/
namespace SDscan.Split.InlineIdent
open Validator Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := originReplayMap) "origin_replay_map%" : term
open Meta Elab Term in
@[term_elab originReplayMap] unsafe def elabOriginReplayMap : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "SDscan/Split/InlineIdent/Data/origin-replay-map.json"))
  let values ← IO.ofExcept (fromJson? json : Except String (Array (Option Nat)))
  let chunks := (Array.range ((values.size+63)/64)).map fun i => values.extract (64*i) (64*(i+1))
  return toExpr chunks

def originReplayData : Array (Array (Option Nat)) := origin_replay_map%
def originReplay (number : Nat) : Option Nat := (originReplayData[number/64]?.getD #[])[number%64]?.getD none

def originReplayCheck (number : Nat) : Bool :=
  let row := originRow number
  decide ((row.index = 1832 → number = 4568) ∧ (row.index = 1889 → number = 4625) ∧
    (row.index = 3360 → number = 1988) ∧ (row.index = 3446 → number = 2074)) &&
  match originReplay number with
  | none => true
  | some replay =>
    decide (replay < 4669 ∧ (replayRow replay).context = row.context ∧ (replayRow replay).index = row.index) &&
    if row.index = 1832 ∨ row.index = 3360 then true
    else row.next.all fun child => match originReplay child with
      | none => false
      | some next => decide (next ∈ (replayRow replay).next)

def originReplayChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4938-64*chunk))).all fun offset => originReplayCheck (64*chunk+offset)

end SDscan.Split.InlineIdent
