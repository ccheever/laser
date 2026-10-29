import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G09
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk072 : Checker.chunk 72 = true := by decide +kernel
theorem chunk073 : Checker.chunk 73 = true := by decide +kernel
theorem chunk074 : Checker.chunk 74 = true := by decide +kernel
theorem chunk075 : Checker.chunk 75 = true := by decide +kernel
theorem chunk076 : Checker.chunk 76 = true := by decide +kernel
theorem chunk077 : Checker.chunk 77 = true := by decide +kernel
theorem chunk078 : Checker.chunk 78 = true := by decide +kernel
theorem chunk079 : Checker.chunk 79 = true := by decide +kernel
end STune.Checks.G09
