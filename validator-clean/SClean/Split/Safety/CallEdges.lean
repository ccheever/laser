import SClean.SourceRows

/-!
[inferred] Every actual call row has its return-matched child context. Row
validity checks outgoing edges; this local certificate also rules out an
empty call edge list.
-- @ref LLP 0002.003#34-producers — close call-context existence for the local safety induction.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def callEdgeRow (row : Demand.Row) : Bool :=
  match Position.source row.index with
  | .branch true _ => (Demand.child row.context row.index).isSome
  | _ => true

def callEdgeChunk (chunk : Nat) : Bool :=
  match Demand.proposal.rows[chunk]? with
  | none => false
  | some rows => rows.all callEdgeRow

end SClean.Split.Safety
