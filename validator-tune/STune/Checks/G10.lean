import STune.Checker

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks.G10
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk080 : Checker.chunk 80 = true := by decide +kernel
theorem chunk081 : Checker.chunk 81 = true := by decide +kernel
theorem chunk082 : Checker.chunk 82 = true := by decide +kernel
theorem chunk083 : Checker.chunk 83 = true := by decide +kernel
theorem chunk084 : Checker.chunk 84 = true := by decide +kernel
theorem chunk085 : Checker.chunk 85 = true := by decide +kernel
theorem chunk086 : Checker.chunk 86 = true := by decide +kernel
theorem chunk087 : Checker.chunk 87 = true := by decide +kernel
end STune.Checks.G10
