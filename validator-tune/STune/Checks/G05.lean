import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G05
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk040 : Checker.chunk 40 = true := by decide +kernel
theorem chunk041 : Checker.chunk 41 = true := by decide +kernel
theorem chunk042 : Checker.chunk 42 = true := by decide +kernel
theorem chunk043 : Checker.chunk 43 = true := by decide +kernel
theorem chunk044 : Checker.chunk 44 = true := by decide +kernel
theorem chunk045 : Checker.chunk 45 = true := by decide +kernel
theorem chunk046 : Checker.chunk 46 = true := by decide +kernel
theorem chunk047 : Checker.chunk 47 = true := by decide +kernel
end STune.Checks.G05
