import STune.Symbolic

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.ValueChecks.G05
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk040 : Symbolic.chunk 40 = true := by decide +kernel
theorem chunk041 : Symbolic.chunk 41 = true := by decide +kernel
theorem chunk042 : Symbolic.chunk 42 = true := by decide +kernel
theorem chunk043 : Symbolic.chunk 43 = true := by decide +kernel
theorem chunk044 : Symbolic.chunk 44 = true := by decide +kernel
theorem chunk045 : Symbolic.chunk 45 = true := by decide +kernel
theorem chunk046 : Symbolic.chunk 46 = true := by decide +kernel
theorem chunk047 : Symbolic.chunk 47 = true := by decide +kernel
end STune.ValueChecks.G05
