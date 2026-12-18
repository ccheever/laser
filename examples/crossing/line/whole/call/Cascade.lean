-- @ref LLP 0049.017.010.004#one-occurrence
import Continue
import Parity
namespace Cascade
open ArmBlock ArmBlock.Link Laser.Portable Two
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000

def area : Area := fun p => p = 508 ∨ p = 512 ∨ p = 516
def start (s : State) : Cpu := ⟨s,empty,2048,none⟩
def second := after caller.ops
def third := after second
def pc2 := returnPc caller.origin caller.ops
def pc3 := returnPc pc2 second

theorem room : Separated caller linkedEntries 2032 2048 area := by
  have high : ∀ a ∈ linkedEntries, 2048 ≤ a.origin := by
    intro a h
    simp only [linkedEntries,List.mem_cons,List.not_mem_nil,or_false] at h
    rcases h with rfl|rfl <;> decide +kernel
  refine ⟨by decide,by decide,.inl (by decide +kernel),fun a h => .inl (high a h),?_⟩
  intro p ok
  rcases ok with rfl|rfl|rfl <;>
    exact ⟨by decide,by decide,.inl (by decide),.inl (by decide +kernel),
      fun a h => .inl (Nat.le_trans (by decide) (high a h))⟩

def result (a : Cpu) := min (W (a.regs.r 0)) (W (a.regs.r 1))

theorem clampAt (a : Cpu) (p : Nat) (live : area p) (fit : p+4 ≤ 18446744073709551616)
    (slot : a.regs.r 2 = p) (free : a.regs.result = none) :
    ∃ v, Leaf area mainEntry a (a.back v (update a.mem p (result a))) ∧
      v.r 0 = 0 ∧ mainEntry.frame.kept a.regs v := by
  let e : Env := ⟨mainEntry.origin,empty,p⟩
  obtain ⟨_,_,_,v,path,ret,status,out,kept⟩ := Clamp.agreement e a.regs free slot fit
  exact ⟨v,Leaf.narrow (e:=e) rfl ⟨free,fun _ _ h => by contradiction⟩ live
    path ret out,status,kept⟩

def delivered (a : Cpu) (f : Frame) (v : State) (p x : Nat) :=
  a.back (f.bank a.regs v) (update a.mem p x)

-- The two publications vary independently, including when their
-- values would coincide in every reachable run of a specialization.
def Feeds (s : State) (read : Nat → Nat) :=
  ∃ a, enter 2032 caller.origin caller.ops (start s) = some a ∧
    a.sp%16=0 ∧ a.regs.r 30=pc2 ∧ a.regs.r 2=508 ∧ a.regs.result=none ∧
    a.mem=empty ∧ result a=result (start s) ∧
    ∀ v x, ∃ b, enter 2032 pc2 second (delivered a mainEntry.frame v 508 x) = some b ∧
      b.sp%16=0 ∧ b.regs.r 30=pc3 ∧ b.regs.r 2=512 ∧ b.regs.result=none ∧
      b.mem=update a.mem 508 x ∧ W (b.regs.r 0)=W x ∧ W (b.regs.r 1)=W (s.r 3) ∧
      ∀ u y, ∃ c, Link.segment 2032 (delivered b mainEntry.frame u 512 y) (lead third)=some c ∧
        c.sp=2048 ∧ c.saved=none ∧ c.regs.r 29=s.r 29 ∧ c.regs.r 30=s.r 30 ∧
        c.regs.r 1=516 ∧ c.regs.result=none ∧ c.mem=update b.mem 512 y ∧
        W (c.regs.r 0)=W (read y)

def answer (s : State) := min (result (start s)) (W (s.r 3))
def expected (s : State) (read : Nat → Nat) := update (update (update empty 508 (result (start s)))
  512 (answer s)) 516 (parity (read (answer s)))

-- Exact linked execution, all three observations and the final state.
theorem observed (s : State) (read : Nat → Nat) (flow : Feeds s read)
    (lr : ReturnLink s) :
    ∃ t, Run caller linkedEntries 2032 area (start s) t ∧ t.mem=expected s read := by
  obtain ⟨a,pre,al,link,ptr,clean,mem,val,k⟩ := flow
  obtain ⟨v,one,ok,keep⟩ := clampAt a 508 (.inl rfl) (by decide) ptr clean
  obtain ⟨b,mid,al2,link2,ptr2,clean2,mem2,x,y,h⟩ := k v (result a)
  unfold delivered at mid
  rw [keep.bank_eq] at mid
  have value : result b = answer s := by
    unfold result
    rw [x,y]
    have lo : result a < 4294967296 :=
      Nat.lt_of_le_of_lt (Nat.min_le_left _ _) (Nat.mod_lt _ (by decide))
    rw [show W (result a) = result a from Nat.mod_eq_of_lt lo,val]
    rfl
  obtain ⟨u,two,ok2,keep2⟩ := clampAt b 512 (.inr (.inl rfl)) (by decide) ptr2 clean2
  obtain ⟨c,post,top,released,fp,lr3,dst,ready,mem3,arg⟩ := h u (result b)
  unfold delivered at post
  rw [keep2.bank_eq] at post
  obtain ⟨t,last,zero,fp3,endLink,preserved,out⟩ := finish (area:=area) (.inr (.inr rfl)) c dst ready
  have stack : t.sp = c.sp ∧ t.saved = c.saved := by cases last <;> exact ⟨rfl,rfl⟩
  have live := endLink.trans lr3
  have path : Continues 2032 area linkedEntries caller.origin caller.ops (start s)
      (s.r 30) (fun r => r=t) := by
    refine nextCall (a:=mainEntry) (by unfold invokes; decide +kernel) (.head _)
      pre al one ⟨(keep.1 30 (by decide +kernel)).trans link,ok⟩
      (Link.stable (a:=mainEntry) (by decide +kernel) keep) ?_
    refine nextCall (a:=mainEntry) (by unfold invokes; decide +kernel) (.head _)
      mid al2 two ⟨(keep2.1 30 (by decide +kernel)).trans link2,ok2⟩
      (Link.stable (a:=mainEntry) (by decide +kernel) keep2) ?_
    exact lastCall (a:=peer0) (by unfold tails; decide +kernel) (List.Mem.tail _ (.head _))
      post (by rw [top]) last live preserved rfl
  obtain ⟨_,exec,stableRegs,rfl⟩ := path
  refine ⟨_,⟨callerWords,room,fun _ _ h => by contradiction,rfl,exec,stack.1.trans top,
    stack.2.trans released,fp3.trans fp,live,zero,lr,stableRegs⟩,?_⟩
  simp only [out,mem3,mem2,mem,expected,parity,arg,value,val]

#print axioms observed
end Cascade
