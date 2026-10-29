import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G08
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk064 : Checker.chunk 64 = true := by decide +kernel
theorem chunk065 : Checker.chunk 65 = true := by decide +kernel
theorem chunk066 : Checker.chunk 66 = true := by decide +kernel
theorem chunk067 : Checker.chunk 67 = true := by decide +kernel
theorem chunk068 : Checker.chunk 68 = true := by decide +kernel
theorem chunk069 : Checker.chunk 69 = true := by decide +kernel
theorem chunk070 : Checker.chunk 70 = true := by decide +kernel
theorem chunk071 : Checker.chunk 71 = true := by decide +kernel
end STune.Checks.G08
