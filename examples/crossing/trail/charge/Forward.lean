-- @ref LLP 0049.017.011#the-experiment-i-stand-behind
import Trail
import Carry
import Request
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000

section Projection
attribute [local simp] register cell State.low

def delivery : Epilogue := ⟨selected.test, by
  check_exit selected.test
  all_goals simp [selected,Carrier.test,Carrier.read, *] <;> decide +kernel⟩

#print axioms delivery

theorem supplied : Supplies selected caller.ops := by
  intro s base pc m aligned line slot bound
  have address : X (s.r 5) = s.r 5 := Nat.mod_eq_of_lt (by omega)
  have next : X (s.r 5+8) = s.r 5+8 := Nat.mod_eq_of_lt (by omega)
  have cellAligned : s.r 5%4 = 0 := by omega
  have basePtr : X (s.r 2) = s.r 2 := Nat.mod_eq_of_lt line
  have role : writer = mainEntry := by rfl
  simp [Link.enter,lead,List.takeWhile,caller,localOp,Link.segment,localStep,guard,aligned,
    Cpu.set,State.set]
  refine ⟨fun _ _ h => ⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,h.2.2.2.2.2⟩,?_⟩
  intro u
  refine ⟨by rfl,?_⟩
  intro mem y published
  change mem (s.r 5) = some (W y) at published
  simp [Link.resume,lead,List.takeWhile,List.dropWhile,Link.after,localOp,Link.segment,localStep,
    Cpu.back,Cpu.set,State.set,guard,LinkedEntry.frame,mainEntry,Frame.bank,
    *]
  simp [Carrier.read,selected,W,X, *]

end Projection

def handoff : Handoff := ⟨selected,delivery,rfl,supplied⟩

#print axioms supplied
end Trail.Feed.Charge
