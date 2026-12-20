-- @ref LLP 0049.017.014#chunk-contracts
import Cycle
import Choice

namespace Walking
open Route Lap Pause Cycle Rows Scatter

inductive Side | k | other
  deriving DecidableEq

def code (a : Image) := a.code 0 a.words.length
def policy (a : Image) : Side → Policy Log Outcome
  | .k => Envelope.observe [a.pc 100]
  | .other => {tracing 0 true with exits := [], obs := fun _ _ _ => none}

def mark (a : Image) (i : Nat) (s : State) (l : Log) : Point Log := ⟨a.pc i,s,l⟩

def kVisit (a : Image) (pc : Nat) (s : State) (l : Log) : Point Log :=
  let r := s.r
  let u := r 0 + r 9*4
  let key := low (l.mem u)
  let chosen := if low key < low (r 3) then low key else 0
  let b := r 2 + low chosen*4
  let v := low (low (l.mem b)+1)
  let t := change (change (change (change (change r 10 key) 10 chosen) 11 (low (l.mem b))) 11 v) 9 (r 9+1)
  let z := {s with r := t, flags := some (r 9+1,r 8),wordFlags := false,zero := none}
  let log : Log := ⟨put l.mem b (low v),.write b (low v):: .read b:: .read u::l.events⟩
  mark a pc z log

def oVisit (a : Image) (s : State) (l : Log) : Point Log :=
  let r := s.r
  let u := r 0 + low (r 10)*4
  let key := low (l.mem u)
  let b := r 2 + low key*4
  let v := low (low (l.mem b)+1)
  let t := change (change (change (change r 8 key) 9 (low (l.mem b))) 9 v) 10 (low (r 10+1))
  let z := {s with r := t,flags := some (low (r 10),low (r 1)),wordFlags := true,zero := none}
  mark a 1 z ⟨put l.mem b (low v),.write b (low v):: .read b:: .read u::l.events⟩

def probe (a : Image) (side : Side) (atWord : Nat) (cuts : List Nat) (fuel : Nat) (s : State) (l : Log) :=
  (mark a atWord s l).run (code a) (before (policy a side) (cuts.map a.pc)) fuel

def krun (a : Image) := fun x => Point.run x (code a) (policy a .k)
def orun (a : Image) := fun x => Point.run x (code a) (policy a .other)
def kStop (a : Image) (s : State) (l : Log) := Segment.endAt (a.pc 100) s.r l
def oStop (s : State) (l : Log) := some (Outcome.done (change s.r 10 (low (s.r 1))) (s.r 30) l)

def checked (s : State) : State :=
  {s with flags := some (low (s.r 10),low (s.r 1)), wordFlags := true,zero := none}

def masked (s : State) : State :=
  {s with flags := none, wordFlags := false, zero := some ((s.r 1 &&& 7) == 0)}

def seed (s : State) := {masked s with r := Tail.seed s.r}

structure Kernel (a : Image) : Prop where
  setup : ∀ s l, probe a .k 87 [91] 5 s l =
    if (s.r 1 &&& 7) == 0 then some (mark a 100 (masked s) l) else some (mark a 91 (seed s) l)
  early : ∀ s l, probe a .k 87 [91] 4 s l =
    if (s.r 1 &&& 7) == 0 then some (mark a 100 (masked s) l) else none
  skip : ∀ s l, probe a .k 87 [91] 3 s l =
    if (s.r 1 &&& 7) == 0 then some (mark a 100 (masked s) l) else none
  sooner : ∀ s l, probe a .k 87 [91] 2 s l =
    if (s.r 1 &&& 7) == 0 then none else none
  load : ∀ s l, probe a .k 91 [99] 9 s l = some (kVisit a 99 s l)
  brief : ∀ s l, probe a .k 91 [99] 8 s l = none
  back : ∀ s l, let t := kVisit a 99 s l
                probe a .k 99 [91] 2 t.s t.data =
                  if s.r 9+1 < s.r 8 then some (kVisit a 91 s l) else some (kVisit a 100 s l)
  miss : ∀ s l, let t := kVisit a 99 s l
                probe a .k 99 [91] 1 t.s t.data = if s.r 9+1 < s.r 8 then none else none
  stop : ∀ s l n, krun a (mark a 100 s l) (n+1) = kStop a s l

structure Other (a : Image) : Prop where
  start : ∀ s l, probe a .other 0 [1] 2 s l = some (mark a 1 (s.set 10 0) l)
  first : ∀ s l, probe a .other 0 [1] 1 s l = none
  test : ∀ s l, probe a .other 1 [8,9] 8 s l =
    if low (s.r 10) < low (s.r 1) then some (mark a 8 (oVisit a s l).s (oVisit a s l).data)
    else some (mark a 9 (checked s) l)
  miss : ∀ s l, probe a .other 1 [8,9] 7 s l =
    if low (s.r 10) < low (s.r 1) then none else some (mark a 9 (checked s) l)
  done : ∀ s l, probe a .other 1 [8,9] 3 s l =
    if low (s.r 10) < low (s.r 1) then none else some (mark a 9 (checked s) l)
  short : ∀ s l, probe a .other 1 [8,9] 2 s l =
    if low (s.r 10) < low (s.r 1) then none else none
  back : ∀ s l, probe a .other 8 [1] 2 s l = some (mark a 1 s l)
  last : ∀ s l, probe a .other 8 [1] 1 s l = none
  stop : ∀ s l n, orun a (mark a 9 s l) (n+2) = oStop s l
  shortRet : ∀ s l, orun a (mark a 9 s l) 1 = none

theorem kEdge {a s l} (v : Kernel a) :
    Edge (code a) (policy a .k) (mark a 91 s l)
      (kVisit a (if s.r 9+1 < s.r 8 then 91 else 100) s l) 9 := by
  have one : Edge (code a) (policy a .k) (mark a 91 s l) (kVisit a 99 s l) 8 :=
    measured (cuts:=[a.pc 99]) (by decide) ⟨v.load s l,v.brief s l⟩
  apply one.thenDo (rest:=1)
  apply measured (cuts:=[a.pc 91]) (by decide)
  have back := v.back s l
  have miss := v.miss s l
  split <;> rename_i h <;> simp only [h,ite_true,ite_false] at back miss <;> exact ⟨back,miss⟩

theorem oEdge {a} (v : Other a) (s : State) (l : Log) (more : low (s.r 10) < low (s.r 1)) :
    Edge (code a) (policy a .other) (mark a 1 s l) (oVisit a s l) 8 := by
  let t := oVisit a s l
  have one : Edge (code a) (policy a .other) (mark a 1 s l) (mark a 8 t.s t.data) 7 :=
    measured (cuts:=[a.pc 8,a.pc 9]) (by decide)
      ⟨(v.test s l).trans (ite_eq_left more),(v.miss s l).trans (ite_eq_left more)⟩
  exact one.thenDo (rest:=1) (measured (cuts:=[a.pc 1]) (by decide)
    ⟨v.back t.s t.data,v.last t.s t.data⟩)

def len (r : Regs) := (low (r 1)).toNat

def push (r : Regs) (i : Nat) (l : Log) : Log :=
  let q := Segment.event r l.mem i
  ⟨q.mem,q.events ++ l.events⟩

def walk (r : Regs) : Nat → Log → Log
  | 0,l => l
  | n+1,l => walk r n (push r (len r-(n+1)) l)

def destination (a : Image) (r : Regs) : Side → Word
  | .k => BitVec.ofNat 64 (a.pc 100)
  | .other => r 30

def label : Side → Nat → Nat
  | .k, 0 => 100
  | .k, _+1 => 91
  | .other, _ => 1

def spent : Side → Nat
  | .k => 9
  | .other => 8

def bill (b : Side) (n : Nat) := n * spent b + if b = .k then 1 else 4

def keep (r t : Regs) := ∀ j, j < 8 ∨ 11 < j → t j = r j

structure Ready (a : Image) (b : Side) (r : Regs) (n : Nat) (x : Point Log) : Prop where
  pc : x.pc = a.pc (label b n)
  args : keep r x.s.r
  room : n ≤ len r
  ok : Rights r x.data.mem
  cursor : match b with
    | .k => (x.s.r 9).toNat = len r-n ∧ x.s.r 8 = low (r 1)
    | .other => (low (x.s.r 10)).toNat = len r-n

def Answer (a : Image) (b : Side) (r : Regs) (n : Nat) (x : Point Log) (out : Outcome) :=
  ∃ t, out = .done t (destination a r b) (walk r n x.data) ∧ keep r t

def plan (a : Image) (b : Side) (r : Regs) : Plan Log Outcome Nat :=
  ⟨bill b,Ready a b r,Answer a b r⟩

variable {a : Image} {r : Regs} {n : Nat} {s : State} {l : Log}

theorem kLog (h : Ready a .k r (n+1) (mark a 91 s l)) (pc : Nat) :
    (kVisit a pc s l).data = push r (len r-(n+1)) l := by
  have ptr : s.r 0 = r 0 := h.args 0 (by decide)
  have bins : s.r 2 = r 2 := h.args 2 (by decide)
  have size : s.r 3 = r 3 := h.args 3 (by decide)
  have index : (s.r 9).toNat = len r-(n+1) := h.cursor.1
  have lt : s.r 9 < low (r 1) := by
    have k := h.room
    rw [BitVec.lt_def,index];change _ < len r;omega
  have good : low (l.mem (r 0+s.r 9*4)) < low (r 3) := h.ok.valid _ lt
  simp only [kVisit,mark,ptr,bins,size,Calls.low_low,ite_eq_left good,push,Segment.event,
    Envelope.addr,←index,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rfl

theorem kNext (h : Ready a .k r (n+1) (mark a 91 s l)) :
    let pc := if s.r 9+1 < s.r 8 then 91 else 100
    Ready a .k r n (kVisit a pc s l) := by
  intro pc
  have k := h.room
  have index : (s.r 9).toNat = len r-(n+1) := h.cursor.1
  have lim : s.r 8 = low (r 1) := h.cursor.2
  have lt : s.r 9 < low (r 1) := by
    rw [BitVec.lt_def,index];change _ < len r;omega
  have inc := (Tail.advance lt).1
  have atPc : pc = label .k n := by
    unfold pc
    rw [lim]
    cases n with
    | zero =>
      have no : ¬s.r 9+1 < low (r 1) := by
        rw [BitVec.lt_def,inc,index];change ¬ _ < len r;omega
      rw [ite_eq_right no];rfl
    | succ m =>
      have yes : s.r 9+1 < low (r 1) := by
        rw [BitVec.lt_def,inc,index];change _ < len r;omega
      rw [ite_eq_left yes];rfl
  refine ⟨congrArg a.pc atPc,?_,by omega,?_,?_⟩
  · intro j hj
    simp [kVisit,mark,change,show j ≠ 9 by omega,show j ≠ 10 by omega,
      show j ≠ 11 by omega,show s.r j = r j from h.args j hj]
  · rw [kLog h pc]
    exact (Segment.single h.ok (i:=len r-(n+1)) (show len r-(n+1) < len r by omega)).2.2.1
  · change (s.r 9+1).toNat = len r-n ∧ s.r 8 = low (r 1)
    exact ⟨by omega,lim⟩

theorem oLog (h : Ready a .other r (n+1) (mark a 1 s l)) :
    (oVisit a s l).data = push r (len r-(n+1)) l := by
  have ptr : s.r 0 = r 0 := h.args 0 (by decide)
  have bins : s.r 2 = r 2 := h.args 2 (by decide)
  have index : (low (s.r 10)).toNat = len r-(n+1) := h.cursor
  simp only [oVisit,mark,ptr,bins,Calls.low_low,push,Segment.event,Envelope.addr,
    ←index,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rfl

theorem oMore (h : Ready a .other r (n+1) (mark a 1 s l)) :
    low (s.r 10) < low (s.r 1) := by
  have index : (low (s.r 10)).toNat = len r-(n+1) := h.cursor
  have bound : s.r 1 = r 1 := h.args 1 (by decide)
  have k := h.room
  rw [BitVec.lt_def,index,bound];change _ < len r;omega

theorem oNext (h : Ready a .other r (n+1) (mark a 1 s l)) :
    Ready a .other r n (oVisit a s l) := by
  have k := h.room
  refine ⟨rfl,?_,by omega,?_,?_⟩
  · intro j hj
    simp [oVisit,mark,change,show j ≠ 8 by omega,show j ≠ 9 by omega,
      show j ≠ 10 by omega,show s.r j = r j from h.args j hj]
  · rw [oLog h]
    exact (Segment.single h.ok (i:=len r-(n+1)) (show len r-(n+1) < len r by omega)).2.2.1
  · have index : (low (s.r 10)).toNat = len r-(n+1) := h.cursor
    change (low (low (s.r 10+1))).toNat = len r-n
    rw [progress (oMore h)];omega

theorem kDone (v : Kernel a) (h : Ready a .k r 0 (mark a 100 s l)) :
    Solves (code a) (policy a .k) (mark a 100 s l) 1 (Answer a .k r 0 (mark a 100 s l)) := by
  refine ⟨by decide,rfl,?_⟩
  intro extra
  exact ⟨_,v.stop s l extra,s.r,rfl,h.args⟩

theorem oDone (v : Other a) (h : Ready a .other r 0 (mark a 1 s l)) :
    Solves (code a) (policy a .other) (mark a 1 s l) 4 (Answer a .other r 0 (mark a 1 s l)) := by
  have index : (low (s.r 10)).toNat = len r-0 := h.cursor
  have bound : s.r 1 = r 1 := h.args 1 (by decide)
  have here : ¬low (s.r 10) < low (s.r 1) := by
    rw [BitVec.lt_def,index,bound];exact Nat.lt_irrefl _
  have endStep : Edge (code a) (policy a .other) (mark a 1 s l) (mark a 9 (checked s) l) 2 :=
    measured (cuts:=[a.pc 8,a.pc 9]) (by decide)
      ⟨(v.done s l).trans (ite_eq_right here),(v.short s l).trans (ite_eq_right here)⟩
  apply Cycle.prepend (rest:=2) endStep (there:=Answer a .other r 0 (mark a 1 s l)) _ (fun _ z => z)
  refine ⟨by decide,v.shortRet (checked s) l,?_⟩
  intro extra
  refine ⟨_,v.stop (checked s) l extra,change s.r 10 (low (s.r 1)),?_,?_⟩
  · have same : s.r 30 = r 30 := h.args 30 (by decide)
    change Outcome.done _ (s.r 30) _ = Outcome.done _ (r 30) _
    rw [same];rfl
  intro j hj
  simp [change,show j ≠ 10 by omega,show s.r j = r j from h.args j hj]

def Proved (a : Image) : Side → Prop
  | .k => Kernel a
  | .other => Other a

theorem certify (b : Side) (v : Proved a b) (r : Regs) :
    Cycle.Checked (code a) (policy a b) (plan a b r) := by
  intro n x good
  rcases x with ⟨pc,s,l⟩
  change Ready a b r n ⟨pc,s,l⟩ at good
  have eq : pc = a.pc (label b n) := good.pc
  subst pc
  cases n with
  | zero =>
    left
    cases b
    · exact kDone v good
    · exact oDone v good
  | succ n =>
    right
    have billNext : bill b (n+1) = spent b + bill b n := by unfold bill;rw [Nat.succ_mul];omega
    cases b with
    | k =>
      let j := if s.r 9+1 < s.r 8 then 91 else 100
      refine ⟨n,kVisit a j s l,9,billNext,kEdge v,kNext good,?_⟩
      intro z ok
      change Answer a .k r n (kVisit a j s l) z at ok
      change Answer a .k r (n+1) (mark a 91 s l) z
      unfold Answer at ok ⊢
      rw [kLog good] at ok
      exact ok
    | other =>
      refine ⟨n,oVisit a s l,8,billNext,oEdge v s l (oMore good),oNext good,?_⟩
      intro z ok
      change Answer a .other r n (oVisit a s l) z at ok
      change Answer a .other r (n+1) (mark a 1 s l) z
      unfold Answer at ok ⊢
      rw [oLog good] at ok
      exact ok

-- Count from the original destinations. Repeated hits observe prior writes.
theorem accounting {targets : Targets} (ok : Rights r l.mem)
    (snap : Snapshot targets r l.mem) (room : n ≤ len r) :
    let out := walk r n l
    Rights r out.mem ∧ Snapshot targets r out.mem ∧
      Result targets (len r-n) n l.mem out.mem ∧ out.events.length = 3*n + l.events.length := by
  induction n generalizing l with
  | zero => exact ⟨ok,snap,fun _ => rfl,by simp [walk]⟩
  | succ n ih =>
    let i := len r-(n+1)
    have small : i < len r := by unfold i;omega
    obtain ⟨_,_,rights,next⟩ := Segment.single ok (i:=i) small
    have stable : Snapshot targets r (push r i l).mem :=
      fun j h => (next j h).trans (snap j h)
    obtain ⟨valid,held,answer,events⟩ := ih (l:=push r i l) rights stable (by omega)
    refine ⟨valid,held,?_,?_⟩
    · have start : len r-n = i+1 := by unfold i;omega
      rw [start] at answer
      apply Scatter.prepend
      rw [←snap i small]
      exact answer
    · have cost : (push r i l).events.length = 3 + l.events.length := by simp [push,Segment.event];omega
      rw [cost] at events
      change (walk r n (push r i l)).events.length = _
      omega

def Finished (a : Image) (b : Side) (r : Regs) (n : Nat) (l : Log) (out : Outcome) :=
  let history := walk r n l
  (∃ t, out = .done t (destination a r b) history ∧ keep r t) ∧
    Rights r history.mem ∧ Snapshot (projectTargets r l.mem) r history.mem ∧
    Result (projectTargets r l.mem) (len r-n) n l.mem history.mem ∧
    history.events.length = 3*n + l.events.length

theorem finish {b : Side} {x : Point Log} (v : Proved a b) (h : Ready a b r n x) :
    Solves (code a) (policy a b) x (bill b n) (Finished a b r n x.data) := by
  obtain ⟨room,miss,complete⟩ := Cycle.run (certify b v r) n x h
  refine ⟨room,miss,?_⟩
  intro k
  obtain ⟨z,run,ok⟩ := complete k
  exact ⟨z,run,ok,accounting h.ok (fun _ _ => rfl) h.room⟩

theorem peer (v : Other a) (ok : Rights s.r l.mem) :
    Solves (code a) (policy a .other) (mark a 0 s l) (1+bill .other (len s.r))
      (Finished a .other s.r (len s.r) l) := by
  have one : Edge (code a) (policy a .other) (mark a 0 s l) (mark a 1 (s.set 10 0) l) 1 :=
    measured (cuts:=[a.pc 1]) (by decide) ⟨v.start s l,v.first s l⟩
  have ready : Ready a .other s.r (len s.r) (mark a 1 (s.set 10 0) l) := by
    refine ⟨rfl,?_,Nat.le_refl _,ok,?_⟩
    · intro j hj
      simp [mark,State.set,show j ≠ 10 by omega]
    · change (low 0).toNat = len s.r - len s.r
      rw [Nat.sub_self];rfl
  exact Cycle.prepend one (finish v ready) (fun _ h => h)

def leftover (r : Regs) := len r % 8
def setupCost (r : Regs) := if leftover r = 0 then 2 else 4

theorem tail (v : Kernel a) (ok : Rights s.r l.mem) :
    Solves (code a) (policy a .k) (mark a 87 s l) (setupCost s.r+bill .k (leftover s.r))
      (Finished a .k s.r (leftover s.r) l) := by
  obtain ⟨base,rem⟩ := Tail.masks (s.r 1)
  have iff : ((s.r 1 &&& 7) == 0) = true ↔ leftover s.r = 0 := by
    rw [beq_iff_eq]
    exact ⟨fun ht => rem.symm.trans (congrArg BitVec.toNat ht),
      fun ht => BitVec.eq_of_toNat_eq (rem.trans ht)⟩
  unfold setupCost
  by_cases skip : leftover s.r = 0
  · rw [ite_eq_left skip,skip]
    have yes := iff.mpr skip
    have step : Edge (code a) (policy a .k) (mark a 87 s l) (mark a 100 (masked s) l) 2 :=
      measured (cuts:=[a.pc 91]) (by decide)
        ⟨(v.skip s l).trans (ite_eq_left yes),(v.sooner s l).trans (ite_eq_left yes)⟩
    refine Cycle.prepend step (there:=Answer a .k s.r 0 (mark a 100 (masked s) l)) ?_ ?_
    · refine ⟨by decide,rfl,?_⟩
      intro k
      exact ⟨_,v.stop (masked s) l k,s.r,rfl,fun _ _ => rfl⟩
    · intro z final
      exact ⟨final,accounting ok (fun _ _ => rfl) (Nat.zero_le _)⟩
  rw [ite_eq_right skip]
  have no := mt iff.mp skip
  have step : Edge (code a) (policy a .k) (mark a 87 s l) (mark a 91 (seed s) l) 4 :=
    measured (cuts:=[a.pc 91]) (by decide)
      ⟨(v.setup s l).trans (ite_eq_right no),(v.early s l).trans (ite_eq_right no)⟩
  have ready : Ready a .k s.r (leftover s.r) (mark a 91 (seed s) l) := by
    refine ⟨?_,?_,Nat.mod_le _ _,ok,?_,rfl⟩
    · cases eq : leftover s.r with
      | zero => exact False.elim (skip eq)
      | succ => rfl
    · intro j hj
      simp [mark,seed,Tail.seed,change,masked,show j ≠ 8 by omega,show j ≠ 9 by omega]
    · change (s.r 1 &&& 0xfffffff8).toNat = len s.r - leftover s.r
      unfold leftover len
      omega
  exact Cycle.prepend step (finish v ready) (fun _ h => h)

def capture (out : Option Outcome) : Option (Word × Log) :=
  match out with
  | some (.done _ pc log) => some (pc,log)
  | _ => none

-- The span addresses must agree at full width. For the length and
-- bin count the callee consumes only the low 32 bits.
theorem sameUpdates {t : Regs} (args : Arguments r t) (n : Nat) (l : Log) :
    walk t n l = walk r n l := by
  induction n generalizing l with
  | zero => rfl
  | succ n ih =>
    rw [walk,walk,ih]
    simp only [len,push,Segment.event,args.base,args.size,args.dest]

theorem sameWalk {t : Regs} (args : Segment.Live r t) (n : Nat) (l : Log) :
    walk t n l = walk r n l :=
  sameUpdates ⟨args 0 (by decide),congrArg low (args 1 (by decide)),
    args 2 (by decide),congrArg low (args 3 (by decide))⟩ n l

def Agrees (a b : Image) :=
  ∀ (s t : State) (l : Log), Segment.Live s.r t.r → Rights s.r l.mem →
    len s.r < 8 → ∀ u v,
    let trace := walk s.r (len s.r) l
    capture (krun a (mark a 87 s l) (u+(setupCost s.r+bill .k (leftover s.r)))) =
      some (BitVec.ofNat 64 (a.pc 100),trace) ∧
    capture (orun b (mark b 0 t l) (v+(1+bill .other (len t.r)))) =
      some (t.r 30,trace)

theorem agree {b} (vk : Kernel a) (vo : Other b) : Agrees a b := by
  intro s t l args ok small u v
  have other := Segment.live args ok
  obtain ⟨z,h,⟨q,rfl,_⟩,_⟩ := (tail (s:=s) (l:=l) vk ok).2.2 u
  obtain ⟨w,j,⟨f,rfl,_⟩,_⟩ := (peer (s:=t) (l:=l) vo other).2.2 v
  have left : leftover s.r = len s.r := Nat.mod_eq_of_lt small
  have right : len t.r = len s.r := by unfold len;rw [args 1 (by decide)]
  dsimp only [krun,orun]
  rw [h,j]
  simp only [capture,left,right,sameWalk args,destination,and_self]

-- Independent oracle for repeated destinations. Initialize the counter
-- just before wrap. Each side starts with a distinct link and stale flags.
namespace Checks

def input (n : Nat) (tag : Word) : State :=
  {r := fun i => match i with
   | 0 => 100
   | 1 => BitVec.ofNat 64 (n+2^32)
   | 2 => 2048
   | 3 => 2
   | _ => tag
   zero := some true, wordFlags := true, flags := some (tag,tag)}

def history (key : Word) : Log :=
  ⟨fun p => if p == 2052 then 0xfffffffe else if p < 2048 then key else 0,
    [.read 2784]⟩

def summary (out : Option Outcome) :=
  (capture out).map fun (pc,l) => (pc,l.events,l.mem 2048,l.mem 2052,l.mem 2060)

def valueAt (i : Nat) := BitVec.ofNat 64 ((0xfffffffe+i) % 2^32)

def expect (pc : Word) (start count : Nat) :=
  let events := (List.range count).reverse.flatMap fun i =>
    [Event.write 2052 (valueAt (i+1)),.read 2052,.read (BitVec.ofNat 64 (100+4*(start+i)))]
  some (pc,events ++ [.read 2784],(0 : Word),valueAt count,(0 : Word))

def go (a b : Image) (n : Nat) :=
  let rem := n % 8
  let k := fun ticks => summary (krun a (mark a 87 (input n 77) (history 1)) ticks)
  let o := fun ticks => summary (orun b (mark b 0 (input n 99) (history 1)) ticks)
  let kt := 9*rem + if rem == 0 then 3 else 5
  let ot := 8*n+5
  let ks := expect (BitVec.ofNat 64 (a.pc 100)) (n-rem) rem
  let os := expect 99 0 n
  k kt == ks && (krun a (mark a 87 (input n 77) (history 1)) (kt-1)).isNone && k (kt+11) == ks &&
    o ot == os && (orun b (mark b 0 (input n 99) (history 1)) (ot-1)).isNone && o (ot+11) == os

def grid (a b : Image) :=
  ((List.range 17) ++ [23,31,32,63,64,65,129]).all (go a b)

def early (a b : Image) :=
  -- Reverse the K back edge or advance O2 straight to the return.
  -- Both now succeed with only one event triple on a two-key input.
  let k := {a with words := a.words.set 99 0x54ffff02}
  let o := {b with words := b.words.set 8 0x14000001}
  summary (krun k (mark k 87 (input 2 77) (history 1)) 23) ==
    expect (BitVec.ofNat 64 (a.pc 100)) 0 1 &&
  summary (orun o (mark o 0 (input 2 99) (history 1)) 21) == expect 99 0 1

def varied (a b : Image) :=
  let l : Log := ⟨fun p => if p == 104 || p == 112 then 0 else (history 1).mem p,[.read 2784]⟩
  let events := [Event.write 2048 2,.read 2048,.read 112,.write 2052 0,.read 2052,.read 108,
    .write 2048 1,.read 2048,.read 104,.write 2052 0xffffffff,.read 2052,.read 100,.read 2784]
  let k := fun image => summary (krun image (mark image 87 (input 4 77) l) 41)
  let pc := BitVec.ofNat 64 (a.pc 100)
  let wrong := {a with words := a.words.set 92 0x6b0a015f}
  let diverted := [Event.write 2048 4,.read 2048,.read 112,.write 2048 3,.read 2048,.read 108,
    .write 2048 2,.read 2048,.read 104,.write 2048 1,.read 2048,.read 100,.read 2784]
  k a == some (pc,events,2,0,0) &&
    summary (orun b (mark b 0 (input 4 99) l) 37) == some (99,events,2,0,0) &&
    k wrong == some (pc,diverted,4,0xfffffffe,0)

-- General negative tests for a claimed edge. At entry only a zero-step
-- probe can be tight, and Edge requires positive cost. Delaying the
-- observation by a tick is detected by the earlier probe.
theorem noZero (a : Image) (x y : Point Log) : ¬Edge (code a) (policy a .k) x y 0 :=
  fun h => Nat.lt_irrefl _ h.1

theorem inflated (a : Image) (s : State) (l : Log) :
    ¬Hit (code a) (policy a .other) (mark a 0 s l) [a.pc 0] 1 (mark a 0 s l) := by
  intro h
  have bad := h.2
  simp [Point.run,execute,before,mark] at bad

-- Start at the actual K residual offset 8. The oracle names the four
-- absolute key addresses directly. Swapping two update triples alone
-- preserves both the memory and the number of events.
def ordered (a : Image) :=
  let l : Log := ⟨fun p => if p == 136 || p == 144 then 0 else (history 1).mem p,[.read 2784]⟩
  let events := [Event.write 2048 2,.read 2048,.read 144,.write 2052 0,.read 2052,.read 140,
    .write 2048 1,.read 2048,.read 136,.write 2052 0xffffffff,.read 2052,.read 132,.read 2784]
  match krun a (mark a 87 (input 12 77) l) 41 with
  | some (.done t pc log) =>
    let swap := (log.events.drop 3).take 3 ++ log.events.take 3 ++ log.events.drop 6
    let expected := some (BitVec.ofNat 64 (a.pc 100),events,(2 : Word),(0 : Word),(0 : Word))
    summary (some (.done t pc log)) == expected && swap.length == events.length &&
      summary (some (.done t pc {log with events := swap})) != expected
  | _ => false

def tight (bin : Word) := change (input 7 77).r 2 bin

theorem adjacent : Rights (tight 128) (fun _ => 1) ∧ ¬ Rights (tight 127) (fun _ => 1) := by
  constructor
  · exact ⟨by unfold Fits;decide,by unfold Fits;decide,by decide,by intro i _;exact (by decide : low 1 < low 2)⟩
  · intro bad
    exact absurd bad.split (by decide)

def invalid (a b : Image) :=
  -- Key 3 violates Rights. The K guard selects bin 0, while the peer
  -- calculation names a different address in the total memory model.
  summary (krun a (mark a 87 (input 1 77) (history 3)) 14) ==
    some (BitVec.ofNat 64 (a.pc 100),[.write 2048 1,.read 2048,.read 100,.read 2784],1,0xfffffffe,0) &&
  summary (orun b (mark b 0 (input 1 99) (history 3)) 13) ==
    some (99,[.write 2060 1,.read 2060,.read 100,.read 2784],0,0xfffffffe,1)

end Checks
end Walking
