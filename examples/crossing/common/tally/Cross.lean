-- @ref LLP 0049.017.014#chunk-contracts
import Pause
import Choice

namespace Cross
open Pause Route Lap Rows Groups

def block (a : Image) := a.code 0 a.words.length
def policy (a : Image) := Envelope.observe [a.pc 41, a.pc 100]
def stops (a : Image) := [a.pc 7,a.pc 22,a.pc 30,a.pc 87]

def mark (a : Image) (i : Nat) (s : State) (l : Log) : Point Log := ⟨a.pc i,s,l⟩

def flag (s : State) (u v : Word) : State :=
  {s with flags := some (u,v),wordFlags := true,zero := none}

def expect (a : Image) (s : State) (l : Log) :=
  let r := s.r
  let at8 := flag s (low (r 1)) 8
  let ordinary := fun u =>
    if (low (r 3) == 0) != false then some (mark a 100 u l)
    else if low (r 1) < 8 then some (mark a 87 at8 l) else some (mark a 30 at8 l)
  let w := flag s (low (r 1)) 64
  let y := flag w (low (r 5)) (low (r 3))
  let t := flag {y with r := Choice.compare r} (low (r 5)) (low (r 4))
  let z := flag t (low (t.r 8)) 3
  if low (r 1) < 64 then ordinary w
  else if low (r 5) < low (r 3) then
    if low (r 5) = low (r 4) then some (mark a 7 t l)
    else if low (r 4) < low (r 5) then
      if 3 < low (Choice.compare r 8) then some (mark a 30 z l) else some (mark a 22 z l)
    else some (mark a 30 t l)
  else ordinary y

def Arrive (a : Image) := ∀ s l, (mark a 1 s l).run (block a)
    (before (policy a) (stops a)) (9+1) = expect a s l

def cell (a : Image) (r : Regs) (l : Log) :=
  let k := low (l.mem (effective r 0))
  let u := if low k < low (r 3) then low k else 0
  let b := r 2 + low u*4
  let v := low (low (l.mem b)+1)
  let t := change (change (change (change r 11 k) 11 u) 12 (low (l.mem b))) 12 v
  Segment.endAt (a.pc 41) t ⟨put l.mem b (low v),.write b (low v):: .read b:: .read (effective r 0)::l.events⟩

def tail (a : Image) (r : Regs) (l : Log) :=
  if low (r 1) < low (r 10) then Segment.endAt (a.pc 100) r l else cell a r l

def atGuard (a : Image) (s : State) (l : Log) :=
  let r := init s.r
  mark a 34 (flag {s with r := r} (low (r 10)) (low (r 1))) l

def Prepare (a : Image) := ∀ s l, (mark a 30 s l).run (block a)
    (before (policy a) [a.pc 34]) (4+1) = some (atGuard a s l)

def Continue (a : Image) := ∀ s l n, (atGuard a s l).run (block a) (policy a) (n+8) =
    tail a (init s.r) l

-- Incoming X8 and condition codes may differ. The next four words
-- overwrite them. At word 34 those flags are live.
theorem overwrite (r : Regs) : init (Choice.compare r) = init r := by
  unfold init Choice.compare
  have same : change r 8 (low (r 5-r 4)) 1 = r 1 := rfl
  have base : change r 8 (low (r 5-r 4)) 0 = r 0 := rfl
  rw [same,base,change_twice]

-- All arithmetic routes to word 30, even if the incoming extrema are
-- reversed or out of range. Only Rights is needed for this first write.
def Takes (r : Regs) :=
  ¬low (r 1) < 8 ∧
  if low (r 1) < 64 then low (r 3) ≠ 0
  else if low (r 5) < low (r 3) then
    low (r 5) ≠ low (r 4) ∧ (low (r 4) < low (r 5) → 3 < low (r 5-r 4))
  else low (r 3) ≠ 0

theorem expected {a} {s : State} {l} (h : Takes s.r) :
    ∃ t, expect a s l = some (mark a 30 t l) ∧ init t.r = init s.r := by
  obtain ⟨large,which⟩ := h
  unfold expect
  dsimp only
  by_cases short : low (s.r 1) < 64
  · rw [ite_eq_left short] at which
    rw [ite_eq_left short]
    simp only [ite_eq_right large]
    rw [ite_eq_right (by simp;exact which)]
    exact ⟨_,rfl,rfl⟩
  rw [ite_eq_right short] at which ⊢
  by_cases valid : low (s.r 5) < low (s.r 3)
  · rw [ite_eq_left valid] at which ⊢
    obtain ⟨ne,gap⟩ := which
    simp only [flag,ite_eq_right ne]
    split
    · next lt =>
      have less : 3 < low (Choice.compare s.r 8) := by
        change 3 < low (low (s.r 5-s.r 4))
        rw [Calls.low_low];exact gap lt
      rw [ite_eq_left less]
      exact ⟨_,rfl,overwrite s.r⟩
    · exact ⟨_,rfl,overwrite s.r⟩
  rw [ite_eq_right valid] at which ⊢
  simp only [ite_eq_right large]
  rw [ite_eq_right (by simp;exact which)]
  exact ⟨_,rfl,rfl⟩

theorem merge {a} {s : State} {l} (arrived : Arrive a) (h : Takes s.r) :
    ∃ t, (mark a 1 s l).run (block a) (before (policy a) (stops a)) (9+1) =
        some (mark a 30 t l) ∧ init t.r = init s.r := by
  rw [arrived]
  exact expected h

theorem expectedRoute {a : Image} (s : State) (l : Log) :
    (expect a s l).map Point.pc = some (a.pc 30) ↔ Takes s.r := by
  constructor
  · intro hit
    have gap : low (Choice.compare s.r 8) = low (s.r 5-s.r 4) := Calls.low_low _
    simp only [expect,flag,gap,bne_iff_ne,ne_eq,Bool.not_eq_false,beq_iff_eq] at hit
    unfold Takes
    by_cases short : low (s.r 1) < 64
    · rw [ite_eq_left short] at hit ⊢
      split at hit <;> try solve | simp [mark,Image.pc] at hit
      split at hit <;> try solve | simp [mark,Image.pc] at hit
      exact ⟨by assumption,by assumption⟩
    rw [ite_eq_right short] at hit ⊢
    refine ⟨fun lt => short (Nat.lt_trans lt (by decide : 8 < 64)),?_⟩
    by_cases valid : low (s.r 5) < low (s.r 3)
    · rw [ite_eq_left valid] at hit ⊢
      split at hit <;> try solve | simp [mark,Image.pc] at hit
      refine ⟨by assumption,?_⟩
      intro lt
      rw [ite_eq_left lt] at hit
      split at hit <;> first | assumption | simp [mark,Image.pc] at hit
    rw [ite_eq_right valid] at hit ⊢
    split at hit <;> first | assumption | simp [mark,Image.pc] at hit
  · intro h
    obtain ⟨_,eq,_⟩ := expected (a:=a) (s:=s) (l:=l) h
    rw [eq];rfl

theorem routes {a : Image} (arrive : Arrive a) (s : State) (l : Log) :
    ((mark a 1 s l).run (block a) (before (policy a) (stops a)) (9+1)).map Point.pc =
        some (a.pc 30) ↔ Takes s.r := by
  rw [arrive];exact expectedRoute s l

theorem combined {a : Image} (arrive : Arrive a) (prepare : Prepare a) (go : Continue a)
    {s : State} (h : Takes s.r) (l : Log) :
    Meets (block a) (policy a) (mark a 1 s l) 21 (· = cell a (init s.r) l) := by
  obtain ⟨t,edge,eq⟩ := merge (l:=l) arrive h
  refine link (rest:=12) edge (link (rest:=8) (prepare t l) ?_)
  intro n
  change (atGuard a t l).run _ _ _ = _
  rw [go,eq,tail,ite_eq_right]
  exact h.1

open Envelope Scatter

def Commit (a : Image) (r : Regs) (l : Log) (out : Option Outcome) :=
  let after := Segment.event r l.mem 0
  Within (r 0) (low (r 1)) (addr (r 0) 0) ∧
  Within (r 2) (low (r 3)) (projectTargets r l.mem 0) ∧
  Snapshot (projectTargets r l.mem) r after.mem ∧
  ∃ t, out = Segment.endAt (a.pc 41) t ⟨after.mem,after.events ++ l.events⟩ ∧
    Keep r t ∧ Rights t after.mem

theorem transaction {a : Image} (arrive : Arrive a) (prepare : Prepare a) (go : Continue a)
    {s : State} {l : Log} (h : Takes s.r) (ok : Rights s.r l.mem) :
    Meets (block a) (policy a) (mark a 1 s l) 21 (Commit a s.r l) := by
  intro spare
  have exec := combined arrive prepare go h l spare
  change _ = _ at exec
  rw [exec]
  have large : 0 < (low (s.r 1)).toNat := Nat.lt_of_lt_of_le (by decide : 0 < 8) (Nat.le_of_not_lt h.1)
  obtain ⟨keys,bins,after,snap⟩ := Segment.single ok large
  let r := s.r
  let k := data l.mem (r 0) 0
  let b := r 2+k*4
  let t := change (change (init r) 11 k) 12 (low (low (l.mem b)+1))
  have valid : k < low (r 3) := ok.valid 0 large
  have keep : Keep r t := by
    intro i hi
    simp [t,init,change,show i ≠ 8 by omega,show i ≠ 9 by omega,
      show i ≠ 10 by omega,show i ≠ 11 by omega,show i ≠ 12 by omega]
  refine ⟨keys,bins,snap,t,?_,keep,Segment.live (fun i lt => keep i (.inl (by omega))) after⟩
  have place : effective (init r) 0 = addr (r 0) 0 := location (a:=a) (initial r).pointer
  unfold cell
  rw [place]
  change low (l.mem (addr (r 0) 0)) < low (init s.r 3) at valid
  simp only [Calls.low_low,ite_eq_left valid,change_twice]
  rfl

namespace Checks

def start (count : Word) : State :=
  {r := fun i => match i with
    | 0 => 100
    | 1 => count
    | 2 => 512
    | 3 => 5
    | 4 => 0
    | 5 => 4
    | _ => 99
   zero := some true}

def prior : Log :=
  ⟨fun b => if b == 100 then 1 else if b == 104 then 4 else if b == 516 then 0xffffffff else 0,
   [.read 856]⟩

-- Both predecessors admit actual storage and a nonempty history.
theorem fits (n : Word) (small : (low n).toNat ≤ 64) : Rights (start n).r prior.mem := by
  have fit : Fits 100 (low n) := by
    change 100 + (low n).toNat * 4 ≤ 2^64
    omega
  refine ⟨fit,by change Fits 512 (low 5); unfold Fits; decide,?_,?_⟩
  · change 100 + (low n).toNat * 4 ≤ 512
    omega
  intro i h
  have inside := (offset fit h).2
  change (100 + i*4 : Word).toNat + 4 ≤ 100 + (low n).toNat*4 at inside
  have off : (100 + i*4 : Word) ≠ 516 := by
    intro bad
    rw [bad] at inside
    change 516 + 4 ≤ _ at inside
    omega
  change low (prior.mem (100+i*4)) < low 5
  simp only [prior,beq_iff_eq,ite_eq_right off]
  split
  · decide
  split <;> decide

theorem witnesses : (Takes (start 8).r ∧ Rights (start 8).r prior.mem) ∧
    (Takes (start 64).r ∧ Rights (start 64).r prior.mem) := by
  refine ⟨⟨?_,fits 8 (by decide)⟩,⟨?_,fits 64 (by decide)⟩⟩ <;>
    unfold Takes <;> decide

def alter (i : Nat) : State := {start 64 with r := change (start 64).r i 5}

theorem extras : (Takes (alter 4).r ∧ Rights (alter 4).r prior.mem) ∧
    (Takes (alter 5).r ∧ Rights (alter 5).r prior.mem) := by
  have ok := witnesses.2.2
  refine ⟨⟨?_,stable ok 4 5 (by decide)⟩,⟨?_,stable ok 5 5 (by decide)⟩⟩ <;>
    unfold Takes <;> decide

-- Existing exits are barriers, even when the original policy declines to
-- stop. Resumption reconsidering that decision may execute another step.
def barrier (stop : Bool) : Policy Unit Nat where
  fetch _ _ := some (.ret 0)
  call _ _ _ _ := none
  exits := [0]
  canStop _ := stop
  obs _ _ _ := some 7
  done _ _ _ := some 9

theorem declined :
    let x : Point Unit := ⟨0,start 8,()⟩
    let more : Code := [(0,0),(4,0)]
    let go := {barrier false with fetch := fun pc _ => if pc == 0 then some (.jump 4) else some (.ret 0)}
    Meets more go x 2 (· = some 9) := by
  intro x more go
  exact link (p:=go) (x:=x) (y:=x) (stops:=[4]) (fuel:=0) (rest:=2)
    (by rfl) (by intro; rfl)

def respects : Bool :=
  let c : Code := [(0,0)]
  let x : Point Unit := ⟨0,start 8,()⟩
  let test := fun b => (x.run c (before (barrier b) [4]) 1).map Point.pc == some 0
  let ret := {barrier true with exits := []}
  let read := {ret with fetch := fun _ _ => some (.byte 0 1)}
  let go := {barrier false with fetch := fun pc _ => if pc == 0 then some (.jump 4) else some (.ret 0)}
  let more : Code := [(0,0),(4,0)]
  let later := (x.run more (before go [4,4]) 2).map Point.pc
  let straight := x.run more go 2
  let first := (x.run c (before ret [0,0]) 1).map Point.pc
  let suffix := (x.run more (before {go with exits := []} [4,4]) 2).map Point.pc
  first == some 0 && later == some 0 && straight == some 9 && suffix == some 4 &&
    test true && test false && x.run c (barrier true) 1 == some 7 &&
    x.run c (barrier false) 1 == some 9 &&
    (x.run c (before ret [4]) 4).isNone && (x.run c (before read [4]) 4).isNone

def summary (out : Option Outcome) :=
  match out with
  | some (.done t pc l) => some (pc,l.events,t 8,l.mem 512,l.mem 516)
  | _ => none

def run (a : Image) (count : Word) (n : Nat) :=
  summary ((mark a 1 (start count) prior).run (block a) (policy a) n)

def reached (a : Image) (count : Word) (k : Nat) :=
  ((mark a 1 (start count) prior).run (block a) (before (policy a) (stops a)) k).map
    (fun y => (y.pc,y.s.r 8,y.s.flags,y.s.zero,y.data.events))

def strong (a : Image) :=
  reached a 8 6 == some (a.pc 30,99,some (8,8),none,prior.events) &&
    reached a 64 10 == some (a.pc 30,4,some (4,3),none,prior.events) &&
    (reached a 64 9).isNone

def trace (a : Image) (k : Word) :=
  let size := low k >>> 3
  run a k 21 == some (BitVec.ofNat 64 (a.pc 41),
    [.write 516 0,.read 516,.read 100,.read 856],size,0,0) &&
    run a k 55 == run a k 21

def alternatives (a : Image) :=
  let runs := fun i u =>
    let s := start 64
    let t := {s with r := change s.r i u}
    let hit := (mark a 1 t prior).run (block a) (before (policy a) (stops a)) 10
    (hit.map Point.pc, summary ((mark a 1 t prior).run (block a) (policy a) 21))
  let want := (some (a.pc 30),run a 64 21)
  (runs 3 0).1 == some (a.pc 100) && (runs 1 7).1 == some (a.pc 87) &&
    runs 4 5 == want && runs 5 5 == want && (runs 4 4).1 == some (a.pc 7) &&
    (runs 4 1).1 == some (a.pc 22) && (run a 64 20).isNone

def live (a : Image) :=
  let guard := atGuard a (start 64) prior
  let runTail := fun s => summary (execute (block a) (policy a) 8 guard.pc s guard.data)
  runTail guard.s == run a 64 21 && (runTail {guard.s with flags := none}).isNone &&
    runTail {guard.s with flags := some (8,7)} ==
      some (BitVec.ofNat 64 (a.pc 100),prior.events,8,0,0xffffffff)

def changed (a : Image) :=
  -- Word 33 now compares the entry limit with itself, permitting a short
  -- group. Word 36 compares the first key with itself and redirects the
  -- increment to bin zero. No altered executable is created or run.
  let bad := {a with words := a.words.set 36 0x6b0b017f}
  let wrong := {a with words := a.words.set 33 0x6b0a015f}
  let step := fun b => summary ((mark b 30 (start 7) prior).run (block b) (policy b) 12)
  step a == some (BitVec.ofNat 64 (a.pc 100),prior.events,0,0,0xffffffff) &&
    step wrong == some (BitVec.ofNat 64 (a.pc 41),[.write 516 0,.read 516,.read 100,.read 856],0,0,0) &&
    run bad 64 21 == some (BitVec.ofNat 64 (a.pc 41),
      [.write 512 1,.read 512,.read 100,.read 856],8,1,0xffffffff)

end Checks
end Cross
