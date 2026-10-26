import S4V2R.Lite.Stage.Checked
import S4Homes.R1.CompilerProof
import S4V2R.Lite.Stage.LayoutProof
import S4V2R.Lite.Stage.FastPlacement

-- @ref LLP 0002.003#34-producers — staged checks on the literal Lite candidate.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem candidate_compiles :
    (S4Homes.compiler S4Homes.atomicWide).compile_with program allocation = .ok lexerImage :=
  S4Homes.R1.compileWith_from_raw S4Homes.atomicWide program allocation lexerSymbolic lexerImage
    validated allocation_checked entry_shape no_lanes preparations
    lexer_lowered lexer_layout lexerImage_allocation lexer_placement

#print axioms candidate_compiles
end S4V2R.Lite.Stage
