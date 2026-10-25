import Validator.Lower.FragmentV1Alloc.LexerData
import Validator.Lower.FragmentV1Alloc.Encoded
import Validator.Lower.FragmentV1Alloc.PlacementProof

/-!
[observed] Concrete image data, per-function lowering equalities, and all encoded
blocks are kernel checked. The remaining resolution/layout compilation equality
is not asserted here; REPORT.md records the bounded attempts and next steps.
-- @ref LLP 0002.003#34-producers — executable compiler and honest artifact boundary.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def lexerCompilation : Except CompileError Image := compiler.compile lexerS3

#print axioms checkerSound
#print axioms encodeRoundTrip
#print axioms placementSound
#print axioms lexer_lowered
#print axioms lexer_encoded
end Validator.Lower.FragmentV1Alloc
