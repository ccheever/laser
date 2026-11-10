import Derive.Json.Proofs.Headline
import Derive.Proofs.Blocked
import Derive.Proofs.Composition
import Derive.Proofs.PackedScan
import Derive.Proofs.Packing
import Derive.Proofs.ValidMask
import Derive.Proofs.Simulation
import Derive.Json.Proofs.PackedOr

namespace Derive.Json.Proofs

/-- The general block algorithm equals the serial reference within the input cap. -/
theorem headline : Derive.Json.headline :=
  headline_of_library Derive.Proofs.lemma_i Derive.Proofs.lemma_c
    Derive.Proofs.lemma_e Derive.Proofs.lemma_f Derive.Proofs.lemma_j
    packedOr_of_library Derive.Proofs.lemma_h

/-- The fast-path block algorithm equals the same serial reference. -/
theorem headlineFast : Derive.Json.headlineFast :=
  headlineFast_of_library Derive.Proofs.lemma_i Derive.Proofs.lemma_c
    Derive.Proofs.lemma_e Derive.Proofs.lemma_f Derive.Proofs.lemma_j
    packedOr_of_library Derive.Proofs.lemma_h

end Derive.Json.Proofs
