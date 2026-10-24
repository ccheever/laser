import Validator.Arm64
import Std.Tactic.BVDecide

namespace Validator.Arm64.Tests

-- @ref LLP 0002.003#2-the-precedents-and-the-route-they-point-to — [observed] these symbolic checks exercise the intended core proof tools.
example (a b : BitVec 32) : (addWithCarry a b false).1 = a + b := by
  simp only [addWithCarry]
  bv_decide

example (a b : BitVec 64) : (addWithCarry a (~~~b) true).1 = a - b := by
  simp only [addWithCarry]
  bv_decide

example (a b : BitVec 32) : (addWithCarry a (~~~b) true).2.z = (a == b) := by
  simp only [addWithCarry]
  bv_decide

example (s : State) (value : BitVec 32) :
    ((s.write .w32 0 value).readX 0).extractLsb' 32 32 = 0 := by
  simp [State.write, State.writeX, State.readX, Width.bits]
  bv_decide

-- [observed] Both kernel evaluation and compiled execution are available without extraction.
#guard (decode 0x4f02e740) == some (.vecMovi 0 90 false)
#eval do
  unless (exec (.addSub .w32 false false 0 31 (.shifted 31 .lsl 0)) {}).readX 0 == 0 do
    throw (IO.userError "#eval arithmetic regression")

end Validator.Arm64.Tests
