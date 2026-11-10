import Lz4Contract.Final

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — positive frozen-root completion evidence
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1
namespace LaserFragment
-- @ref LLP 0010.002#2-choices — same statement; small kernel units bound replay memory.
theorem program_contract : ProgramContract program := by exact Lz4Contract.program_contract
#print axioms program_contract
end LaserFragment
