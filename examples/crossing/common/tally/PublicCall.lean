-- @ref LLP 0049.017.014#chunk-contracts
import Direct
import Framed
import Unified

namespace PublicCall
open Route Pause Lap Rows Walking Regions PacketView

-- A call drops unavailable flags. Both callees can change every
-- register. The individual proofs recover the preserved registers.
def machine (a : Image) (ticks : Regs → Nat) : Direct.Body Log := fun s l => do
  let .done t link m ← (mark a 0 s l).run (code a) Framed.full (ticks s.r) | none
  return ({r := t},link,m)

def table (p : Mapped.Images) (validate : Direct.Body Log) : Direct.Table Log :=
  fun dest =>
    if dest = ↑p.validator.base then some validate
    else if dest = ↑p.updater.base then some (machine p.updater Framed.budget)
    else none

def run (a : Image) (f : Direct.Table Log) (i : Nat) (s : State) (l : Log) :=
  (mark a i s l).run (code a) (Direct.install Framed.full f)

def probe (a : Image) (f : Direct.Table Log) (i : Nat) (s : State) (l : Log)
    (cuts : List Nat) (budget : Nat) :=
  (mark a i s l).run (code a) (before (Direct.install Framed.full f) (cuts.map a.pc)) (budget+1)

def pre (r : Regs) : State :=
  let u := Wrapper.body r
  let t := change (change (change (change u 19 (u 3)) 21 (u 2)) 22 (u 1)) 20 (u 0)
  {r := change (change t 1 (low (u 1))) 3 (u 31+16)}

def start (r : Regs) (l : Log) :=
  let sp := Wrapper.base r
  let pair := fun m a x y => Framed.save (Framed.save m a x) (a+8) y
  let s := pair l (sp+32) (r 22) (r 21)
  let t := pair s (sp+48) (r 20) (r 19)
  let u := pair t (sp+64) (r 29) (r 30)
  Framed.save (pair u (sp+16) 0 0) (sp+8) 0

def parameters (r : Regs) (m : Memory) : State :=
  let sp := r 31
  let x := change (change r 8 (Slot.load64 m (sp+16))) 3 (low (r 22-r 21))
  let y := change (change x 4 (low (m (sp+24)))) 5 (low (m (sp+24+4)))
  let z := change (change y 1 (low (r 21))) 2 (r 20 + low (r 21)*4)
  {r := change (change z 6 (sp+8)) 0 (r 20)
   flags := some (low (r 22),low (r 21)),wordFlags := true}

def loadArgs (r : Regs) (l : Log) :=
  Framed.read (Framed.read l (r 31+16)) (r 31+24)

def route (a : Image) (r : Regs) (l : Log) :=
  let w := Slot.load64 l.mem (r 31+16)
  let u := Framed.read l (r 31+16)
  if (low (r 0) == 0) != false then
    if (w == 0) != true then some (mark a 34 {r := change r 8 w} u)
    else if low (r 22) < low (r 21) then
      some (mark a 34 {r := change (change (change r 8 w) 3 (low (r 22-r 21))) 8 0x100000000
                       flags := some (low (r 22),low (r 21)),wordFlags := true} u)
    else some (mark a 31 (parameters r l.mem) (loadArgs r l))
  else some (mark a 15 {r := r} l)

def result (a : Image) (r : Regs) (l : Log) :=
  if (low (r 0) == 0) != true then some (mark a 15 {r := r} l)
  else some (mark a 34 {r := change r 8 (Slot.load64 l.mem (r 31+8))} (Framed.read l (r 31+8)))

def report (r : Regs) (l : Log) :=
  let written := Framed.save l (r 19+0) (r 8)
  let pair := fun m a => Framed.read (Framed.read m a) (a+8)
  let u := pair written (r 31+64)
  let t := pair u (r 31+48)
  let final := pair t (r 31+32)
  let out := Wrapper.restore (change r 0 0) written.mem
  Outcome.done out (out 30) final

structure Sites (p : Mapped.Images) : Prop where
  distinct : p.updater.base ≠ p.validator.base
  validator : Direct.Site (code p.caller) Framed.full (p.caller.pc 13) p.validator.base
  updater : Direct.Site (code p.caller) Framed.full (p.caller.pc 31) p.updater.base
  stack : ∀ f r l, probe p.caller f 0 {r := r} l [13] 13 =
    some (mark p.caller 13 (pre r) (start r l))
  reload : ∀ f r l, probe p.caller f 14 {r := r} l [15,31,34] 10 = route p.caller r l
  resume : ∀ f r l, probe p.caller f 32 {r := r} l [15,34] 2 = result p.caller r l
  ret : ∀ f r l n, run p.caller f 34 {r := r} l (n+7) = some (report r l)

variable {p : Mapped.Images} {v : Direct.Body Log} {r q t : Regs} {l : Log}
  {m : Memory} {out : Slot.Output}

def executeAll (p : Mapped.Images) (v : Direct.Body Log) (r : Regs) (l : Log) :=
  run p.caller (table p v) 0 {r := r} l

-- Keep the validator interface explicit. A caller may use the actual
-- machine body here, or supply its modeled reply as a separate premise.
def Responds (p : Mapped.Images) (v : Direct.Body Log) (r : Regs)
    (l : Log) (out : Slot.Output) (events : List Event) :=
  v {r := Chain.entry (Mapped.program p) r} (start r l) =
    some ({r := out.r},out.link,⟨out.stack,events ++ (start r l).events⟩)

theorem head {events} {post : Option Outcome → Prop} {rest : Nat}
    (f : Direct.Table Log) (found : f p.validator.base = some v)
    (h : Sites p) (reply : Responds p v r l out events)
    (back : out.link = BitVec.ofNat 64 (p.caller.pc 14))
    (finish : ∀ n, post (run p.caller f 14 {r := out.r}
      ⟨out.stack,events ++ (start r l).events⟩ (n+rest))) :
    ∀ n, post (run p.caller f 0 {r:=r} l (n+(13+(1+rest)))) := by
  unfold Responds at reply
  rw [back] at reply
  have edge := Direct.invoke (s:=pre r) (l:=start r l) (t:={r:=out.r})
    (m:=⟨out.stack,events ++ (start r l).events⟩) h.validator found reply
  refine link (fuel:=13) (rest:=1+rest) (post:=post) (h.stack f r l) ?_
  intro n
  rw [show n+(1+rest)=n+rest+1 by omega]
  exact (congrArg post (edge.2 (n+rest))).mpr (finish n)

def stepIn (a : Image) (r : Regs) (l : Log) :=
  (parameters r l.mem).set 30 (Direct.link (a.pc 31))

theorem call {b : Regs} {post : Option Outcome → Prop} {rest : Nat} {z : Log}
    (h : Sites p)
    (ran : (mark p.updater 0 (stepIn p.caller r l) (loadArgs r l)).run
      (code p.updater) Framed.full (Framed.budget (stepIn p.caller r l).r) =
        some (.done b (Direct.link (p.caller.pc 31)) z))
    (finish : ∀ n, post (run p.caller (table p v) 32 {r := b} z (n+rest))) :
    ∀ n, post (run p.caller (table p v) 31 (parameters r l.mem) (loadArgs r l)
      (n+(1+rest))) := by
  have found : table p v p.updater.base = some (machine p.updater Framed.budget) := by
    rw [table,ite_eq_right (fun eq => h.distinct (Int.ofNat_inj.mp eq)),ite_eq_left rfl]
  have got : machine p.updater Framed.budget (stepIn p.caller r l) (loadArgs r l) =
      some ({r:=b},Direct.link (p.caller.pc 31),z) := by unfold machine;rw [ran];rfl
  have edge := Direct.invoke (s:=parameters r l.mem) (l:=loadArgs r l) h.updater found got
  intro n
  rw [show n+(1+rest)=n+rest+1 by omega]
  exact (congrArg post (edge.2 (n+rest))).mpr (finish n)

-- Lift a known pair of extrema through validated, disjoint writes.
theorem movePart {m' : Memory} {lo hi}
    (keys : Keys r m m')
    (part : Envelope.Part (Envelope.data m (r 0)) 0 (low (r 2)).toNat lo hi) :
    Envelope.Part (Envelope.data m' (r 0)) 0 (low (r 2)).toNat lo hi := by
  obtain ⟨j,hj,bot⟩ := part.bottom
  obtain ⟨k,hk,top⟩ := part.top
  refine ⟨?_,⟨j,hj,?_⟩,⟨k,hk,?_⟩⟩
  · intro i h
    simpa only [Nat.zero_add,keys i h] using part.between i h
  · simpa only [Nat.zero_add,keys j hj] using bot
  · simpa only [Nat.zero_add,keys k hk] using top

theorem delivered {g : Chain.Program} {mem : Memory}
    (layout : Layout r) (valid : ¬low (r 1) < low (r 2))
    (h : Slot.Transport (Chain.entry g r) m q)
    (safe : Writes.Outside (stack r).has m mem) :
    Slot.Transport (Chain.entry g r) mem q := by
  have untouched : Same r m mem := fun _ ins => safe.separate layout.localData ins
  have keep := keys layout valid untouched
  refine ⟨h.split,?_,?_⟩
  · have off := LocalStep.fits layout valid h mem
    have ok := Framed.inside (l:=⟨m,[]⟩) off h.rights
    change Rights q ((LocalStep.privateCells r mem).apply m) at ok
    rw [LocalStep.combine,show Regions.join r m mem = mem from safe.install] at ok
    exact ok
  intro large
  obtain ⟨part,limit⟩ := h.extrema large
  exact ⟨movePart keep part,limit⟩

-- A property of the original packet, independent of the validator's
-- chosen registers or the update's branch destinations.
def Ordinary (r : Regs) (m : Memory) :=
  64 ≤ (low (r 2)).toNat → ∀ lo hi,
    Envelope.Part (Envelope.data m (r 0)) 0 (low (r 2)).toNat lo hi →
      hi ≠ lo ∧ 3 < low (hi-lo)

theorem selected {g : Chain.Program} {mem : Memory}
    (h : Slot.Transport (Chain.entry g r) mem q) (keep : Keys r m mem)
    (ordinary : Ordinary r m) : Bulk.Uses q := by
  by_cases short : len q < 64
  · exact Bulk.below (l:=⟨mem,[]⟩) h.rights short
  have n : 64 ≤ (low (q 1)).toNat := Nat.le_of_not_lt short
  have size : low (q 1) = low (r 2) := h.split.size.trans (Calls.low_low _)
  have base : q 0 = r 0 := h.split.ptr
  obtain ⟨part,hi⟩ := (Choice.received h).bounds n
  have big := n
  rw [size] at big
  rw [base,size] at part
  have reverse : Keys r mem m := fun i lt => (keep i lt).symm
  obtain ⟨ne,dist⟩ := ordinary big _ _ (movePart reverse part)
  refine .inr ⟨fun tiny => short (Nat.lt_trans tiny (by decide : 8 < 64)),?_⟩
  have large : ¬low (q 1) < 64 := short
  rw [ite_eq_right large,ite_eq_left hi]
  exact ⟨ne,fun _ => by rw [Slot.sub (Calls.low_low _).symm (Calls.low_low _).symm];exact dist⟩

def endEvents (r : Regs) (word : Word) (old : List Event) :=
  let sp := Wrapper.base r
  let pair := fun a => [Event.read (a+8+4),.read (a+8),.read (a+4),.read a]
  pair (sp+32) ++ pair (sp+48) ++ pair (sp+64) ++
    [.write (r 3+4) (low (word >>> 32)),.write (r 3) (low word)] ++ old

def Final (r : Regs) (status : Word) (mem : Memory) (events : List Event)
    (z : Option Outcome) :=
  let after := Slot.put64 mem (r 3) status
  ∃ u, z = some (.done u (r 30) ⟨after,endEvents r status events⟩) ∧
    u 0 = 0 ∧ u 19 = r 19 ∧ u 20 = r 20 ∧ u 21 = r 21 ∧ u 22 = r 22 ∧
    u 29 = r 29 ∧ u 30 = r 30 ∧ u 31 = r 31 ∧
    Slot.load64 after (r 3) = status ∧ Same r mem after

-- The report and restore use the same memory, including all the
-- callee's writes. An output alias could destroy the return link.
theorem close {word : Word} {mem priv : Memory} (h : Sites p)
    (layout : Layout r) (dest : t 19 = r 3) (sp : t 31 = Wrapper.base r)
    (value : t 8 = word) (intact : Wrapper.Intact r priv)
    (state : l.mem = join r mem priv) (f : Direct.Table Log) (n : Nat) :
    Final r word l.mem l.events (run p.caller f 34 {r := t} l (n+7)) := by
  have kept := preserve (m:=mem) layout intact word
  rw [←state] at kept
  let store := Slot.put64 l.mem (r 3) word
  let u := Wrapper.restore (change t 0 0) store
  obtain ⟨a,b,c,d,e,g⟩ := kept
  have back : u 30 = r 30 := by
    change Slot.load64 store (t 31+64+8) = _
    rw [sp];exact g
  rw [h.ret]
  refine ⟨u,?_,rfl,?_,?_,?_,?_,?_,back,?_,Stack.back _ _ _,?_⟩
  · simp only [report,Framed.save,Framed.read,dest,value,sp,show r 3+0 = r 3 by simp]
    rw [show Wrapper.restore (change t 0 0) (Slot.put64 l.mem (r 3) word) 30 = r 30 from back]
    rfl
  · change Slot.load64 store (t 31+48+8) = _
    rw [sp];exact d
  · change Slot.load64 store (t 31+48) = _
    rw [sp];exact c
  · change Slot.load64 store (t 31+32+8) = _
    rw [sp];exact b
  · change Slot.load64 store (t 31+32) = _
    rw [sp];exact a
  · change Slot.load64 store (t 31+64) = _
    rw [sp];exact e
  · change t 31+80 = _
    rw [sp,Wrapper.base,BitVec.sub_add_cancel]
  exact fun _ ins => outside layout.result layout.outData _ _ ins

def via (p : Mapped.Images) (out : Slot.Output) (events : List Event) :=
  stepIn p.caller out.r ⟨out.stack,events⟩

theorem waking (bridge : Slot.Equations (Mapped.port p))
    (sent : Slot.Delivered (Mapped.port p) (Chain.entry (Mapped.program p) r)
      t q (Wrapper.base r) m out) (events : List Event) :
    let packet := (⟨out.stack,events⟩ : Log)
    route p.caller out.r packet =
      some (mark p.caller 31 (parameters out.r out.stack) (loadArgs out.r packet)) ∧
    (via p out events).r = q := by
  have hit := sent.2.2.2.2.1
  rw [bridge.reload] at hit
  split at hit
  · next ok =>
    split at hit
    · next empty =>
      split at hit
      · cases hit
      next full =>
        have ready := Slot.Decision.call.inj (Prod.mk.inj (Option.some.inj hit)).1
        refine ⟨?_,ready⟩
        dsimp only [route]
        rw [ok,empty,ite_eq_right full];rfl
    · cases hit
  · cases hit

-- The caller selects the success branch, reloads the actual slot
-- and passes that value to the ordinary report and epilogue.
theorem resume {mem priv : Memory} (h : Sites p) (layout : Layout r)
    (zero : t 0 = 0) (dest : t 19 = r 3) (sp : t 31 = Wrapper.base r)
    (stored : Slot.load64 l.mem (t 31+8) = 0) (intact : Wrapper.Intact r priv)
    (state : l.mem = join r mem priv) (f : Direct.Table Log) :
    ∀ n, Final r 0 l.mem (Framed.read l (t 31+8)).events
      (run p.caller f 32 {r:=t} l (n+(2+7))) := by
  have edge := h.resume f t l
  rw [result,ite_eq_right (by rw [zero];decide)] at edge
  refine link (fuel:=2) (rest:=7)
    (post:=Final r 0 l.mem (Framed.read l (t 31+8)).events) edge ?_
  intro n
  exact close (t:=change t 8 (Slot.load64 l.mem (t 31+8))) (l:=Framed.read l (t 31+8))
    h layout dest sp stored intact state f n

-- A subview can sit inside an arbitrary larger store. Keep all
-- other cells apart from the two explicit private regions.
def Exterior (r : Regs) (m after : Memory) :=
  ∀ a, ¬(stack r).has a → ¬(output r).has a → ¬(packet r).has a → after a = m a

theorem exterior {after : Memory} {word : Word} (layout : Layout r)
    (same : ∀ a, ¬(stack r).has a → ¬(packet r).has a → after a = m a) :
    Exterior r m (Slot.put64 after (r 3) word) := by
  intro a sp outside free
  have left : a ≠ r 3 := by rintro rfl;exact outside (cells layout.result).1
  have right : a ≠ r 3+4 := by rintro rfl;exact outside (cells layout.result).2
  rw [Slot.put64,Lap.frame _ _ _ _ right,Lap.frame _ _ _ _ left]
  exact same a sp free

theorem inactive {index : Scatter.Targets} {a : Word} {i n}
    (no : ∀ j, i ≤ j → j < i+n → index j ≠ a) :
    Scatter.hits index a i n = 0 := by
  induction n generalizing i with
  | zero => rfl
  | succ n ih =>
    rw [Scatter.hits,ite_eq_right (no i (Nat.le_refl _) (by omega))]
    exact ih fun j low high => no j (by omega) (by omega)

theorem unowned {g : Chain.Program} {before hist priv : Memory}
    (layout : Layout r) (valid : ¬low (r 1) < low (r 2))
    (given : Slot.Transport (Chain.entry g r) before q)
    (initial : Writes.Outside (stack r).has m before)
    (result : Scatter.Result (Scatter.projectTargets q before) 0 (Walking.len q) before hist) :
    Exterior r m (Slot.put64 (join r hist priv) (r 3) 0) := by
  apply exterior layout
  intro a sp free
  have no : Scatter.hits (Scatter.projectTargets q before) a 0 (Walking.len q) = 0 := by
    apply inactive
    intro j _ high eq
    rw [Nat.zero_add] at high
    have lt : BitVec.ofNat 64 j < low (q 1) := by
      rw [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (Nat.lt_trans high (low (q 1)).isLt)]
      exact high
    have inside : Within (q 2) (low (q 3)) a := by
      rw [←eq]
      exact offset given.rights.bins (given.rights.valid _ lt)
    exact free (LocalStep.inPacket layout valid given inside)
  have untouched : join r hist priv a = hist a := ite_eq_right sp
  rw [untouched,result,no]
  exact initial a sp


structure Verified (p : Mapped.Images) : Prop where
  caller : Sites p
  checker : Producer.Checked (Mapped.site p.validator)
  bridge : Slot.Equations (Mapped.port p)
  update : Framed.Checked p.updater
  peer : Other p.peer
  errors : ∀ k, Denial.Writes (Mapped.reject p.validator k) (Producer.code k)
  width : Denial.Writes (Mapped.writer p.validator 2 4) (fun _ => 0x100000000)

-- Expose the same observations as the leaf comparison, then account
-- separately for the caller's reload, report and register restoration.
def Success (p : Mapped.Images) (r : Regs) (m : Memory) (x : State)
    (input : Log) (z : Option Outcome) :=
  ∃ body hist : Log,
    (∀ (y : State), Scatter.Arguments x.r y.r →
      capture (orun p.peer (mark p.peer 0 y ⟨input.mem,[]⟩) (1+bill .other (len y.r))) =
        some (y.r 30,hist)) ∧
    hist = walk x.r (len x.r) ⟨input.mem,[]⟩ ∧
    Scatter.Result (Scatter.projectTargets x.r input.mem) 0 (len x.r) input.mem hist.mem ∧
    body.mem = join r hist.mem (Stack.after x.r input.mem) ∧
    body.events = (Framed.leave (Stack.pushed x.r)
      ⟨hist.mem,hist.events ++ (Framed.saved x.r input).events⟩).events ∧
    Final r 0 body.mem (Framed.read body (x.r 31+8)).events z ∧
    Updated r m (Slot.put64 body.mem (r 3) 0) ∧ Keys r m (Slot.put64 body.mem (r 3) 0) ∧
    Same r hist.mem (Slot.put64 body.mem (r 3) 0) ∧
    Slot.Transport (Chain.entry (Mapped.program p) r) input.mem x.r ∧
    x.r 31 = Wrapper.base r ∧ x.r 6 = x.r 31+8 ∧
    Exterior r m (Slot.put64 body.mem (r 3) 0)

theorem invoke {a : Regs} (h : Verified p) (layout : Layout r)
    (valid : ¬low (r 1) < low (r 2)) (ordinary : Ordinary r m)
    (setup : Writes.Outside (stack r).has m l.mem) (intact : Wrapper.Intact r l.mem)
    (given : Slot.Transport (Chain.entry (Mapped.program p) r) l.mem (stepIn p.caller a l).r)
    (sp : (stepIn p.caller a l).r 31 = Wrapper.base r)
    (slot : (stepIn p.caller a l).r 6 = (stepIn p.caller a l).r 31+8)
    (dest : (stepIn p.caller a l).r 19 = r 3) (f : Direct.Body Log) :
    ∀ n, Success p r m (stepIn p.caller a l) (loadArgs a l)
      (run p.caller (table p f) 31 (parameters a l.mem) (loadArgs a l) (n+(1+(2+7)))) := by
  let x := stepIn p.caller a l
  let input := loadArgs a l
  have initial : Same r m l.mem := fun _ ins => setup.separate layout.localData ins
  have uses := selected given (keys layout valid initial) ordinary
  have agree (y : State) (args : Scatter.Arguments x.r y.r) :=
    Framed.compare (s:=x) (t:=y) h.update h.peer layout valid initial given sp slot
      uses args input.events 0 0
  obtain ⟨u,body,hist,ran,_,ref,counts,mem,_,updated,unchanged,same,zero,stack,_,_,kept,
      stored,events⟩ := agree x ⟨rfl,rfl,rfl,rfl⟩
  rw [Nat.zero_add] at ran
  refine call (r:=a) (l:=l) (rest:=2+7) (post:=Success p r m x input) h.caller ran ?_
  intro n
  have saved := Wrapper.spill intact x.r sp
  have final := resume h.caller layout zero (kept.trans dest) (stack.trans sp) stored
    saved mem (table p f) n
  rw [stack] at final
  refine ⟨body,hist,?_,ref,counts,mem,events,final,?_,?_,?_,given,sp,slot,?_⟩
  · intro y args
    obtain ⟨_,_,_,_,peer,eq,_⟩ := agree y args
    rw [Nat.zero_add,eq,←ref] at peer
    exact peer
  · intro addr inside
    rw [outside layout.result layout.outData _ _ inside];exact updated addr inside
  · have keep := keys layout valid (m:=body.mem) (after:=Slot.put64 body.mem (r 3) 0)
      (fun _ ins => outside layout.result layout.outData _ _ ins)
    exact fun i hi => (keep i hi).trans (unchanged i hi)
  · intro addr inside
    rw [outside layout.result layout.outData _ _ inside];exact same addr inside

  · rw [mem]
    exact unowned layout valid given setup counts
def Approved (p : Mapped.Images) (r : Regs) (l : Log) (out : Slot.Output) :=
  ∀ v events, Responds p v r l out events → ∀ n,
    let a : Log := ⟨out.stack,events++(start r l).events⟩
    Success p r l.mem (stepIn p.caller out.r a) (loadArgs out.r a) (executeAll p v r l (n+34))

theorem approved (h : Verified p) (layout : Layout r) (valid : ¬low (r 1) < low (r 2))
    (ordinary : Ordinary r l.mem)
    (sent : Slot.Delivered (Mapped.port p) (Chain.entry (Mapped.program p) r)
      t q (Wrapper.base r) (Chain.stack r l.mem) out)
    (given : Slot.Transport (Chain.entry (Mapped.program p) r) (Chain.stack r l.mem) q) :
    Approved p r l out := by
  intro f events
  let e := events ++ (start r l).events
  let a : Log := ⟨out.stack,e⟩
  let post := Success p r l.mem (stepIn p.caller out.r a) (loadArgs out.r a)
  intro reply
  refine head (rest:=10+(1+(2+7))) (post:=post) (table p f) (by simp [table])
    h.caller reply sent.2.1 ?_
  obtain ⟨wake,actual⟩ := waking h.bridge sent e
  have route := (h.caller.reload (table p f) out.r a).trans wake
  refine link (fuel:=10) (rest:=1+(2+7)) (post:=post) route ?_
  have safe := Stores.accepted (p:=p) layout.frame sent
  have safe0 := (Stores.setup layout.frame l.mem).trans safe
  obtain ⟨_,_,_,_,_,sp,slot,dest,_,lo,hi,written⟩:=sent
  have intact : Wrapper.Intact r out.stack := by
    rw [written]
    exact Wrapper.success (Wrapper.init (Wrapper.saved r l.mem)) lo hi
  have actual' : (stepIn p.caller out.r a).r = q := actual
  refine invoke (a:=out.r) (l:=a) h layout valid ordinary safe0 intact ?_ ?_ ?_ ?_ f
  all_goals rw [actual']
  · exact delivered layout valid given safe
  · exact sp
  · exact slot.trans (congrArg (·+8) sp.symm)
  · exact dest

-- A rejection works even with no implementation of the updater.
def Declined (p : Mapped.Images) (r : Regs) (l : Log) (out : Slot.Output) (word : Word) :=
  Exterior r l.mem (Slot.put64 out.stack (r 3) word) ∧
  Same r l.mem (Slot.put64 out.stack (r 3) word) ∧
  ∀ v events, Responds p v r l out events → ∀ f : Direct.Table Log,
    f p.validator.base = some v → ∀ n,
      Final r word out.stack (Framed.read
        ⟨out.stack,events ++ (start r l).events⟩ (out.r 31+16)).events
        (run p.caller f 0 {r:=r} l (n+31))

theorem declined {w : Denial.Writer} {word} (h : Verified p) (layout : Layout r)
    (logged : Stores.Logged w) (nonzero : word ≠ 0)
    (sent : Denial.Delivered (Mapped.port p) w (Chain.entry (Mapped.program p) r)
      t (Wrapper.base r) (Chain.stack r l.mem) word out) : Declined p r l out word := by
  obtain ⟨transfer,back,sp,log,stored,inspect,written⟩ := sent
  have safe := Stores.slot (f:=w) (t:=t) layout.frame logged transfer log
  constructor
  · apply exterior layout
    exact fun a sp _ => ((Stores.setup layout.frame l.mem).trans safe) a sp
  constructor
  · intro addr ins
    exact (outside layout.result layout.outData out.stack word ins).trans
      (((Stores.setup layout.frame l.mem).trans safe).separate layout.localData ins)
  intro v events reply f found
  let a : Log := ⟨out.stack,events ++ (start r l).events⟩
  let post := Final r word out.stack (Framed.read a (out.r 31+16)).events
  refine head (rest:=10+7) (post:=post) f found h.caller reply back ?_
  rw [h.bridge.reload] at inspect
  have status : low (out.r 0) = 0 := by
    split at inspect
    · assumption
    · have eq := (Prod.mk.inj (Option.some.inj inspect)).2
      cases eq
  have err : Slot.load64 out.stack (out.r 31+16) = word := by rw [sp,stored]
  have bad := fun eq => nonzero (err.symm.trans eq)
  rw [ite_eq_left status,ite_eq_right bad] at inspect
  have dest : out.r 19 = r 3 :=
    (Slot.Decision.stop.inj (Prod.mk.inj (Option.some.inj inspect)).1).2.2.1
  have hit := h.caller.reload f out.r a
  rw [route] at hit
  dsimp only [a] at hit
  rw [status,err,ite_eq_left (by decide),ite_eq_left (by simp;exact nonzero)] at hit
  refine link (fuel:=10) (rest:=7) (post:=post) hit ?_
  have intact : Wrapper.Intact r out.stack := by
    rw [written]
    exact Wrapper.error (Wrapper.init (Wrapper.saved r l.mem)) _
  exact close (t:=change out.r 8 word) (l:=Framed.read a (out.r 31+16))
    (mem:=out.stack) h.caller layout dest sp rfl intact
    (by change out.stack = _;funext addr;simp [Regions.join,overlay]) f

-- Each outcome retains the evidence needed to discharge Responds
-- independently. No conclusion about the validator follows from BL.
inductive Judgment (p : Mapped.Images) (r : Regs) (l : Log)
    (live : Nat → Lanes.Values) (out : Slot.Output) : Prop where
  | width (bad : low (r 1) < low (r 2))
      (sent : Mapped.writer p.validator 2 4
        (Producer.split (Chain.entry (Mapped.program p) r)) (Chain.stack r l.mem) = some out)
      (final : Declined p r l out 0x100000000)
  | error (t : Regs) (kind : Producer.Reason) (valid : ¬low (r 1) < low (r 2))
      (miss : Producer.Rejected (Mapped.site p.validator) (Chain.entry (Mapped.program p) r)
        (Chain.stack r l.mem) live t kind)
      (sent : Mapped.reject p.validator kind t (Chain.stack r l.mem) = some out)
      (bad : Producer.Bad r l.mem (Producer.code kind t))
      (final : Declined p r l out (Producer.code kind t))
  | success (t : Regs) (valid : ¬low (r 1) < low (r 2))
      (hit : Producer.Accepted (Mapped.site p.validator) (Chain.entry (Mapped.program p) r)
        (Chain.stack r l.mem) live t)
      (sent : (if 63 < low (r 2) then (Mapped.port p).full t (Chain.stack r l.mem)
        else (Mapped.port p).short t (Chain.stack r l.mem)) = some out)
      (all : Producer.All r l.mem) (final : Approved p r l out)

theorem prepared (h : Verified p) (layout : Layout r)
    (ordinary : ¬low (r 1) < low (r 2) → Producer.All r l.mem → Ordinary r l.mem)
    (live : Nat → Lanes.Values) :
    ∃ out, Judgment p r l live out ∧ out.writes = Slot.cells (Wrapper.base r+16) ∧
      out.r 31 = Wrapper.base r := by
  let x := Chain.entry (Mapped.program p) r
  let m := Chain.stack r l.mem
  by_cases valid : low (r 1) < low (r 2)
  · obtain ⟨out,sent⟩ := Denial.stop h.bridge h.width x (Producer.split x)
      (Wrapper.base r) m rfl rfl rfl rfl (by decide)
    exact ⟨out,.width valid sent.1 (declined h layout (Stores.writer _ _ _) (by decide) sent),sent.2.2.2.1,sent.2.2.1⟩
  have count : low (x 1) = low (r 1) := Calls.low_low _
  have legal : ¬low (x 1) < low (x 2) := by rw [count];exact valid
  have room : Chain.Room x := by unfold Chain.Room; rw [count];exact layout.data
  have full := Chain.extent room legal
  have fits : Lap.Fits (x 0) (low (x 2)) := by
    have c : (x 0).toNat + (low (low (x 2))).toNat*4 < 2^64 := full.1
    rw [Calls.low_low] at c
    exact Nat.le_of_lt c
  have ctx : Slot.Context x (Wrapper.base r) := Slot.context _ _
  have same := callerKeys layout valid l.mem
  rcases Producer.verify h.checker x m fits legal live with ⟨t,hit|⟨k,miss,bad⟩⟩
  · obtain ⟨q,⟨out,sent⟩,ok⟩ := Slot.receive h.bridge h.checker hit ctx legal full m
    have all := authorized (g:=Mapped.program p) same (Producer.authorized hit)
    exact ⟨out,.success t valid hit sent.1 all (approved h layout valid (ordinary valid all) sent ok),sent.2.2.2.1,sent.2.2.1⟩
  · obtain ⟨out,sent⟩ := Denial.rejected (f:=Mapped.reject p.validator)
      h.bridge h.checker h.errors ctx m miss bad
    exact ⟨out,.error t k valid miss sent.1 (invalid (g:=Mapped.program p) same bad)
      (declined h layout (Stores.reject p k) (Denial.nonzero bad) sent),sent.2.2.2.1,sent.2.2.1⟩

theorem check (h : Verified p) (layout : Layout r)
    (ordinary : ¬low (r 1) < low (r 2) → Producer.All r l.mem → Ordinary r l.mem)
    (live : Nat → Lanes.Values) : ∃ out, Judgment p r l live out := by
  obtain ⟨out,j,_⟩ := prepared h layout ordinary live
  exact ⟨out,j⟩

end PublicCall
