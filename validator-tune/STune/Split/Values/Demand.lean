import STune.Certificate

/-!
[inferred] Hardware demands follow BL into the callee and RET to proposed
continuations. The proposal is data; subsequent checks must justify every use.
-- @ref LLP 0002.003#34-producers — retain explicit interprocedural demand obligations.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Demands where
  source : Array (Array (List Nat))
  target : Array (Array (List Nat))
  successors : Array (Array (List Nat))
  deriving Repr

deriving instance ToExpr for Demands

private def chunks (values : Array α) : Array (Array α) :=
  (Array.range ((values.size+63)/64)).map fun b => values.extract (64*b) (64*(b+1))

syntax (name := demandSnapshot) "values_demand%" : term
open Meta Elab Term in
@[term_elab demandSnapshot] unsafe def elabDemandSnapshot : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "STune/Split/Values/raw/demand.json"))
  let source ← IO.ofExcept (json.getObjValAs? (Array (List Nat)) "source")
  let target ← IO.ofExcept (json.getObjValAs? (Array (List Nat)) "target")
  let successors ← IO.ofExcept (json.getObjValAs? (Array (List Nat)) "successors")
  return toExpr (Demands.mk (chunks source) (chunks target) (chunks successors))

def demands : Demands := values_demand%
def sourceLive (index : Nat) : List Nat := (demands.source[index/64]?.getD #[])[index%64]?.getD []
def targetLive (index : Nat) : List Nat := (demands.target[index/64]?.getD #[])[index%64]?.getD []
def nexts (index : Nat) : List Nat := (demands.successors[index/64]?.getD #[])[index%64]?.getD []

end STune.Split.Values
