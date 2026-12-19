-- @ref LLP 0049.017.010.004#one-occurrence
import Continue
import Parity
namespace Cascade
open ArmBlock ArmBlock.Link Laser.Portable Two
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000

def area : Area := fun p => p = 508 ∨ p = 512 ∨ p = 516
def start (s : State) : Cpu := ⟨s,empty,2048,none⟩
def second (c : Caller) := after c.ops
def third (c : Caller) := after (second c)
def pc2 (c : Caller) := returnPc c.origin c.ops
def pc3 (c : Caller) := returnPc (pc2 c) (second c)

theorem room : Separated caller linkedEntries 2032 2048 area := by
  have high : ∀ a ∈ linkedEntries, 2048 ≤ a.origin := by
    intro a h
    have check : linkedEntries.all (fun v => decide (2048 ≤ v.origin)) = true := by decide +kernel
    exact of_decide_eq_true (List.all_eq_true.mp check a h)
  refine ⟨by decide,by decide,.inl (by decide +kernel),fun a h => .inl (high a h),?_⟩
  intro p ok
  rcases ok with rfl|rfl|rfl <;>
    exact ⟨by decide,by decide,.inl (by decide),.inl (by decide +kernel),
      fun a h => .inl (Nat.le_trans (by decide) (high a h))⟩

def result (a : Cpu) := min (W (a.regs.r 0)) (W (a.regs.r 1))

-- @ref LLP 0050.001.008#what-would-count-as-evidence
-- A public result relation independent of any particular worker,
-- invocation, memory map or placement of the output.
def Computes (worker : LinkedEntry) :=
  ∀ (cells : Area) (b : Cpu) (p : Nat), cells p → p%4 = 0 →
    p+4 ≤ 18446744073709551616 → b.regs.r 2 = p → b.regs.result = none →
    ∃ v, Leaf cells worker b (b.back v (update b.mem p (result b))) [] ∧
      v.r 0 = 0 ∧ worker.frame.kept b.regs v

theorem reuse : Computes mainEntry := by
  intro cells a p live _ fit slot free
  let e : Env := ⟨mainEntry.origin,empty,p⟩
  obtain ⟨_,_,_,v,path,ret,status,out,kept⟩ := Clamp.agreement e a.regs free slot fit
  exact ⟨v,Leaf.narrow (e:=e) rfl ⟨free,fun _ _ h => by contradiction⟩ live
    path ret out,status,kept⟩

-- Names may differ. Pin the ABI and the actual program, including its
-- variable slots. Fuel refers only to this one portable computation.
def Public (a : LinkedEntry) :=
  a.source.params = primary.params ∧ a.source.wideResult = primary.wideResult ∧
    a.source.body = primary.body

theorem meaning {a : LinkedEntry} (law : Public a) (b : Cpu) (extra : Nat) :
    let source := fun n => run b.mem n (initial b.regs.r a.source.params 0) a.source.body
    source 0 = .limit ∧ source (Clamp.budget (W (b.regs.r 0)) + extra) = .value (result b) := by
  refine ⟨rfl,?_⟩
  rw [law.1,law.2.2]
  have h := Clamp.source ⟨mainEntry.origin,b.mem,0⟩ b.regs
  change run b.mem (Clamp.budget (W (b.regs.r 0))) (initial b.regs.r primary.params 0)
    primary.body = .value (result b) at h
  exact (stable (by rw [h]; rfl) extra).trans h

structure Second (worker : LinkedEntry) : Prop where
  publicBody : Public worker
  allowed : permitted worker = true
  link : worker.frame.scalar 30 = false
  pointer : worker.frame.scalar 2 = false
  computes : Computes worker

theorem same : Second mainEntry :=
  ⟨⟨rfl,rfl,rfl⟩,by decide +kernel,by decide +kernel,by decide +kernel,reuse⟩

structure Layout (c : Caller) (entries : List LinkedEntry) (worker : LinkedEntry) : Prop where
  checked : c.checked entries = true
  apart : Separated c entries 2032 2048 area
  initial : mainEntry ∈ entries
  middle : worker ∈ entries
  last : peer0 ∈ entries
  firstCall : invokes c.ops mainEntry
  secondCall : invokes (second c) worker
  tail : tails (third c) peer0

macro "linked_layout" : tactic => `(tactic|
  exact ⟨callerWords,room,by simp [linkedEntries],by simp [linkedEntries],by simp [linkedEntries],
    by unfold invokes; decide +kernel,by unfold invokes; decide +kernel,
    by unfold tails; decide +kernel⟩)

def delivered (a : Cpu) (f : Frame) (v : State) (p x : Nat) :=
  a.back (f.bank a.regs v) (update a.mem p x)

-- The two publications vary independently, including when their
-- values would coincide in every reachable run of a specialization.
def Feeds (c : Caller) (worker : LinkedEntry) (s : State) (read : Nat → Nat) :=
  ∃ a, enter 2032 c.origin c.ops (start s) = some a ∧
    a.sp%16=0 ∧ a.regs.r 30=pc2 c ∧ a.regs.r 2=508 ∧ a.regs.result=none ∧
    a.mem=empty ∧ result a=result (start s) ∧
    ∀ v x, ∃ b, enter 2032 (pc2 c) (second c) (delivered a mainEntry.frame v 508 x) = some b ∧
      b.sp%16=0 ∧ b.regs.r 30=pc3 c ∧ b.regs.r 2=512 ∧ b.regs.result=none ∧
      b.mem=update a.mem 508 x ∧ W (b.regs.r 0)=W x ∧ W (b.regs.r 1)=W (s.r 3) ∧
      ∀ u y, ∃ t, Link.segment 2032 (delivered b worker.frame u 512 y) (lead (third c))=some t ∧
        t.sp=2048 ∧ t.saved=none ∧ t.regs.r 29=s.r 29 ∧ t.regs.r 30=s.r 30 ∧
        t.regs.r 1=516 ∧ t.regs.result=none ∧ t.mem=update b.mem 512 y ∧
        W (t.regs.r 0)=W (read y)

def answer (s : State) := min (result (start s)) (W (s.r 3))
def expected (s : State) (read : Nat → Nat) := update (update (update empty 508 (result (start s)))
  512 (answer s)) 516 (parity (read (answer s)))

-- Exact linked execution, all three observations and the final state.
theorem observed {worker : LinkedEntry} {image : Caller} {entries : List LinkedEntry}
    (layout : Layout image entries worker) (proof : Second worker)
    (s : State) (read : Nat → Nat) (flow : Feeds image worker s read)
    (lr : ReturnLink s) :
    ∃ t, Run image entries 2032 area (start s) t ∧ t.mem=expected s read := by
  obtain ⟨a,pre,al,link,ptr,clean,mem,val,k⟩ := flow
  obtain ⟨v,one,ok,keep⟩ := reuse area a 508 (.inl rfl) (by decide) (by decide) ptr clean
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
  obtain ⟨u,two,ok2,keep2⟩ := proof.computes area b 512 (.inr (.inl rfl)) (by decide) (by decide) ptr2 clean2
  obtain ⟨c,post,top,released,fp,lr3,dst,ready,mem3,arg⟩ := h u (result b)
  unfold delivered at post
  rw [keep2.bank_eq] at post
  obtain ⟨t,last,zero,fp3,endLink,preserved,out⟩ := finish (area:=area) (.inr (.inr rfl)) c dst ready
  have stack : t.sp = c.sp ∧ t.saved = c.saved := by cases last <;> exact ⟨rfl,rfl⟩
  have live := endLink.trans lr3
  have path : Continues 2032 area entries image.origin image.ops (start s)
      (s.r 30) (fun r => r=t) := by
    refine nextCall layout.firstCall layout.initial
      pre al one ⟨(keep.1 30 (by decide +kernel)).trans link,ok⟩
      (Link.stable (a:=mainEntry) (by decide +kernel) keep) ?_
    refine nextCall layout.secondCall layout.middle mid al2 two
      ⟨(keep2.1 30 proof.link).trans link2,ok2⟩ (Link.stable proof.allowed keep2) ?_
    exact lastCall layout.tail layout.last
      post (by rw [top]) last live preserved rfl
  obtain ⟨_,log,exec,stableRegs,rfl⟩ := path
  refine ⟨_,⟨log,layout.checked,layout.apart,fun _ _ h => by contradiction,rfl,exec,stack.1.trans top,
    stack.2.trans released,fp3.trans fp,live,zero,lr,stableRegs⟩,?_⟩
  simp only [out,mem3,mem2,mem,expected,parity,arg,value,val]

#print axioms observed
end Cascade
