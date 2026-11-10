import Derive.Json.Cert

/-!
[inferred] D1's headline: within the contract's 64 MiB cap, the block model's
tier (ii) result (ordered positions, or refusal) equals the serial
reference's, for the general block step and for the words' fast paths. The
`Derivation` statement is the proof route: library lemma (h) and obligations
O8–O10 give the headline, with nothing JSON-specific proved by induction.
-/
namespace Derive.Json
open Derive.Json.Block Derive.Json.Cert

def headline : Prop :=
  ∀ input : List Byte, input.length ≤ maxLength → blockModel input = reference input

def headlineFast : Prop :=
  ∀ input : List Byte, input.length ≤ maxLength → blockModelFast input = reference input

/-- The headline from the library and the per-kernel obligations. -/
def derivation : Prop :=
  blockedStatement → O8_padding → O9_block → O10_finish → headline ∧ headlineFast

/-- O9 from the word-level obligations and the library. -/
def blockDerivation : Prop :=
  simulationStatement → composeStatement → packedScanStatement → packStatement →
    validMaskStatement →
    O1_staging → O1_emit → O4_escape → O5_prefixXor → O6_predecessor → O7_lane → O9_block

end Derive.Json
