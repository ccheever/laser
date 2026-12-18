-- @ref LLP 0050.001.008#what-would-count-as-evidence
import Use
import Provider
open ArmBlock ArmBlock.Link Laser.Portable Cascade

theorem sourceBinding : Public peer1 := ⟨rfl,rfl,rfl⟩
theorem livePointer : peer1.frame.scalar 2 = false := by decide +kernel
theorem demand : viaTo peer1 = true := by decide +kernel

theorem selected (s : State) (p : s.r 2 = 508) (free : s.result = none) (lr : ReturnLink s) :
    viaTo peer1 = true ∧ direct = false ∧ via = false ∧ usesSecond ∧
    (∀ (b : Cpu) extra, run b.mem (Clamp.budget (W (b.regs.r 0)) + extra)
      (initial b.regs.r peer1.source.params 0) peer1.source.body = .value (result b)) ∧
    ∃ t, Run caller linkedEntries 2032 area (start s) t ∧ t.mem = expected s id := by
  have proof : Second peer1 := ⟨sourceBinding,by decide +kernel,by decide +kernel,livePointer,provider⟩
  obtain ⟨_,used,_,meaning,path⟩ := combined (by linked_layout) proof s p free lr
  exact ⟨demand,by decide +kernel,by decide +kernel,used,meaning,path⟩

#print axioms selected
