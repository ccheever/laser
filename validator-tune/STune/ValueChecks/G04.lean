import STune.Symbolic

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.ValueChecks.G04
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk032 : Symbolic.chunk 32 = true := by decide +kernel
theorem chunk033 : Symbolic.chunk 33 = true := by decide +kernel
theorem chunk034 : Symbolic.chunk 34 = true := by decide +kernel
theorem chunk035 : Symbolic.chunk 35 = true := by decide +kernel
theorem chunk036 : Symbolic.chunk 36 = true := by decide +kernel
theorem chunk037 : Symbolic.chunk 37 = true := by decide +kernel
theorem chunk038 : Symbolic.chunk 38 = true := by decide +kernel
theorem chunk039 : Symbolic.chunk 39 = true := by decide +kernel
end STune.ValueChecks.G04
