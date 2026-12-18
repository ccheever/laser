-- @ref LLP 0049.017.010.004#one-occurrence
import Cascade
import Route
open ArmBlock ArmBlock.Link Laser.Portable

theorem consumes : usesSecond := by
  intro s f p h n x
  simp [atCall,after,localOp,caller,lead,List.takeWhile,List.dropWhile,Link.segment,
    localStep,guard,p,update,X,Cpu.set,State.set,h,n,W]

namespace Cascade
theorem feeds (s : State) (slot : s.r 2=508) (free : s.result=none) : Feeds s id := by
  simp [Feeds,id,pc3,pc2,enter,lead,List.takeWhile,List.dropWhile,caller,localOp,second,after,third,
    start,Link.segment,localStep,guard,Cpu.set,State.set,free,slot,result]
  intro v x
  simp [delivered,Frame.bank,LinkedEntry.frame,
    mainEntry,Cpu.back,update,slot,X,W, Nat.mod_mod_of_dvd _ (by decide : 4294967296 ∣ 18446744073709551616)]

#print axioms feeds
end Cascade

theorem combined (s : State) (ptr : s.r 2 = 508) (empty : s.result = none) (lr : ReturnLink s) :
    first = true ∧ (direct = true ∨ via = true) ∧ usesSecond ∧ movesAgree = true ∧
    ∃ t, Run caller linkedEntries 2032 Cascade.area (Cascade.start s) t ∧ t.mem = Cascade.expected s id :=
  ⟨by decide +kernel,by decide +kernel,consumes,mirrored.1,
   Cascade.observed s id (Cascade.feeds s ptr empty) lr⟩

#print axioms combined
