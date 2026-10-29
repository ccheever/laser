import STune.Symbolic

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.ValueChecks.G01
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk008 : Symbolic.chunk 8 = true := by decide +kernel
theorem chunk009 : Symbolic.chunk 9 = true := by decide +kernel
theorem chunk010 : Symbolic.chunk 10 = true := by decide +kernel
theorem chunk011 : Symbolic.chunk 11 = true := by decide +kernel
theorem chunk012 : Symbolic.chunk 12 = true := by decide +kernel
theorem chunk013 : Symbolic.chunk 13 = true := by decide +kernel
theorem chunk014 : Symbolic.chunk 14 = true := by decide +kernel
theorem chunk015 : Symbolic.chunk 15 = true := by decide +kernel
end STune.ValueChecks.G01
