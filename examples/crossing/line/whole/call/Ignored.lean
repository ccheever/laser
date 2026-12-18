-- @ref LLP 0049.017.010.004#one-occurrence
import Cascade
import CallRoute
open ArmBlock ArmBlock.Link Laser.Portable Cascade

def input := (((sample.regs.set 0 5).set 1 9).set 2 508)

theorem ignored : first = true ∧ direct = true ∧ probe 6 = some 6 ∧ ¬ usesSecond ∧
    ∃ t, Run caller linkedEntries 2032 area (start input) t ∧
      t.mem 508 = some 5 ∧ t.mem 512 = some 5 ∧ t.mem 516 = some 0 ∧
      expected input id 516 = some 1 := by
  have flow : Feeds caller mainEntry input (fun _ => 6) := by
    simp [Feeds,pc3,pc2,enter,lead,List.takeWhile,List.dropWhile,caller,localOp,second,after,third,
      start,Link.segment,localStep,guard,Cpu.set,State.set,result,input,sample]
    intro v x
    simp [delivered,Frame.bank,LinkedEntry.frame,mainEntry,Cpu.back,update,X,W]
  obtain ⟨t,run,out⟩ := observed (worker:=mainEntry) (image:=caller)
    (entries:=linkedEntries) (by linked_layout) same
    input _ flow (by unfold ReturnLink; decide +kernel)
  refine ⟨by decide +kernel,by decide +kernel,by decide +kernel,
    misses (by decide +kernel),t,run,?_⟩
  rw [out]
  exact ⟨rfl,rfl,rfl,rfl⟩

#print axioms ignored
