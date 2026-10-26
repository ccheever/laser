import S4Homes.Compiler
import S4Shape.Callee.LiteProgram
import S4Shape.V2.CheckedCompilation

-- @ref LLP 0002.003#34-producers — staged checks on the literal Lite candidate.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def program : Program := S4Shape.Callee.Lite.program
def allocation : AllocationCandidate := plan program

end S4V2R.Lite.Stage
