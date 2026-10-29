import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G04
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk032 : Checker.chunk 32 = true := by decide +kernel
theorem chunk033 : Checker.chunk 33 = true := by decide +kernel
theorem chunk034 : Checker.chunk 34 = true := by decide +kernel
theorem chunk035 : Checker.chunk 35 = true := by decide +kernel
theorem chunk036 : Checker.chunk 36 = true := by decide +kernel
theorem chunk037 : Checker.chunk 37 = true := by decide +kernel
theorem chunk038 : Checker.chunk 38 = true := by decide +kernel
theorem chunk039 : Checker.chunk 39 = true := by decide +kernel
end STune.Checks.G04
