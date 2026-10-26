import S4Homes.R1.CompilerProof
import S4Homes.Recipe.R1.LayoutProof
import S4Homes.Recipe.R1.FastPlacement
import Validator.Lower.FragmentV1Alloc.Lexer
import Validator.Lower.FragmentV1.CertificateLexerControl

-- @ref LLP 0002.003#118-s4-the-route — assemble configured compilation from independently checked stages.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem candidate_compiles :
    (S4Homes.compiler atomicWide).compile_with lexerS3 lexerAllocation = .ok lexerImage :=
  S4Homes.R1.compileWith_from_raw atomicWide lexerS3 lexerAllocation lexerSymbolic lexerImage
    lexerS3_programContract.1 lexer_check FragmentV1Alloc.lexer_entryShape lexer_no_lanes
    Certificate.lexer_loop_preparations_supported
    lexer_lowered lexer_layout lexerImage_allocation lexer_placement

#print axioms candidate_compiles
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
