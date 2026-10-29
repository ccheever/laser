import STune.Symbolic

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.ValueChecks.G03
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk024 : Symbolic.chunk 24 = true := by decide +kernel
theorem chunk025 : Symbolic.chunk 25 = true := by decide +kernel
theorem chunk026 : Symbolic.chunk 26 = true := by decide +kernel
theorem chunk027 : Symbolic.chunk 27 = true := by decide +kernel
theorem chunk028 : Symbolic.chunk 28 = true := by decide +kernel
theorem chunk029 : Symbolic.chunk 29 = true := by decide +kernel
theorem chunk030 : Symbolic.chunk 30 = true := by decide +kernel
theorem chunk031 : Symbolic.chunk 31 = true := by decide +kernel
end STune.ValueChecks.G03
