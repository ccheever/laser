-- @ref LLP 0049.017.014#chunk-contracts
import PublicCall

namespace Returned
open Route Pause Rows Lap Walking PublicCall

-- Replay the validator's short-packet evidence on the full image.
-- The next fragment must accept exactly the flags and log left by
-- its predecessor. In particular a branch back to 11 is a real step.
def atWord (a : Image) (i : Nat) (s : State) (l : Log) :=
  (mark a i s l).run (code a) Framed.full

def wrote (r : Regs) (l : Log) (w : Word) :=
  Framed.save (Framed.save l (r 3+0) w) (r 3+0+8) 0

def returns (r : Regs) (l : Log) (w : Word) :=
  some (Outcome.done (change r 0 0) (r 30) (wrote r l w))

def branch (a : Image) (s : State) (l : Log) (n : Nat) :=
  let r := s.r
  let t := Producer.split r
  let x := {s with r := t, flags := some (low (r 1),low (r 2)), wordFlags := true, zero := none}
  let y := {x with flags := some (low (r 2),63)}
  if low (r 1) < low (r 2) then atWord a 2 x l (n+2)
  else if 63 < low (r 2) then atWord a 20 y l n else atWord a 8 y l n

def first (a : Image) (s : State) (l : Log) (n : Nat) :=
  if (low (s.r 2) == 0) != false then atWord a 17 s l (n+2)
  else atWord a 11 {s with r := Short.initial s.r} l n

def iteration (a : Image) (s : State) (l : Log) (n : Nat) :=
  let r := s.r
  let key := low (low (l.mem (r 0+0)))
  let m := {l with events := .read (r 0+0) :: l.events}
  let t := {s with r := Short.loaded r l.mem, flags := some (key,low (r 8)), wordFlags := true, zero := none}
  let y := {s with r := Short.advanced r l.mem, flags := some (r 9,1), wordFlags := false, zero := none}
  if key < low (r 8) then
    if r 9 = 1 then atWord a 17 y m n else atWord a 11 y m n
  else atWord a 54 t m (n+3)

structure Blocks (a : Image) : Prop where
  bounded : a.pc 54 < 2^64
  split : ∀ s l n, atWord a 0 s l (n+4) = branch a s l n
  begin : ∀ s l n, atWord a 8 s l (n+3) = first a s l n
  step : ∀ s l n, atWord a 11 s l (n+6) = iteration a s l n
  width : ∀ s l n, atWord a 2 s l (n+4) = returns (change s.r 8 0x100000000) l 0x100000000
  fine : ∀ s l n, atWord a 17 s l (n+3) = returns s.r l 0
  error : ∀ s l n, atWord a 54 s l (n+3) = returns s.r l (s.r 10)

-- Newest events first. All writes precede the reversed read list
-- in the log, hence follow the reads in execution order.
def history (writes : List (Word × Word)) (reads : List Word) :=
  writes.map (fun x => Event.write x.1 x.2) ++ reads.map Event.read

def Runs (a : Image) (pc : Nat) (r : Regs) (m : Memory) (base count : Word)
    (out : Slot.Output) :=
  ∃ k writes reads, List.map Prod.fst writes = out.writes ∧
    (∀ x ∈ reads, Within base count x) ∧ ∀ (s : State) (events : List Event) (n : Nat),
    (Point.mk pc {s with r:=r} (⟨m,events⟩ : Log)).run (code a) Framed.full (n+k) =
      some (.done out.r out.link ⟨out.stack,history writes reads ++ events⟩)

variable {a : Image} {r t u : Regs} {m : Memory} {pc : Nat} {base count : Word}
  {out : Slot.Output}

def emitted (r : Regs) (m : Memory) (w : Word) : Slot.Output :=
  ⟨change r 0 0,r 30,Denial.emitted r m w,[r 3+0+8+4,r 3+0+8,r 3+0+4,r 3+0]⟩

def cells (a w : Word) : List (Word × Word) :=
  [(a+0+8+4,0),(a+0+8,0),(a+0+4,low (w >>> 32)),(a+0,low w)]

theorem finish {i k w} (h : ∀ (s : State) events n,
    atWord a i {s with r:=r} ⟨m,events⟩ (n+k) = returns t ⟨m,events⟩ w) :
    Runs a (a.pc i) r m base count (emitted t m w) := by
  refine ⟨k,cells (t 3) w,[],?_,by simp,?_⟩
  · rfl
  exact h

theorem pc_eq (h : Blocks a) {i j : Nat} (li : i ≤ 54) (lj : j ≤ 54)
    (e : BitVec.ofNat 64 (a.pc i) = BitVec.ofNat 64 (a.pc j)) : i = j := by
  have cap := h.bounded
  unfold Image.pc at *
  rw [←BitVec.toNat_inj,BitVec.toNat_ofNat,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt (by omega),Nat.mod_eq_of_lt (by omega)] at e
  omega

theorem lap (h : Blocks a) (rules : Short.Equations (Mapped.site a).tiny)
    {i : Nat} (bound : i ≤ 54) (safe : Within base count (r 0+0))
    (edge : (Mapped.site a).tiny.body r m = Search.edge (a.pc i) t (Short.log r m))
    (tail : Runs a (a.pc i) t m base count out) : Runs a (a.pc 11) r m base count out := by
  obtain ⟨k,ws,rs,whereTo,read,done⟩ := tail
  refine ⟨k+6,ws,rs ++ [r 0+0],whereTo,?_,?_⟩
  · intro x hx
    rcases List.mem_append.mp hx with e|e
    · exact read x e
    · exact List.mem_singleton.mp e ▸ safe
  intro s events n
  rw [rules.step] at edge
  change atWord a 11 _ _ _ = _
  rw [←Nat.add_assoc,h.step,iteration]
  dsimp only
  simp only [history,List.map_append,List.append_assoc,List.map_singleton,List.singleton_append]
  simp only [history,List.append_assoc] at done
  split at edge
  · next ok =>
    rw [ite_eq_left ok]
    split at edge
    · next last =>
      rw [ite_eq_left last]
      obtain ⟨eq,addr,_⟩ := Outcome.done.inj (Option.some.inj edge)
      have id : 17 = i := pc_eq h (by decide) bound addr
      subst i t
      exact done {s with flags:=some (r 9,1),wordFlags:=false,zero:=none} (.read (r 0+0)::events) n
    · next again =>
      rw [ite_eq_right again]
      obtain ⟨eq,addr,_⟩ := Outcome.done.inj (Option.some.inj edge)
      have id : 11 = i := pc_eq h (by decide) bound addr
      subst i t
      exact done {s with flags:=some (r 9,1),wordFlags:=false,zero:=none} (.read (r 0+0)::events) n
  · next bad =>
    rw [ite_eq_right bad]
    obtain ⟨eq,addr,_⟩ := Outcome.done.inj (Option.some.inj edge)
    have id : 54 = i := pc_eq h (by decide) bound addr
    subst i t
    rw [show n+k+3=n+3+k by omega]
    exact done {s with flags:=some (low (low (m (r 0+0))),low (r 8)),wordFlags:=true,zero:=none}
      (.read (r 0+0)::events) (n+3)

theorem walk (h : Blocks a) (rules : Short.Equations (Mapped.site a).tiny)
    {i : Nat} (bound : i ≤ 54)
    (path : Short.Path (Mapped.site a).tiny m base count r t (a.pc i))
    (tail : Runs a (a.pc i) t m base count out) : Runs a (a.pc 11) r m base count out := by
  generalize eq : a.pc i = target at path
  induction path with
  | last safe step => rw [←eq] at step; exact lap h rules bound safe step tail
  | next safe step _ ih => exact lap h rules (i:=11) (by decide) safe step (ih tail eq)

theorem replay (h : Blocks a) (rules : Short.Equations (Mapped.site a).tiny)
    {i : Nat} (bound : i ≤ 54)
    (trace : Short.Trace (Mapped.site a).tiny m r t (a.pc i))
    (tail : Runs a (a.pc i) t m (r 0) (low (r 2)) out) :
    Runs a (a.pc 8) r m (r 0) (low (r 2)) out := by
  rcases trace with ⟨hit,rfl,e⟩|⟨hit,path⟩
  · rw [rules.enter] at hit
    split at hit
    · next empty =>
      have same : i = 17 := by unfold Image.pc at e;change a.base + 4*i = a.base + 4*17 at e;omega
      subst i
      obtain ⟨k,ws,rs,writes,reads,done⟩ := tail
      refine ⟨k+3,ws,rs,writes,reads,?_⟩
      intro s events n
      change atWord a 8 _ _ _ = _
      rw [←Nat.add_assoc,h.begin,first,ite_eq_left empty,show n+k+2=n+2+k by omega]
      exact done s events (n+2)
    · obtain ⟨_,addr,_⟩ := Outcome.done.inj (Option.some.inj hit)
      have : 11 = 17 := pc_eq h (by decide) (by decide) addr
      contradiction
  · rw [rules.enter] at hit
    split at hit
    · obtain ⟨_,addr,_⟩ := Outcome.done.inj (Option.some.inj hit)
      have : 17 = 11 := pc_eq h (by decide) (by decide) addr
      contradiction
    · next start =>
      obtain ⟨k,ws,rs,writes,reads,done⟩ := walk h rules bound path tail
      refine ⟨k+3,ws,rs,writes,reads,?_⟩
      intro s events n
      change atWord a 8 _ _ _ = _
      rw [←Nat.add_assoc,h.begin,first,ite_eq_right start]
      exact done s events n

theorem enter (h : Blocks a) (valid : ¬low (r 1) < low (r 2))
    (small : ¬63 < low (r 2))
    (tail : Runs a (a.pc 8) (Producer.split r) m (r 0) (low (r 2)) out) :
    Runs a a.base r m (r 0) (low (r 2)) out := by
  obtain ⟨k,ws,rs,writes,reads,done⟩ := tail
  refine ⟨k+4,ws,rs,writes,reads,?_⟩
  intro s events n
  change atWord a 0 _ _ _ = _
  rw [←Nat.add_assoc,h.split,branch,ite_eq_right valid,ite_eq_right small]
  exact done {s with flags:=some (low (r 2),63),wordFlags:=true,zero:=none} events n

-- These three writer equalities tie the final RET back to the outputs
-- used by the caller proof, including the clobbers and status writes.
structure Outputs (a : Image) : Prop where
  width : ∀ t m, Mapped.writer a 2 4 t m = some (emitted (change t 8 0x100000000) m 0x100000000)
  fine : ∀ t m, Mapped.writer a 17 3 t m = some (emitted t m 0)
  error : ∀ t m, Mapped.writer a 54 3 t m = some (emitted t m (t 10))

theorem width (h : Blocks a) (w : Outputs a) (bad : low (r 1) < low (r 2))
    (sent : Mapped.writer a 2 4 (Producer.split r) m = some out) :
    Runs a a.base r m (r 0) count out := by
  rw [w.width] at sent
  cases sent
  apply finish (i:=0) (k:=8)
  intro s events n
  rw [show n+8=n+4+4 by omega,h.split,branch,ite_eq_left bad,show n+4+2=n+2+4 by omega,h.width]

-- Rejecting in a long-only block would require the branch at word
-- seven to have gone both ways.
theorem tiny (h : Blocks a) (proof : Producer.Checked (Mapped.site a))
    {live kind} (valid : ¬low (r 1) < low (r 2)) (small : ¬63 < low (r 2))
    (miss : Producer.Rejected (Mapped.site a) r m live t kind) : kind = .short := by
  have wrong : (Mapped.site a).enter r m ≠ Batch.exit (a.pc 20) (Producer.split r) m := by
    rw [proof.cut,Producer.initial,ite_eq_right valid,ite_eq_right small]
    intro eq
    have addr := (Outcome.done.inj (Option.some.inj eq)).2.1
    have : 8 = 20 := pc_eq h (by decide) (by decide) addr
    contradiction
  cases kind
  · rfl
  all_goals exact False.elim (wrong miss.1.1)

variable {p : Mapped.Images} {l : Log} {lanes : Nat → Lanes.Values}

theorem complete (b : Blocks p.validator) (w : Outputs p.validator)
    (proof : Producer.Checked (Mapped.site p.validator))
    (small : ¬low (r 1) < low (r 2) → ¬63 < low (r 2)) (j : Judgment p r l lanes out) :
    Runs p.validator p.validator.base (Chain.entry (Mapped.program p) r)
      (Chain.stack r l.mem) (r 0) (if low (r 1) < low (r 2) then 0 else low (r 2)) out := by
  let x := Chain.entry (Mapped.program p) r
  have count : low (x 1) = low (r 1) := Calls.low_low _
  cases j with
  | width bad sent _ =>
    have e : low (x 1) < low (x 2) := by rw [count];exact bad
    exact width b w e sent
  | success t valid hit sent _ _ =>
    rw [ite_eq_right valid]
    have small := small valid
    have e : ¬low (x 1) < low (x 2) := by rw [count];exact valid
    rw [ite_eq_right small] at sent
    change Mapped.writer p.validator 17 3 _ _ = _ at sent
    rw [w.fine] at sent
    cases sent
    rcases hit with ⟨_,weak,_⟩|⟨wide,_⟩
    · refine enter b e small (replay b proof.short (i:=17) (by decide) weak.2 ?_)
      exact finish (k:=3) (i:=17) fun _ _ _ => b.fine _ _ _
    exact False.elim (small wide)
  | error t kind valid miss sent _ _ =>
    rw [ite_eq_right valid]
    have small := small valid
    have e : ¬low (x 1) < low (x 2) := by rw [count];exact valid
    have id := tiny b proof e small miss
    subst kind
    change Mapped.writer p.validator 54 3 _ _ = _ at sent
    rw [w.error] at sent
    cases sent
    refine enter b e small (replay b proof.short (i:=54) (by decide) miss.2 ?_)
    exact finish (k:=3) (i:=54) fun _ _ _ => b.error _ _ _

-- No callee oracle. The two BL handlers evaluate the complete linked
-- bodies. The caller, validator and updater have separate fuel meters.
def live (p : Mapped.Images) (r : Regs) (l : Log) (fuel : Nat) :=
  executeAll p (machine p.validator (fun _ => fuel)) r l 34

def Answer (p : Mapped.Images) (r : Regs) (l : Log) (out : Slot.Output)
    (events : List Event) (z : Option Outcome) :=
  let a : Log := ⟨out.stack,events ++ (start r l).events⟩
  (¬low (r 1) < low (r 2) ∧ Producer.All r l.mem ∧
    Success p r l.mem (stepIn p.caller out.r a) (loadArgs out.r a) z) ∨
  (∃ word, ((low (r 1) < low (r 2) ∧ word = 0x100000000) ∨
      (¬low (r 1) < low (r 2) ∧ Producer.Bad r l.mem word)) ∧
    Exterior r l.mem (Slot.put64 out.stack (r 3) word) ∧
    PacketView.Same r l.mem (Slot.put64 out.stack (r 3) word) ∧
    Final r word out.stack (Framed.read a (out.r 31+16)).events z)

def Covered (body : Nat → Direct.Body Log) (p : Mapped.Images) (r : Regs) (l : Log) :=
  ∃ k out writes reads, List.map Prod.fst writes = Slot.Output.writes out ∧
    out.writes = Slot.cells (Wrapper.base r+16) ∧ out.r 31 = Wrapper.base r ∧
    (∀ x ∈ reads, ¬low (r 1) < low (r 2) ∧ Within (r 0) (low (r 2)) x) ∧ ∀ n,
      let v := body (n+k)
      Responds p v r l out (history writes reads) ∧
      Answer p r l out (history writes reads) (executeAll p v r l 34)

def Checked (p : Mapped.Images) (r : Regs) (l : Log) :=
  Covered (fun n => machine p.validator (fun _ => n)) p r l

-- The provider chooses how to derive its execution. The same body
-- must establish the history and run in the caller's actual table.
theorem supply {body : Nat → Direct.Body Log} {k : Nat} {ws : List (Word × Word)} {rs : List Word}
    (j : Judgment p r l lanes out)
    (fields : out.writes = Slot.cells (Wrapper.base r+16))
    (sp : out.r 31 = Wrapper.base r) (addr : ws.map Prod.fst = out.writes)
    (safe : ∀ x ∈ rs, Within (r 0) (if low (r 1) < low (r 2) then 0 else low (r 2)) x)
    (responds : ∀ n, Responds p (body (n+k)) r l out (history ws rs)) : Covered body p r l := by
  refine ⟨k,out,ws,rs,addr,fields,sp,?_,?_⟩
  · intro x hx
    have range := safe x hx
    split at range
    · change (r 0).toNat ≤ x.toNat ∧ x.toNat+4 ≤ (r 0).toNat+0*4 at range
      omega
    · exact ⟨by assumption,range⟩
  intro n
  let v := body (n+k)
  have reply := responds n
  refine ⟨reply,?_⟩
  cases j with
  | success t valid hit sent all good => exact .inl ⟨valid,all,good v _ reply 0⟩
  | width bad sent no =>
    exact .inr ⟨_,.inl ⟨bad,rfl⟩,no.1,no.2.1,no.2.2 v _ reply (table p v) (by simp [table]) 3⟩
  | error t kind valid miss sent bad no =>
    exact .inr ⟨_,.inr ⟨valid,bad⟩,no.1,no.2.1,no.2.2 v _ reply (table p v) (by simp [table]) 3⟩

theorem publicCall (h : Verified p) (b : Blocks p.validator) (w : Outputs p.validator)
    (layout : Regions.Layout r) (small : ¬low (r 1) < low (r 2) → ¬63 < low (r 2)) :
    Checked p r l := by
  have proof : ∀ _ : ¬low (r 1) < low (r 2), Producer.All r l.mem → Ordinary r l.mem := by
    intro bad _ large
    have bound := small bad
    rw [BitVec.lt_def] at bound
    change ¬63 < (low (r 2)).toNat at bound
    omega
  obtain ⟨out,j,fields,sp⟩ := prepared h layout proof (fun _ _ => 0)
  obtain ⟨k,ws,rs,addr,safe,done⟩ := complete b w h.checker small j
  apply supply (k:=k) j fields sp addr safe
  intro n
  have ok := done {r:=r} (start r l).events n
  let s : State := {r:=Chain.entry (Mapped.program p) r}
  have run : atWord p.validator 0 s (start r l) (n+k) =
      some (.done out.r out.link ⟨out.stack,history ws rs ++ (start r l).events⟩) := ok
  change machine p.validator (fun _ => n+k) s (start r l) = _
  unfold machine
  unfold atWord at run
  rw [run]
  rfl

namespace Test
open Framed.Example

-- Poison the public output, keep distinct saved registers, and select
-- literal public observations without using either packet fold.
def sentinels (r : Regs) : Regs :=
  fun i => if i = 19 ∨ i = 20 ∨ i = 21 ∨ i = 22 ∨ i = 29 ∨ i = 30
    then 0x100000000+BitVec.ofNat 64 i else r i

def input (m : Memory) : Log := ⟨put (put (put m 1024 333) 1028 444) 92 0xFFFFFFFD,prior⟩

def raw (p : Mapped.Images) (r : Regs) (m : Memory) (fuel : Nat) (skip : Bool := false) :=
  let v := machine p.validator (fun _ => fuel)
  let f := if skip then fun dst => if dst = ↑p.validator.base then some v else none else table p v
  run p.caller f 0 {r:=sentinels r} (input m) 34

def extract (p : Mapped.Images) (r : Regs) (m : Memory) (fuel : Nat) (skip : Bool := false) :=
  match raw p r m fuel skip with
  | some (.done t pc a) =>
      if a.mem 92 == 0xFFFFFFFD && pc == 0x10000001e && t 0 == 0 && [19,20,21,22,29,30,31].all (fun i => t i == sentinels r i)
      then some (a.mem 1024,a.mem 1028,a.mem 140,a.mem 360,a.mem 364,a.mem 376,a.events.length)
      else none
  | _ => none

def small (p : Mapped.Images) :=
  extract p publicArgs ram 64 == some (0,0,7,99,99,99,89) &&
  (raw p publicArgs ram 63).isNone && (raw p publicArgs ram 64 true).isNone

def refused (p : Mapped.Images) (i : Nat) :=
  let m := put ram (100 + BitVec.ofNat 64 (4*i)) 5
  let result := some (BitVec.ofNat 64 i,2,0xfffffffe,99,99,99,40+i)
  extract p publicArgs m 64 == result && extract p publicArgs m 64 true == result

def invalid (p : Mapped.Images) :=
  let args := change publicArgs 2 12345
  extract p args ram 6 true == some (0,1,0xfffffffe,99,99,99,39) &&
  (raw p args ram 5).isNone && refused p 0 && refused p 4 && refused p 8

-- The validator reads the first two keys twice on the 65-key path.
def large (p : Mapped.Images) :=
  extract p args65 original65 1500 == some (0,0,1,2,64,2,315)

def threshold (p : Mapped.Images) :=
  let args := fun n => change (change publicArgs 1 (n+5)) 2 n
  let m := fun a : Word => if a = 100 then (0 : Word) else if a = 104 then 4 else 1
  let counts := fun n => (capture (raw p (args n) m 1500)).map fun z =>
    let b := 100+n*4
    (z.2.mem b,z.2.mem (b+4),z.2.mem (b+16))
  counts 0 == some (0,4,1) && counts 1 == some (5,1,1) &&
    counts 63 == some (2,62,2) && counts 64 == some (2,63,2) &&
    (capture (raw p (change publicArgs 1 9) ram 64 true)).map
      (fun z => (z.2.mem 1024,z.2.mem 1028,z.2.mem 140)) == some (0,2,0xfffffffe)

def readOrder (p : Mapped.Images) :=
  let x := Chain.entry (Mapped.program p) (sentinels args65)
  let l := input original65
  let startLog := start (sentinels args65) l
  let reads := [100,104] ++ (List.range 65).map (fun i => (100+4*i))
  let expected := (reads.map fun a => Event.read (BitVec.ofNat 64 a)).reverse
  match machine p.validator (fun _ => 1500) {r:=x} startLog with
  | some (_,_,z) => z.events == ([Event.write 4044 4,.write 4040 0,.write 4036 0,.write 4032 0] ++
      expected ++ startLog.events)
  | _ => false

def replace (a : Image) (i w : Nat) := {a with words:=a.words.set i w}

-- These are in-memory changes to the proof inputs only.
def faults (p : Mapped.Images) :=
  let test := fun q => (raw q publicArgs ram 64).isNone
  test {p with caller:=replace p.caller 13 0x94000000} &&
  test {p with caller:=replace p.caller 31 0x94000000} &&
  test {p with validator:=replace p.validator 19 0xd65f0260} &&
  test {p with updater:=replace p.updater 103 0xd65f0260}

end Test

end Returned
