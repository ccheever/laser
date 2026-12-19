-- @ref LLP 0049.019.007#revised-experiment
import Parity
namespace Two
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192

def area : Area := fun p => p = 512 ∨ p = 516
def start (s : State) : Cpu := ⟨s,empty,2048,none⟩
def answer (s : State) := min (W (s.r 0)) (W (s.r 1))

theorem room : Separated caller linkedEntries 2032 2048 area := by
  have high : ∀ a ∈ linkedEntries, 2048 ≤ a.origin := by
    intro a h
    simp only [linkedEntries,List.mem_cons,List.not_mem_nil,or_false] at h
    rcases h with rfl|rfl <;> decide +kernel
  refine ⟨by decide,by decide,.inl (by decide +kernel),fun a h => .inl (high a h),?_⟩
  intro p ok
  rcases ok with rfl|rfl <;>
    exact ⟨by decide,by decide,.inl (by decide),.inl (by decide +kernel),
      fun a h => .inl (Nat.le_trans (by decide) (high a h))⟩

theorem supplied (s : State) (slot : s.r 2 = 512) (clean : s.result = none) :
      ∃ a, enter 2032 caller.origin caller.ops (start s) = some a ∧ a.sp%16 = 0 ∧
        a.mem = empty ∧ a.regs.r 30 = returnPc caller.origin caller.ops ∧
        a.regs.result = none ∧ a.regs.r 2 = 512 ∧ answer a.regs = answer s ∧
        ∀ (v : State) (m : Memory) (x : Nat), v.r 2 = 512 → m 512 = some x →
        ∃ b, Link.resume 2032 caller.ops (a.back v m) = some b ∧
          b.mem = m ∧ b.regs.r 0 = W x ∧ b.regs.r 1 = 516 ∧ b.regs.result = none ∧
          b.regs.r 29 = s.r 29 ∧ b.regs.r 30 = s.r 30 ∧ b.sp = 2048 ∧ b.saved = none := by
    simp [enter,lead,List.takeWhile,caller,localOp,start,Link.segment,localStep,guard,
      Cpu.set,State.set,clean,slot,answer]
    intro v m x addr read
    simp [Link.resume,lead,after,List.takeWhile,List.dropWhile,localOp,Cpu.back,Cpu.set,
      State.set,Link.segment,localStep,guard,addr,read,X]

theorem two (s : State) (lrOk : ReturnLink s) (slot : s.r 2 = 512) (clean : s.result = none) :
    ∃ t, Run caller linkedEntries 2032 area (start s) t ∧
      t.mem = update (update empty 512 (answer s)) 516 (parity (answer s)) ∧
      ∃ a u b, enter 2032 caller.origin caller.ops (start s) = some a ∧
        a.sp%16 = 0 ∧ Leaf area mainEntry a u [] ∧ u.regs.r 0 = 0 ∧
        u.regs.r 30 = returnPc caller.origin caller.ops ∧
        Link.resume 2032 caller.ops u = some b ∧ b.sp%16 = 0 ∧ Leaf area peer0 b t [] ∧
        b.mem 512 = some (answer s) ∧ b.regs.r 0 = W (answer s) ∧
        run b.mem 1 (initial b.regs.r peer0.source.params 0) peer0.source.body =
          .value (parity (answer s)) := by
  obtain ⟨a,pre,align,mem,link,init,ptr,ans,supplyArgs⟩ := supplied s slot clean
  let e : Env := ⟨mainEntry.origin,empty,512⟩
  obtain ⟨_,_,_,v,run,ret,status,result,keep⟩ := Clamp.agreement e a.regs init ptr (by decide)
  change v.result = some (answer a.regs) at result
  rw [ans] at result
  have first := Leaf.narrow (a:=mainEntry) (s:=a) (e:=e) (area:=area)
    rfl ⟨init,fun _ _ h => by contradiction⟩ (.inl rfl) run ret result
  rw [mem] at first
  have addr : v.r 2 = 512 := (keep.1 2 (by decide +kernel)).trans ptr
  have live := (keep.1 30 (by decide +kernel)).trans link
  obtain ⟨b,steps,data,arg,out,emptyResult,savedFp,savedLr,top,released⟩ :=
    supplyArgs v (update empty 512 (answer s)) (answer s) addr (by simp [update])
  obtain ⟨t,second,zero,fp,lr,last,mem⟩ := finish (area:=area) (.inr rfl) b out emptyResult
  have stack : t.sp = b.sp ∧ t.saved = b.saved := by cases second <;> exact ⟨rfl,rfl⟩
  refine ⟨t,⟨_,Link.pair (s:=start s) callerWords room (fun _ _ h => by contradiction) rfl lrOk
    (by unfold connects; decide +kernel) (.head _) (List.Mem.tail _ (.head _))
    pre align first live status
    (Link.stable (a:=mainEntry) (by decide +kernel) keep)
    steps (by rw [top]) second (stack.1.trans top) (stack.2.trans released)
    (fp.trans savedFp) (lr.trans savedLr) zero last⟩,?_,
    a,_,b,pre,align,first,status,live,steps,by rw [top],second,by simp [data,update],arg,?_⟩
  · simp [mem,data,arg,parity,W]
  · simp [portable,arg,parity,W]

#print axioms supplied
#print axioms portable
#print axioms two
end Two
