import STune.Split.Control.Initial
import STune.Split.Control.BooleanTerms

/-!
[inferred] Replay uses the actual callee edge and all saved continuations.
The liveness proposal only chooses a candidate invariant; this checker
revalidates every equality, Boolean claim and successor needed by that invariant.
-- @ref LLP 0002.003#34-producers — check interprocedural recipes without the symbolic call cut.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def blockAt (number : Nat) : Block := proposal.blocks[number]?.getD default

def replayIncoming (block : Block) (values : Symbolic.Pair) : Bool :=
  (List.range 34).all (fun q => if decide (dataLocation q ∧ entryCommon block q) then
    decide (values.source q = values.target q) else true) &&
  Symbolic.incomingCheck block values && block.claims.all (fun claim => bitCheck (values.source claim.1))

def replayOutput (block : Block) (values : Symbolic.Pair) : Bool :=
  (realNext (block.stop-1)).all (fun index => match proposal.blocks.find? (fun next => next.start == index) with
    | none => false
    | some next => replayIncoming next values)

def replayBranchRow (index : Nat) (values : Symbolic.Pair) : Bool :=
  branchBoolean (source index) values.source &&
    (selected index).toList.all (fun instruction => branchBoolean instruction values.target)

def replayStep (block : Block) (values : Symbolic.Pair) (offset : Nat) : Option Symbolic.Pair :=
  if replayBranchRow (block.start+offset) values then Symbolic.step (block.start+offset) values else none

def replayRows (block : Block) : List Nat := List.range (block.stop-block.start)

def replayExecute (block : Block) : Option Symbolic.Pair :=
  (replayRows block).foldlM (replayStep block) (replayInitial block)

def replayCheck (block : Block) : Bool :=
  block.claims.all (fun claim => decide (claim.1 ≠ 30)) &&
  match replayExecute block with
  | none => false
  | some values => replayOutput block values

#eval show IO Unit from do
  let failures := proposal.blocks.filter (fun block => !replayCheck block)
  IO.println s!"Actual control replay: {proposal.blocks.size} blocks; failures {failures.toList.map (·.start)}"

end STune.Split.Control
