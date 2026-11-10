import Derive.Json.Proofs.Block
import Derive.Json.Statement

namespace Derive.Json.Proofs
open Derive Derive.Json Derive.Json.Block Derive.Json.Cert

/-- The frozen headline route, with its reusable blocked theorem supplied. -/
theorem headlines_from_obligations : derivation := by
  intro blocked pad ob finishFacts
  rcases finishFacts with ⟨sticky, refuses, projection, emptyAny, tracksAny, finishEq, initialRel, initialClean⟩
  have run_general := blocked State Byte Carry (Bool × Bool × Bool) serial
    State.failed State.any rel space π Carry.init blockStep finish ob.1 pad sticky refuses
    projection emptyAny tracksAny finishEq initialRel initialClean
  have run_fast := blocked State Byte Carry (Bool × Bool × Bool) serial
    State.failed State.any rel space π Carry.init blockStepFast finish ob.2 pad sticky refuses
    projection emptyAny tracksAny finishEq initialRel initialClean
  constructor
  · intro input bound
    exact run_general input (Nat.le_trans (Nat.add_le_add_right bound 64) (by decide))
  · intro input bound
    exact run_fast input (Nat.le_trans (Nat.add_le_add_right bound 64) (by decide))

theorem headline_of_library (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (vm : validMaskStatement)
    (por : packedOrStatement) (blocked : blockedStatement) : headline :=
  (headlines_from_obligations blocked padding
    (block_of_library sim comp ps pk vm por) finishing).1

theorem headlineFast_of_library (sim : simulationStatement) (comp : composeStatement)
    (ps : packedScanStatement) (pk : packStatement) (vm : validMaskStatement)
    (por : packedOrStatement) (blocked : blockedStatement) : headlineFast :=
  (headlines_from_obligations blocked padding
    (block_of_library sim comp ps pk vm por) finishing).2

end Derive.Json.Proofs
