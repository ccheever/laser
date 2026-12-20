-- @ref LLP 0049.017.014#one-memory-at-validation
import Report
import Peer

namespace Unified
open Route Lap Rows Regions PacketView

-- The input to the first visit is exactly the output of validation.
-- All succeeding visits consume their predecessor's actual memory.
def Start (g : Chain.Program) (q : Regs) (mem : Memory) :=
  Stack.visit g.update 0 1 [1] q mem = some (Stack.openFrame g.update q mem)

def Restored (q : Regs) (x : Stack.End) :=
  x.r 0 = 0 ∧ x.r 31 = q 31 ∧ x.r 41 = q 41 ∧ x.r 40 = q 40 ∧
  x.log = [.read (Stack.down (q 31)+8),.read (Stack.down (q 31)),.write (q 31+8+0) 0]

def Done (p : Mapped.Images) (r q : Regs) (m mem : Memory) :=
  let g := Mapped.program p
  let saved := Stack.spill q mem
  ∃ t body pc x y,
    Start g q mem ∧
    Flow.Path g.update g.setup g.tail (Stack.pushed q) saved t body pc ∧
    Peer.Compared p.peer q saved body ∧
    Stack.visit g.update pc 4 [] t body = some x ∧
    x.stop = .back (BitVec.ofNat 64 (g.caller.pc 32)) ∧
    Restored q x ∧
    Stack.visit g.caller 32 2 [15,34] x.r x.mem = some y ∧ y.stop = .atPC (g.caller.pc 34) ∧
    Report.Send g.caller r y 0 (fun z => Updated r m z ∧ Keys r m z)

theorem success {p : Mapped.Images} {r : Regs} {m} {q : Regs} {mem}
    (strict : Peer.Checked p) (layout : Layout r) (valid : ¬low (r 1) < low (r 2))
    (ok : Slot.Transport (Chain.entry (Mapped.program p) r) (Chain.stack r m) q)
    (localMem : Writes.Outside (stack r).has (Chain.stack r m) mem)
    (old : LocalStep.Shared (Mapped.program p) r q (Chain.stack r m) mem) :
    Done p r q m mem := by
  obtain ⟨enter,saved,t,final,pc,full,path,peer,spill,closed,_,exit⟩ := old
  have ready : join r (Chain.stack r m) mem = mem := localMem.install
  rw [ready] at enter saved
  rw [←saved] at path peer
  obtain ⟨x,y,u,z,pop,link,resume,report,store,arrive,access,restore,
    back,a,b,c,d,e,f,h,i,state,result,same⟩ := exit
  obtain ⟨returned,_,visit,_,zero,sp,hi,lo,accesses,_⟩ := closed
  rw [spill,pop] at visit
  cases Option.some.inj visit
  have initial : Same r m (Chain.stack r m) :=
    fun _ inside => (Stores.setup layout.frame m).separate layout.localData inside
  have counts : Scatter.Result (Scatter.projectTargets q (Chain.stack r m)) 0
      (low (q 1)).toNat (Chain.stack r m) final := full.2.2
  exact ⟨t,_,pc,x,y,enter,path,Peer.compare strict peer,pop,link,
    ⟨zero,sp,hi,lo,accesses⟩,resume,report,u,z,
    store,arrive,access,restore,⟨back,a,b,c,d,e,f,h,i,result⟩,state,
    update layout valid initial ok.split counts same,stable layout valid initial ok counts same⟩

def Pending (g : Chain.Program) (r q : Regs) (m mem : Memory) :=
  Chain.Narrow r m ∧ Start g q mem ∧
  Flow.Open g.update (Stack.pushed q) (Stack.spill q mem)

theorem pending {p : Mapped.Images} (bound : Mapped.Bound p) {r : Regs} {m} {q : Regs} {out}
    (layout : Layout r) (valid : ¬low (r 1) < low (r 2))
    (sp : q 31 = Wrapper.base r)
    (safe : Writes.Outside (stack r).has (Chain.stack r m) out)
    (narrow : Chain.Narrow r (Chain.stack r m))
    (openPath : Flow.Open p.updater (Stack.pushed q) (Chain.stack r m)) :
    Pending (Mapped.program p) r q m out := by
  refine ⟨PacketView.range (callerKeys layout valid m) narrow,bound.run.inner.push _ _,openPath.1,?_⟩
  let layer := LocalStep.privateCells r (Stack.spill q out)
  have eq : layer.apply (Chain.stack r m) = Stack.spill q out := by
    rw [LocalStep.combine,←(LocalStep.onStack layout sp out (Chain.stack r m)).1]
    rw [show join r (Chain.stack r m) out = out from safe.install]
  have next := LocalStep.dispatchStep p.updater openPath.2 layer (by intro _ h;cases h)
  change Choice.dispatch _ _ (layer.apply (Chain.stack r m)) =
    Groups.jump p.updater 22 _ (layer.apply (Chain.stack r m)) at next
  rw [eq] at next
  exact next

def Accepted (p : Mapped.Images) (r : Regs) (m : Memory) (v : Nat → Lanes.Values) :=
  let g := Mapped.program p
  let start := Chain.stack r m
  ∃ t q out,
    Producer.Accepted g.site (Chain.entry g r) start v t ∧ Producer.All r m ∧
    Slot.Delivered g.port (Chain.entry g r) t q (Wrapper.base r) start out ∧
    Stamp.Installed p r m out ∧ Writes.Outside (stack r).has m out.stack ∧
    Slot.Transport (Chain.entry g r) start q ∧
    (Pending g r q m out.stack ∨ (¬Chain.Narrow r m ∧ Done p r q m out.stack))

def Rejected (p : Mapped.Images) (r : Regs) (m : Memory) (v : Nat → Lanes.Values) :=
  let g := Mapped.program p
  ∃ t k, Producer.Rejected g.site (Chain.entry g r) (Chain.stack r m) v t k ∧
    Producer.Bad r m (Producer.code k t) ∧
    Report.Failure p r m t (g.failure k) (Producer.code k t)

def Outcome (p : Mapped.Images) (r : Regs) (m : Memory) (v : Nat → Lanes.Values) :=
  let g := Mapped.program p
  Wrapper.Fits r ∧
  Denial.Footprint (Wrapper.base r) (Wrapper.writes (Wrapper.base r)) ∧
  Stack.visit g.caller 0 5 [5] r m = some (Wrapper.prologue g.caller r m) ∧
  Chain.invoke g (Wrapper.body r) = some (Chain.entry g r,Wrapper.writes (Wrapper.base r)) ∧
  Writes.Outside (stack r).has m (Chain.stack r m) ∧
  if low (r 1) < low (r 2) then
    g.site.enter (Chain.entry g r) (Chain.stack r m) =
      Batch.exit g.site.splitPC (Producer.split (Chain.entry g r)) (Chain.stack r m) ∧
    Report.Failure p r m (Producer.split (Chain.entry g r)) g.width 0x100000000
  else Rejected p r m v ∨ Accepted p r m v

theorem replay {p : Mapped.Images} (bound : Mapped.Bound p) (check : Report.Checked p.caller)
    (strict : Peer.Checked p) (stamp : Stamp.Checked p)
    (r : Regs) (m : Memory) (v : Nat → Lanes.Values) (layout : Layout r) :
    Outcome p r m v := by
  let start := Chain.stack r m
  have before := Stores.setup layout.frame m
  obtain ⟨fits,room,first,enter,_,_,outcome⟩ :=
    Mapped.replay bound r start m v layout.frame layout.data
  refine ⟨fits,room,first,enter,before,?_⟩
  split
  next bad =>
    rw [ite_eq_left bad] at outcome
    exact ⟨outcome.1,Report.failed stamp bound.run check layout (Stores.writer p.validator 2 4)
      (by decide) outcome.2⟩
  next valid =>
    have same := callerKeys layout valid m
    rcases LocalStep.client bound r start m v layout valid with
      ⟨t,k,miss,bad,error⟩|⟨t,q,out,hit,sent,ok,rest⟩
    · exact .inl ⟨t,k,miss,invalid same bad,Report.failed stamp bound.run check layout
        (Stores.reject p k) (Denial.nonzero bad) error⟩
    have safe := Stores.accepted (p:=p) layout.frame sent
    refine .inr ⟨t,q,out,hit,authorized same (Producer.authorized hit),
      sent,Stamp.success stamp layout.frame sent,before.trans safe,ok,?_⟩
    have sp := sent.2.2.2.2.2.1
    rcases rest with ⟨narrow,path⟩|complete
    · exact .inl (pending bound layout valid sp safe narrow path)
    refine .inr ⟨?_,success strict layout valid ok safe complete⟩
    intro span
    have reverseKeys : Keys r start m := fun i h => (same i h).symm
    obtain ⟨_,_,_,_,_,full,_⟩ := complete
    exact Chain.exclusive (Chain.remaining bound.run ok (PacketView.range reverseKeys span)) full

-- A caller supplies properties of the original packet. No facts
-- about the validator's registers or chosen search path are needed.
theorem unique {r m x y} (a : Producer.Bad r m x) (b : Producer.Bad r m y) : x = y := by
  obtain ⟨i,_,before,miss,left⟩ := a
  obtain ⟨j,_,earlier,bad,right⟩ := b
  rcases Nat.lt_trichotomy i j with lt|eq|gt
  · exact False.elim (miss (by simpa using earlier i lt))
  · rw [left,right,eq]
  · exact False.elim (bad (by simpa using before j gt))

theorem impossible {r m x} (ok : Producer.All r m) (bad : Producer.Bad r m x) : False := by
  obtain ⟨i,h,before,miss,_⟩ := bad
  exact Producer.exclude ok ⟨i,h,before,miss⟩

theorem Outcome.rejects {p r m v word} (checked : Outcome p r m v)
    (valid : ¬low (r 1) < low (r 2)) (bad : Producer.Bad r m word) :
    let g := Mapped.program p
    ∃ t k, Producer.Rejected g.site (Chain.entry g r) (Chain.stack r m) v t k ∧
      Report.Failure p r m t (g.failure k) word := by
  have result := checked.2.2.2.2.2
  rw [ite_eq_right valid] at result
  rcases result with ⟨t,k,path,index,report⟩|⟨_,_,_,_,ok,_⟩
  · rw [unique bad index]
    exact ⟨t,k,path,report⟩
  · exact False.elim (impossible ok bad)

theorem Outcome.runs {p r m v} (checked : Outcome p r m v)
    (valid : ¬low (r 1) < low (r 2)) (ok : Producer.All r m) (covered : ¬Chain.Narrow r m) :
    let g := Mapped.program p
    ∃ t q out, Producer.Accepted g.site (Chain.entry g r) (Chain.stack r m) v t ∧
      Slot.Delivered g.port (Chain.entry g r) t q (Wrapper.base r) (Chain.stack r m) out ∧
      Stamp.Installed p r m out ∧ Done p r q m out.stack := by
  have result := checked.2.2.2.2.2
  rw [ite_eq_right valid] at result
  rcases result with ⟨_,_,_,bad,_⟩|⟨t,q,out,hit,_,sent,stamp,_,_,rest⟩
  · exact False.elim (impossible ok bad)
  rcases rest with stop|finish
  · exact False.elim (covered stop.1)
  exact ⟨t,q,out,hit,sent,stamp,finish.2⟩

end Unified
