-- @ref LLP 0049.017.014#grouped-updates
import Regions

namespace Chain
open Route Lap Rows Scatter

structure Program where
  caller : Image
  update : Image
  site : Producer.Site
  port : Slot.Interface
  failure : Producer.Reason → Denial.Writer
  width : Denial.Writer
  setup : Step
  tail : Step
  other : Step

def invoke (g : Program) (r : Regs) :=
  execute (g.caller.code 5 9) (Slot.begin (g.site.splitPC-8)
    (g.caller.pc 14)) 10 (g.caller.pc 5) {r := r} (none,[])

structure Checked (g : Program) : Prop where
  outer : Wrapper.Checked g.caller
  inner : Stack.Checked g.update g.caller
  first : ∀ r, invoke g r = some (Slot.entry r (g.caller.pc 14),Wrapper.writes (r 31))
  link : g.port.retPC = g.caller.pc 32
  destination : g.port.report = g.caller.pc 34
  checked : Producer.Checked g.site
  writer : ∀ k, Denial.Writes (g.failure k) (Producer.code k)
  short : Denial.Writes g.width (fun _ => 0x100000000)
  bridge : Slot.Equations g.port
  steps : Flow.Rules g.update g.setup g.tail
  other : ∀ r m, g.other r m = some (Lap.law r m)

-- The abstract O2 invocation starts at the loop body, after its
-- zeroing instruction. Nothing in K calls O2.
def Matches (other : Step) (k : Regs) (m final : Memory) :=
  ∀ o, Arguments k o →
    let s := change o 10 0
    Completed other s m (low (k 1)).toNat final ∧
    ∃ t, Returns other s m final t ∧ Preserves s t

theorem matchLoop {other : Step} (law : ∀ r m, other r m = some (Lap.law r m))
    {k m final} (ok : Rights k m)
    (result : Result (projectTargets k m) 0 (low (k 1)).toNat m final) :
    Matches other k m final := by
  intro o args
  let s := change o 10 0
  have orig := right args ok
  have initial : Rights s m := ⟨orig.keys,orig.bins,orig.split,orig.valid⟩
  have snap : Snapshot (projectTargets k m) s m := by
    intro i _
    change projectTargets o m i = _
    rw [projectTargets,projectTargets,args.base,args.dest]
  obtain ⟨out,path⟩ := Lap.finish law s m initial
  change Completed other s m ((low (o 1)).toNat-0) out at path
  rw [args.size,Nat.sub_zero] at path
  have e : out = final := unique (scalar law path initial snap) result
  subst out
  exact ⟨path,Lap.returns law path⟩

def entry (g : Program) (r : Regs) := Slot.entry (Wrapper.body r) (g.caller.pc 14)

def stack (r : Regs) (mem : Memory) :=
  Wrapper.initialized (Wrapper.base r) (Wrapper.frame r mem)

def Complete (g : Program) (r q : Regs) (m mem : Memory) :=
  ∃ t final pc, Flow.Full g.update g.setup g.tail (Stack.pushed q) m t final pc ∧
    Stack.Closed g.update g.caller q mem t pc ∧
    (Regions.Layout r → Regions.Return g.caller r final (Stack.after q mem) 0) ∧
    Result (projectTargets q m) 0 (low (q 1)).toNat m final ∧
    Scan.SameKeys q m final ∧ Matches g.other q m final

-- Phrase the remaining case in terms of the original packet.
def Narrow (r : Regs) (m : Memory) :=
  let n := (low (r 2)).toNat
  64 ≤ n ∧ ∃ lo hi, Envelope.Part (Envelope.data m (r 0)) 0 n lo hi ∧
    lo < hi ∧ low (hi-lo) ≤ 3

theorem narrow {g : Program} {r m q}
    (ok : Slot.Transport (entry g r) m q) (pending : Choice.Pending (Stack.pushed q)) :
    Narrow r m := by
  have size : low (q 1) = low (r 2) := ok.split.size.trans (Calls.low_low _)
  have start : q 0 = r 0 := ok.split.ptr
  change Choice.Pending q at pending
  obtain ⟨large,lt,span⟩ := pending
  have part := ((Choice.received ok).bounds large).1
  rw [size,start] at part
  rw [size] at large
  exact ⟨large,_,_,part,lt,(Slot.sub (Calls.low_low (q 5)).symm (Calls.low_low (q 4)).symm) ▸ span⟩

def Accepted (g : Program) (r : Regs) (m mem : Memory) (v : Nat → Lanes.Values) :=
  ∃ t q out,
    Producer.Accepted g.site (entry g r) m v t ∧
    Slot.Delivered g.port (entry g r) t q (Wrapper.base r) (stack r mem) out ∧
    Slot.Transport (entry g r) m q ∧
    Stack.visit g.update 0 1 [1] q out.stack = some (Stack.openFrame g.update q out.stack) ∧
    ((Narrow r m ∧ Flow.Open g.update (Stack.pushed q) m) ∨ Complete g r q m out.stack)

theorem complete {g : Program} (checked : Checked g) {r t q m mem out}
    (sent : Slot.Delivered g.port (entry g r) t q (Wrapper.base r) (stack r mem) out)
    (ok : Slot.Transport (entry g r) m q) :
    (Narrow r m ∧ Flow.Open g.update (Stack.pushed q) m) ∨ Complete g r q m out.stack := by
  obtain ⟨_,_,_,_,_,sp,slot,_,ret,lo,hi,written⟩ := sent
  rw [checked.link] at ret
  have input := Choice.received ok
  have entryOK : Choice.Input (Stack.pushed q) m :=
    ⟨⟨input.ok.keys,input.ok.bins,input.ok.split,input.ok.valid⟩,input.bounds⟩
  rcases Flow.check checked.steps checked.other entryOK with pending | ⟨u,final,pc,proof⟩
  · exact .inl ⟨narrow ok pending.1,pending⟩
  right
  have exit : pc = 11 ∨ pc = 100 := by cases proof.1 <;> decide
  have saved : Wrapper.Intact r out.stack := by
    rw [written]
    exact Wrapper.success (Wrapper.init (Wrapper.saved r mem)) lo hi
  have matchSlot : q 6 = q 31+8 := by rw [slot,sp]
  have result : Result (projectTargets q m) 0 (low (q 1)).toNat m final := proof.2.2
  exact ⟨u,final,pc,proof,Stack.closed checked.inner ret matchSlot proof.2.1 exit _,
    (fun layout => Regions.finish checked.outer layout (Wrapper.spill saved q sp) 0 final),result,
    (retain ok.rights result (Nat.le_refl _)).2.2,matchLoop checked.other ok.rights result⟩

end Chain

namespace Chain
open Route Lap Rows

def Error (g : Program) (r : Regs) (m mem : Memory) (t : Regs) (f : Denial.Writer) (word : Word) :=
  ∃ out, Denial.Delivered g.port f (entry g r) t (Wrapper.base r) (stack r mem) word out ∧
    (Regions.Layout r → Regions.Return g.caller r m out.stack word)

theorem error {g : Program} (checked : Checked g) {r m mem t f word}
    (reached : Denial.Reaches g.port f (entry g r) t (Wrapper.base r) (stack r mem) word) :
    Error g r m mem t f word := by
  obtain ⟨out,trace⟩ := reached
  refine ⟨out,trace,?_⟩
  intro layout
  apply Regions.finish checked.outer layout
  obtain ⟨_,_,_,_,_,_,stored⟩ := trace
  rw [stored]
  exact Wrapper.error (Wrapper.init (Wrapper.saved r mem)) _

def Rejected (g : Program) (r : Regs) (m mem : Memory) (v : Nat → Lanes.Values) :=
  ∃ t k, Producer.Rejected g.site (entry g r) m v t k ∧
    Producer.Bad (entry g r) m (Producer.code k t) ∧
    Error g r m mem t (g.failure k) (Producer.code k t)

def Outcome (g : Program) (r : Regs) (m mem : Memory) (v : Nat → Lanes.Values) :=
  let b := Wrapper.body r
  let x := entry g r
  Wrapper.Fits r ∧ Denial.Footprint (Wrapper.base r) (Wrapper.writes (Wrapper.base r)) ∧
  Stack.visit g.caller 0 5 [5] r mem = some (Wrapper.prologue g.caller r mem) ∧
  invoke g b = some (x,Wrapper.writes (Wrapper.base r)) ∧
  g.port.report = g.caller.pc 34 ∧ g.port.retPC = g.caller.pc 32 ∧
  if low (r 1) < low (r 2) then
    g.site.enter x m = Batch.exit g.site.splitPC (Producer.split x) m ∧
    Error g r m mem (Producer.split x) g.width 0x100000000
  else Rejected g r m mem v ∨ Accepted g r m mem v

-- A representable one-past pointer suffices even if the suffix is
-- empty. Alignment, live disjoint regions and the modeled execution
-- environment remain obligations outside the word model.
def Room (r : Regs) := (r 0).toNat + (low (r 1)).toNat*4 < 2^64

theorem extent {r : Regs} (room : Room r) (valid : ¬low (r 1) < low (r 2)) :
    Scan.Extent (Slot.view r) := by
  have diff : (low (r 1 - r 2)).toNat = (low (r 1)).toNat - (low (r 2)).toNat := by
    rw [Slot.sub (Calls.low_low (r 1)).symm (Calls.low_low (r 2)).symm]
    rw [Batch.low_nat,BitVec.toNat_sub_of_le (Nat.le_of_not_lt valid)]
    have cap : (low (r 1)).toNat < 4294967296 := by rw [Batch.low_nat]; omega
    omega
  unfold Scan.Extent
  change (r 0).toNat + (low (low (r 2))).toNat*4 < 2^64 ∧
    (r 0).toNat + (low (low (r 2))).toNat*4 + (low (low (r 1-r 2))).toNat*4 ≤ 2^64
  rw [Calls.low_low,Calls.low_low,diff]
  unfold Room at room
  rw [BitVec.lt_def] at valid
  omega

theorem replay {g : Program} (checked : Checked g) (r : Regs) (m mem : Memory)
    (v : Nat → Lanes.Values) (frame : Wrapper.Room r) (room : Room r) :
    Outcome g r m mem v := by
  have fits := Wrapper.enough frame
  refine ⟨fits,Denial.inside fits.1,checked.outer.start r mem,checked.first _,
    checked.destination,checked.link,?_⟩
  let x := entry g r
  have count : low (x 1) = low (r 1) := Calls.low_low _
  split
  next bad =>
    have e : low (x 1) < low (x 2) := by rw [count]; exact bad
    constructor
    · rw [checked.checked.cut,Producer.initial,ite_eq_left e]
    · exact error checked (Denial.stop checked.bridge checked.short _ _ _ _ rfl rfl rfl rfl (by decide))
  next valid =>
    have legal : ¬low (x 1) < low (x 2) := by rw [count];exact valid
    have packet : Room x := by unfold Room; rw [count];exact room
    have full := extent packet legal
    have keys : Lap.Fits (x 0) (low (x 2)) := by
      have c : (x 0).toNat + (low (low (x 2))).toNat*4 < 2^64 := full.1
      rw [Calls.low_low] at c
      exact Nat.le_of_lt c
    have ctx : Slot.Context x (Wrapper.base r) := Slot.context _ _
    rcases Producer.verify checked.checked x m keys legal v with ⟨t,hit|⟨k,miss,bad⟩⟩
    · obtain ⟨q,⟨out,sent⟩,ok⟩ := Slot.receive checked.bridge checked.checked hit ctx legal full (stack r mem)
      exact .inr ⟨t,q,out,hit,sent,ok,checked.inner.push _ _,complete checked sent ok⟩
    · exact .inl ⟨t,k,miss,bad,error checked (Denial.rejected checked.bridge checked.checked
        checked.writer ctx (stack r mem) miss bad)⟩

end Chain
