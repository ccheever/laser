import Validator.Lower.FragmentV1Alloc.Lexer
import Validator.Lower.FragmentV1Alloc.Literal

/-!
[observed] Public lane B2 entry point. `compiler`, `lexerImage`, the manifest,
lowering/encoding equalities and literal words are available. The concrete
`lexer_compiles` theorem remains open; see REPORT.md before using this artifact
as a kernel-checked compiler instantiation.
-- @ref LLP 0002.003#34-producers — expose proved results without a placeholder refinement.
-/
