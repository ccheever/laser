-- @ref LLP 0050.001.008#second-review
import StepsToReturn
open ArmBlock ArmBlock.Link Laser.Portable

theorem fast : FitsBudget peer1 2 5 := by
  intro s p slot empty _ size
  have address : X p = p := Nat.mod_eq_of_lt (by omega)
  conv in Path.decodeAll _ => cbv
  simp [count,next,exec,Addr.get,State.low,State.set,State.flags,Operand.get,clip,
    Option.join,guard,slot,empty,address,outputOnly]

#print axioms fast
