-- @ref LLP 0049.017.010.004#one-occurrence
import Cascade
import CallRoute
open ArmBlock ArmBlock.Link Laser.Portable

theorem consumes : usesSecond := by
  intro s f p h n x
  simp [atCall,after,localOp,caller,lead,List.takeWhile,List.dropWhile,Link.segment,
    localStep,guard,p,update,X,Cpu.set,State.set,h,n,W]

namespace Cascade
theorem feeds (worker : LinkedEntry) (slotLive : worker.frame.scalar 2 = false)
    (s : State) (slot : s.r 2=508) (free : s.result=none) : Feeds caller worker s id := by
  simp [Feeds,id,pc3,pc2,enter,lead,List.takeWhile,List.dropWhile,caller,localOp,second,after,third,
    start,Link.segment,localStep,guard,Cpu.set,State.set,free,slot,result]
  intro v x
  change worker.gpr.contains 2 = false at slotLive
  simp at slotLive
  simp [delivered,Frame.bank,LinkedEntry.frame,slotLive,
    mainEntry,Cpu.back,update,slot,X,W, Nat.mod_mod_of_dvd _ (by decide : 4294967296 ∣ 18446744073709551616)]

#print axioms feeds
end Cascade

theorem combined {worker : LinkedEntry} (layout : Cascade.Layout caller linkedEntries worker)
    (proof : Cascade.Second worker)
    (s : State) (ptr : s.r 2 = 508) (empty : s.result = none) (lr : ReturnLink s) :
    first = true ∧ usesSecond ∧ movesAgree = true ∧
    (∀ (b : Cpu) extra, run b.mem (Clamp.budget (W (b.regs.r 0)) + extra)
      (initial b.regs.r worker.source.params 0) worker.source.body = .value (Cascade.result b)) ∧
    ∃ t, Run caller linkedEntries 2032 Cascade.area (Cascade.start s) t ∧ t.mem = Cascade.expected s id :=
  ⟨by decide +kernel,consumes,mirrored.1,fun b extra => (Cascade.meaning proof.publicBody b extra).2,
   Cascade.observed layout proof s id (Cascade.feeds worker proof.pointer s ptr empty) lr⟩

#print axioms combined
