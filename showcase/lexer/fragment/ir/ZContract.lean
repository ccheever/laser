import Program
import Validator.Showcase.FragmentV1Relation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — positive frozen-root completion evidence
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1
namespace LaserFragment
-- Kernel reduction only. No compiler/VM proof oracle.
theorem program_contract : ProgramContract program := by decide +kernel
#print axioms program_contract
end LaserFragment
