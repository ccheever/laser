import SDscan.Split.Quote.ContextBoundary
import SDscan.Split.Quote.TargetPath
import SDscan.Split.Quote.SourceImage

/-! [inferred] A regional outcome consumes a nonempty real scalar snippet
and produces one actual target path, meeting at 3677 or caller word 761.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — a concrete local simulation result, not a new frozen-row premise.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false

structure ScanOutcome (run : Run 2) (source target : FragmentV1Machine.State) where
  sourceCode : List Arm64.Instr
  targetCode : List Arm64.Instr
  join : Nat
  cases : join = 3677 ∨ join = 761
  progress : sourceCode ≠ []
  located : Word.Located sourceImage sourceCode source
  path : TargetPath targetCode target
  boundary : ContextBoundary run join (Word.execute sourceCode source) (Word.execute targetCode target)

end SDscan.Split.Quote
