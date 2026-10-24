import InspectProof
open Lean
#eval (do
  let env ← mkEmptyEnvironment
  discard <| (dependencies env.toKernelEnv `missing.proof.dependency).run (∅, ∅)
  : IO Unit)
