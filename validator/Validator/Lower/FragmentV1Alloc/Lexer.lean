import Validator.Lower.FragmentV1Alloc.LayoutProof
import Validator.Lower.FragmentV1Alloc.FastPlacement

/-!
[observed] The concrete whole-compilation equality is assembled from the frozen
program contract, checked allocation, per-function lowering/resolution, checked
encoding and full image placement. This theorem claims compilation, not execution
refinement; the latter remains lane sim's separate certificate obligation.
-- @ref LLP 0002.003#34-producers — instantiate the fallible compiler without trusting candidate generation.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerCompilation : Except CompileError Image := compiler.compile lexerS3

theorem lexer_entryShape : EntryShape lexerS3 := by decide +kernel

theorem lexer_compiles : compiler.compile lexerS3 = .ok lexerImage := by
  rewrite [compiler_compile, lexerAllocation_plan]
  exact compileWith_from_raw lexerS3 lexerAllocation lexerSymbolic lexerImage
    lexerS3_programContract.1 lexer_check lexer_entryShape lexer_no_lanes lexer_lowered
    lexer_layout lexerImage_allocation lexer_placement

#print axioms checkerSound
#print axioms encodeRoundTrip
#print axioms placementSound
#print axioms lexer_lowered
#print axioms lexer_encoded
#print axioms lexer_compiles
end Validator.Lower.FragmentV1Alloc
