import Validator.Lower.FragmentV1Alloc.Lexer
import Validator.Lower.FragmentV1Alloc.Literal

/-!
[observed] Public lane B2 entry point. The concrete `lexer_compiles` theorem
connects the executable compiler to `lexerImage`; the literal theorem fixes all
code, pool and padding words. Execution refinement is supplied separately.
-- @ref LLP 0002.003#34-producers — export the kernel-checked compiler instantiation.
-/
