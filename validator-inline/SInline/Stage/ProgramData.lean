import SInline.Program
import S4Homes.Compiler

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def program : Program := SInline.inlineProgram
def plannedAllocation : AllocationCandidate := plan program
end SInline.Stage
