import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G02
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk016 : Checker.chunk 16 = true := by decide +kernel
theorem chunk017 : Checker.chunk 17 = true := by decide +kernel
theorem chunk018 : Checker.chunk 18 = true := by decide +kernel
theorem chunk019 : Checker.chunk 19 = true := by decide +kernel
theorem chunk020 : Checker.chunk 20 = true := by decide +kernel
theorem chunk021 : Checker.chunk 21 = true := by decide +kernel
theorem chunk022 : Checker.chunk 22 = true := by decide +kernel
theorem chunk023 : Checker.chunk 23 = true := by decide +kernel
end STune.Checks.G02
