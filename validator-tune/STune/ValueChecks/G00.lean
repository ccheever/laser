import STune.Symbolic

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.ValueChecks.G00
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk000 : Symbolic.chunk 0 = true := by decide +kernel
theorem chunk001 : Symbolic.chunk 1 = true := by decide +kernel
theorem chunk002 : Symbolic.chunk 2 = true := by decide +kernel
theorem chunk003 : Symbolic.chunk 3 = true := by decide +kernel
theorem chunk004 : Symbolic.chunk 4 = true := by decide +kernel
theorem chunk005 : Symbolic.chunk 5 = true := by decide +kernel
theorem chunk006 : Symbolic.chunk 6 = true := by decide +kernel
theorem chunk007 : Symbolic.chunk 7 = true := by decide +kernel
end STune.ValueChecks.G00
