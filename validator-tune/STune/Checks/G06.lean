import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G06
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk048 : Checker.chunk 48 = true := by decide +kernel
theorem chunk049 : Checker.chunk 49 = true := by decide +kernel
theorem chunk050 : Checker.chunk 50 = true := by decide +kernel
theorem chunk051 : Checker.chunk 51 = true := by decide +kernel
theorem chunk052 : Checker.chunk 52 = true := by decide +kernel
theorem chunk053 : Checker.chunk 53 = true := by decide +kernel
theorem chunk054 : Checker.chunk 54 = true := by decide +kernel
theorem chunk055 : Checker.chunk 55 = true := by decide +kernel
end STune.Checks.G06
