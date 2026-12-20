-- @ref LLP 0049.017.014#one-memory-at-validation
import PacketView
import Stamp

namespace Report
open Route Lap Rows Regions

-- The caller first observes the private procedure's status. On
-- status zero and a nonzero error it must reload both error halves,
-- bypass the updater and arrive at its public result store.
def reload (p : Image) (r : Regs) (m : Memory) :=
  Stack.visit p 14 8 [15,22,34] r m

def Checked (p : Image) :=
  ∀ r m, low (r 0) = 0 → Slot.load64 m (r 31+16) ≠ 0 →
    reload p r m = some ⟨change r 8 (Slot.load64 m (r 31+16)),
      .atPC (p.pc 34),m,[.read (r 31+16)]⟩

def Final (r : Regs) (word : Word) (z : Stack.End) :=
  z.stop = .back (r 30) ∧ z.r 0 = 0 ∧ z.r 19 = r 19 ∧ z.r 20 = r 20 ∧
  z.r 21 = r 21 ∧ z.r 22 = r 22 ∧ z.r 29 = r 29 ∧ z.r 30 = r 30 ∧ z.r 31 = r 31 ∧
  Slot.load64 z.mem (r 3) = word

def Send (p : Image) (r : Regs) (y : Stack.End) (word : Word) (post : Memory → Prop) :=
  ∃ u z, Stack.visit p 34 2 [36] y.r y.mem = some u ∧
    u.stop = .atPC (p.pc 36) ∧ u.log = [.write (r 3) word] ∧
    Stack.visit p 36 5 [] u.r u.mem = some z ∧ Final r word z ∧
    z.mem = Slot.put64 y.mem (r 3) word ∧ post z.mem

def Failure (p : Mapped.Images) (r : Regs) (m : Memory)
    (t : Regs) (f : Denial.Writer) (word : Word) :=
  let g := Mapped.program p
  let start := Chain.stack r m
  ∃ out y,
    Denial.Delivered g.port f (Chain.entry g r) t (Wrapper.base r) start word out ∧
    Stamp.Installed p r m out ∧ Writes.Outside (stack r).has m out.stack ∧
    reload g.caller out.r out.stack = some y ∧ y.stop = .atPC (g.caller.pc 34) ∧
    y.log = [.read (Wrapper.base r+16)] ∧ y.mem = out.stack ∧
    Send g.caller r y word (PacketView.Same r m)

theorem failed {p r m t f word} (stamp : Stamp.Checked p)
    (rules : Chain.Checked (Mapped.program p)) (check : Checked p.caller)
    (layout : Layout r) (writes : Stores.Logged f) (nonzero : word ≠ 0)
    (prior : Chain.Error (Mapped.program p) r (Chain.stack r m) m t f word) :
    Failure p r m t f word := by
  obtain ⟨out,sent,returned⟩ := prior
  have trace := sent
  obtain ⟨run,_,sp,log,stored,inspect,_⟩ := trace
  have safe := Stores.slot (f:=f) (t:=t) layout.frame writes run log
  have before := Stores.setup layout.frame m
  have status : low (out.r 0) = 0 := by
    rw [rules.bridge.reload] at inspect
    split at inspect
    · assumption
    · have h := (Prod.mk.inj (Option.some.inj inspect)).2
      cases h
  have err : Slot.load64 out.stack (out.r 31+16) = word := by rw [sp,stored]
  have bad : Slot.load64 out.stack (out.r 31+16) ≠ 0 := fun h => nonzero (err.symm.trans h)
  have dest : out.r 19 = r 3 := by
    rw [rules.bridge.reload,ite_eq_left status,ite_eq_right bad] at inspect
    exact (Slot.Decision.stop.inj (Prod.mk.inj (Option.some.inj inspect)).1).2.2.1
  have resumed := check out.r out.stack status bad
  rw [err,sp] at resumed
  let y : Stack.End :=
    ⟨change out.r 8 word,.atPC (p.caller.pc 34),out.stack,[.read (Wrapper.base r+16)]⟩
  have bridge : join r (Chain.stack r m) out.stack = out.stack := safe.install
  obtain ⟨u,z,store,pc,access,restore,h,a,b,c,d,e,i,j,k,state,result,packet⟩ :=
    returned layout y.r rfl dest sp
  rw [bridge] at store state
  exact ⟨out,y,sent,Stamp.rejection stamp layout.frame sent,before.trans safe,resumed,rfl,rfl,rfl,u,z,
    store,pc,access,restore,⟨h,a,b,c,d,e,i,j,k,result⟩,state,
    fun addr inside => (packet addr inside).trans (before.separate layout.localData inside)⟩

end Report
