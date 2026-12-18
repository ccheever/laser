-- @ref LLP 0049.013#application-proof — executable counterexample only.
-- Run on the 128-word test case after translating it with the frozen compiler.
import Entry

namespace Laser.Machine.Caller
private def black : List Word := List.replicate 128 (0#64)
private def white : List Word := List.replicate 128 (BitVec.allOnes 64)

#guard (white.map (ones 64)).sum == 8192
#guard entry0 (applyBlock portable) 17 black white == some (0#64)
#guard entry0 (applyBlock machine) 17 black white == some (0#64)
end Laser.Machine.Caller
