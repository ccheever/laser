import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G00
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk000 : Checker.chunk 0 = true := by decide +kernel
theorem chunk001 : Checker.chunk 1 = true := by decide +kernel
theorem chunk002 : Checker.chunk 2 = true := by decide +kernel
theorem chunk003 : Checker.chunk 3 = true := by decide +kernel
theorem chunk004 : Checker.chunk 4 = true := by decide +kernel
theorem chunk005 : Checker.chunk 5 = true := by decide +kernel
theorem chunk006 : Checker.chunk 6 = true := by decide +kernel
theorem chunk007 : Checker.chunk 7 = true := by decide +kernel
end STune.Checks.G00
