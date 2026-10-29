import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G01
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk008 : Checker.chunk 8 = true := by decide +kernel
theorem chunk009 : Checker.chunk 9 = true := by decide +kernel
theorem chunk010 : Checker.chunk 10 = true := by decide +kernel
theorem chunk011 : Checker.chunk 11 = true := by decide +kernel
theorem chunk012 : Checker.chunk 12 = true := by decide +kernel
theorem chunk013 : Checker.chunk 13 = true := by decide +kernel
theorem chunk014 : Checker.chunk 14 = true := by decide +kernel
theorem chunk015 : Checker.chunk 15 = true := by decide +kernel
end STune.Checks.G01
