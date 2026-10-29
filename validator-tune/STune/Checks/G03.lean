import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G03
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk024 : Checker.chunk 24 = true := by decide +kernel
theorem chunk025 : Checker.chunk 25 = true := by decide +kernel
theorem chunk026 : Checker.chunk 26 = true := by decide +kernel
theorem chunk027 : Checker.chunk 27 = true := by decide +kernel
theorem chunk028 : Checker.chunk 28 = true := by decide +kernel
theorem chunk029 : Checker.chunk 29 = true := by decide +kernel
theorem chunk030 : Checker.chunk 30 = true := by decide +kernel
theorem chunk031 : Checker.chunk 31 = true := by decide +kernel
end STune.Checks.G03
