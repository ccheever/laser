import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G07
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk056 : Checker.chunk 56 = true := by decide +kernel
theorem chunk057 : Checker.chunk 57 = true := by decide +kernel
theorem chunk058 : Checker.chunk 58 = true := by decide +kernel
theorem chunk059 : Checker.chunk 59 = true := by decide +kernel
theorem chunk060 : Checker.chunk 60 = true := by decide +kernel
theorem chunk061 : Checker.chunk 61 = true := by decide +kernel
theorem chunk062 : Checker.chunk 62 = true := by decide +kernel
theorem chunk063 : Checker.chunk 63 = true := by decide +kernel
end STune.Checks.G07
