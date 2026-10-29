import STune.Symbolic

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.ValueChecks.G02
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk016 : Symbolic.chunk 16 = true := by decide +kernel
theorem chunk017 : Symbolic.chunk 17 = true := by decide +kernel
theorem chunk018 : Symbolic.chunk 18 = true := by decide +kernel
theorem chunk019 : Symbolic.chunk 19 = true := by decide +kernel
theorem chunk020 : Symbolic.chunk 20 = true := by decide +kernel
theorem chunk021 : Symbolic.chunk 21 = true := by decide +kernel
theorem chunk022 : Symbolic.chunk 22 = true := by decide +kernel
theorem chunk023 : Symbolic.chunk 23 = true := by decide +kernel
end STune.ValueChecks.G02
