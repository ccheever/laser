-- @ref LLP 0049.017.014#chunk-contracts
import Walking
import Cross
import Span

namespace Bulk
open Route Pause Lap Rows Walking Cycle

def visit (a : Image) (j : Nat) (s : State) (l : Log) :=
  let r := s.r
  let u := effective r j
  let key := low (l.mem u)
  let use := if low key < low (r 3) then low key else 0
  let b := r 2 + low use*4
  let v := low (low (l.mem b)+1)
  let t := change (change (change (change r 11 key) 11 use) 12 (low (l.mem b))) 12 v
  mark a (chunk (j+1)) (Cross.flag {s with r := t} (low key) (low (r 3)))
    ⟨put l.mem b (low v),.write b (low v):: .read b:: .read u::l.events⟩

def after (s : State) := Cross.flag {s with r := Groups.advance s.r} (low (s.r 8)) 1

def front (a : Image) (s : State) (l : Log) :=
  let t := Cross.flag s (low (s.r 10)) (low (s.r 1))
  if low (s.r 1) < low (s.r 10) then some (mark a 100 t l) else some (mark a 35 t l)

def back (a : Image) (s : State) (l : Log) :=
  if low (s.r 8) = 1 then some (mark a 87 (after s) l) else some (mark a 33 (after s) l)

-- All obligations are evaluated on one block of linked words. Keep
-- the short miss adjacent to the successful probe in each equation.
def At (a : Image) (i : Nat) (cuts : List Nat) (cost : Nat) (s : State) (l : Log)
    (arrives misses : Option (Point Log)) :=
  (probe a .k i cuts (cost+1) s l, probe a .k i cuts cost s l) = (arrives, misses)

def Cell (a : Image) (j : Nat) := ∀ s l, At a (chunk j) [chunk (j+1)] 6 s l
    (some (visit a j s l)) none

structure Blocks (a : Image) : Prop where
  init : ∀ s l, At a 30 [33] 3 s l (some (mark a 33 {s with r := Groups.init s.r} l)) none
  guard : ∀ s l, At a 33 [35] 2 s l (front a s l)
    (if low (s.r 1) < low (s.r 10) then none else none)
  exit : ∀ s l, At a 83 [33,87] 4 s l (back a s l)
    (if low (s.r 8) = 1 then none else none)
  cells : ∀ j : Fin 8, Cell a j.val

variable {a : Image} {s : State} {l input : Log} {r : Regs} {i j : Nat}

theorem measuredAt {cuts : List Nat} {n : Nat} {y : Point Log}
    (h : At a i cuts n s l (some y) none) (pos : 0 < n) :
    Edge (code a) (policy a .k) (mark a i s l) y n :=
  measured (cuts:=cuts.map a.pc) pos (Prod.mk.inj h)

-- The meaning of a partially executed fold is what remains to do.
-- Do not erase the old log when carrying this fact to the next block.
structure Pending (r : Regs) (input : Log) (used : Nat) (l : Log) : Prop where
  rights : Rights r l.mem
  law : walk r (len r-used) l = walk r (len r) input

theorem more (h : Pending r input i l) (room : i < len r) :
    Pending r input (i+1) (push r i l) := by
  refine ⟨(Segment.single h.rights (i:=i) room).2.2.1,?_⟩
  have eq := h.law
  rw [show len r-i=len r-(i+1)+1 by omega,walk,show len r-(len r-(i+1)+1)=i by omega] at eq
  exact eq

def Row (a : Image) (r : Regs) (input : Log) (i : Nat) (start : Regs)
    (j : Nat) (x : Point Log) :=
  x.pc = a.pc (chunk j) ∧ (Rows.cells a).frame start x.s.r ∧ Pending r input (i*8+j) x.data

theorem cellStep (v : Blocks a) {q : Regs} (ready : Groups.Ready r i q)
    (space : (i+1)*8 ≤ len r) (j : Nat) (bound : j < 8) (x : Point Log)
    (h : Row a r input i q j x) :
    ∃ y, Edge (code a) (policy a .k) x y 6 ∧ Row a r input i q (j+1) y := by
  obtain ⟨pc,s,l⟩ := x
  obtain ⟨eq,frame,soFar⟩ := h
  change pc = _ at eq
  subst pc
  change (Rows.cells a).frame q s.r at frame
  change Pending r input (i*8+j) l at soFar
  refine ⟨visit a j s l,measuredAt (v.cells ⟨j,bound⟩ s l) (by decide),rfl,?_,?_⟩
  · intro d left right
    simp only [visit,mark,Cross.flag,change,beq_iff_eq,ite_eq_right left,ite_eq_right right]
    exact frame d left right
  have pos : i*8+j < len r := by omega
  have ptr : effective s.r j = Envelope.addr (r 0) (i*8+j) := by
    have here : (Rows.cells a).ready (i*8) s.r := by
      change s.r 9 = Envelope.addr (s.r 0) (i*8) + 16
      rw [frame 9 (by decide) (by decide),frame 0 (by decide) (by decide),ready.pointer]
    rw [Rows.location here,frame 0 (by decide) (by decide),ready.keep 0 (by decide)]
  have valid : low (l.mem (Envelope.addr (r 0) (i*8+j))) < low (r 3) := by
    apply soFar.rights.valid
    rw [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (Nat.lt_trans pos (low (r 1)).isLt)]
    exact pos
  have base : s.r 2 = r 2 := (frame 2 (by decide) (by decide)).trans (ready.keep 2 (by decide))
  have size : s.r 3 = r 3 := (frame 3 (by decide) (by decide)).trans (ready.keep 3 (by decide))
  have log : (visit a j s l).data = push r (i*8+j) l := by
    simp only [visit,mark,ptr,base,size,Calls.low_low,ite_eq_left valid,push,Segment.event]
    rfl
  rw [log]
  exact more soFar pos

def atGroup (a : Image) (r : Regs) (input : Log) (i : Nat) (x : Point Log) :=
  Pending r input (i*8) x.data ∧
    if i < len r / 8 then x.pc = a.pc 33 ∧ Groups.Ready r i x.s.r
    else x.pc = a.pc 87 ∧ Groups.Keep r x.s.r

theorem groupStep (v : Blocks a) (i : Nat) (todo : i < len r / 8)
    (x : Point Log) (h : atGroup a r input i x) :
    ∃ z, Edge (code a) (policy a .k) x z 54 ∧ atGroup a r input (i+1) z := by
  obtain ⟨pc,s,l⟩ := x
  obtain ⟨acc,here⟩ := h
  rw [ite_eq_left todo] at here
  obtain ⟨eq,ready⟩ := here
  change pc = _ at eq
  subst pc
  change Groups.Ready r i s.r at ready
  change Pending r input (i*8) l at acc
  have guard : ¬low (s.r 1) < low (s.r 10) := by
    rw [BitVec.lt_def,ready.keep 1 (by decide),ready.stop]
    unfold len at todo
    omega
  let y := mark a 35 (Cross.flag s (low (s.r 10)) (low (s.r 1))) l
  have gate : Edge (code a) (policy a .k) (mark a 33 s l) y 2 := by
    have e := v.guard s l
    rw [front,ite_eq_right guard,ite_eq_right guard] at e
    exact measuredAt e (by decide)
  have start : Row a r input i s.r 0 y := ⟨rfl,fun _ _ _ => rfl,acc⟩
  obtain ⟨⟨pc,t,m⟩,run,stop,frame,afterRows⟩ := span (Row a r input i s.r)
    (cellStep v ready (by omega)) start (by decide)
  change pc = a.pc 83 at stop
  subst pc
  change (Rows.cells a).frame s.r t.r at frame
  change Pending r input (i*8+8) m at afterRows
  rw [show i*8+8=(i+1)*8 by omega] at afterRows
  have count : (low (t.r 8)).toNat = len r / 8 - i := by
    rw [frame 8 (by decide) (by decide)]
    exact ready.remaining
  have backLink := v.exit t m
  by_cases last : i+1 < len r / 8
  · have ne : low (t.r 8) ≠ 1 := by
      intro bad;rw [bad] at count;change 1 = _ at count;omega
    rw [back,ite_eq_right ne,ite_eq_right ne] at backLink
    refine ⟨_,(gate.thenDo run).thenDo (rest:=4) (measuredAt backLink (by decide)),afterRows,?_⟩
    rw [ite_eq_left last]
    exact ⟨rfl,Groups.again ready frame last⟩
  · have done : low (t.r 8) = 1 := by
      apply BitVec.eq_of_toNat_eq;rw [count];change _ = 1;omega
    rw [back,ite_eq_left done,ite_eq_left done] at backLink
    refine ⟨_,(gate.thenDo run).thenDo (rest:=4) (measuredAt backLink (by decide)),afterRows,?_⟩
    rw [ite_eq_right last]
    exact ⟨rfl,Groups.moved ready frame⟩

def rest (r : Regs) := setupCost r + bill .k (leftover r)
def cost (r : Regs) := 3 + len r / 8 * 54 + rest r

def delivered (a : Image) (r : Regs) (input : Log) (out : Outcome) :=
  ∃ t, out = .done t (BitVec.ofNat 64 (a.pc 100)) (walk r (len r) input) ∧ Groups.Keep r t

theorem remainder (v : Kernel a) (acc : Pending r input (len r/8*8) l)
    (same : Groups.Keep r s.r) :
    Solves (code a) (policy a .k) (mark a 87 s l) (rest r) (delivered a r input) := by
  have live : Segment.Live r s.r := fun d small => same d (by omega)
  have rem : leftover s.r = len r-(len r/8*8) := by
    unfold leftover len; rw [live 1 (by decide)];omega
  have clock : rest r = setupCost s.r + bill .k (leftover s.r) := by
    unfold rest setupCost leftover len
    rw [live 1 (by decide)]
  rw [clock]
  obtain ⟨pos,short,ok⟩ := Walking.tail (s:=s) (l:=l) v (Segment.live live acc.rights)
  refine ⟨pos,short,?_⟩
  intro spare
  obtain ⟨z,hit,⟨t,eq,frame⟩,_⟩ := ok spare
  rw [sameWalk live,rem,acc.law] at eq
  exact ⟨z,hit,t,eq,fun j h => (frame j (by omega)).trans (same j h)⟩

-- The entry can carry any live flags, including a stale comparison
-- from dispatch. The group guard replaces them before use.
theorem grouped (v : Blocks a) (vk : Kernel a) (ok : Rights r l.mem)
    (many : 8 ≤ len r) (init : Groups.init s.r = Groups.init r) :
    Solves (code a) (policy a .k) (mark a 30 s l) (cost r) (delivered a r l) := by
  let t := {s with r := Groups.init s.r}
  have openGroup : Edge (code a) (policy a .k) (mark a 30 s l) (mark a 33 t l) 3 :=
    measuredAt (v.init s l) (by decide)
  have groups : 0 < len r/8 := by omega
  have start : atGroup a r l 0 (mark a 33 t l) := by
    refine ⟨⟨ok,rfl⟩,?_⟩
    rw [ite_eq_left groups]
    refine ⟨rfl,?_⟩
    change Groups.Ready r 0 (Groups.init s.r)
    rw [init];exact Groups.initial _
  obtain ⟨⟨pc,u,m⟩,all,acc,stop⟩ := span (atGroup a r l) (groupStep v) start groups
  rw [ite_eq_right (Nat.lt_irrefl _)] at stop
  obtain ⟨eq,kept⟩ := stop
  change pc = a.pc 87 at eq
  subst pc
  exact Cycle.prepend (openGroup.thenDo all)
    (remainder (s:=u) (l:=m) vk acc kept) (fun _ done => done)

-- The entry policy has only one old exit. Word 41 is an internal
-- instruction now. Check the dispatch again on this policy.
def Entry (a : Image) := ∀ s l, (mark a 1 s l).run (code a)
    (before (policy a .k) (Cross.stops a)) (9+1) = Cross.expect a s l

def Uses (r : Regs) := len r < 8 ∨ Cross.Takes r

theorem zeroBins (ok : Rights r l.mem) (empty : low (r 3) = 0) : len r = 0 := by
  apply Nat.eq_zero_of_not_pos
  intro pos
  have bad := ok.valid 0 (by rw [BitVec.lt_def];exact pos)
  rw [empty] at bad
  exact Nat.not_lt_zero _ bad

theorem below (ok : Rights r l.mem) (small : len r < 64) : Uses r := by
  by_cases tiny : len r < 8
  · exact .inl tiny
  refine .inr ⟨tiny,?_⟩
  have lt : low (r 1) < 64 := small
  rw [ite_eq_left lt]
  exact fun h => tiny (by rw [zeroBins ok h];decide)

def reaches (a : Image) (r : Regs) (l : Log) (out : Option Outcome) :=
  ∃ z, out = some z ∧ delivered a r l z

theorem classified (e : Entry a) (ok : Rights s.r l.mem) :
    let pc := ((mark a 1 s l).run (code a)
      (before (policy a .k) (Cross.stops a)) (9+1)).map Point.pc
    (pc = some (a.pc 87) ∨ pc = some (a.pc 100) ∨ pc = some (a.pc 30)) ↔ Uses s.r := by
  rw [e]
  dsimp only
  rw [Cross.expectedRoute]
  by_cases tiny : len s.r < 8
  · have lt : low (s.r 1) < 8 := tiny
    have small : low (s.r 1) < 64 := Nat.lt_trans tiny (by decide : 8 < 64)
    simp only [Cross.expect,ite_eq_left small,ite_eq_left lt]
    split
    · exact ⟨fun _ => .inl tiny,fun _ => .inr (.inl rfl)⟩
    · exact ⟨fun _ => .inl tiny,fun _ => .inl rfl⟩
  have many : ¬low (s.r 1) < 8 := tiny
  have bins : low (s.r 3) ≠ 0 := fun h => tiny (by rw [zeroBins ok h];decide)
  have go : ¬((low (s.r 3) == 0) != false) = true := by simp;exact bins
  refine ⟨?_,fun h => .inr (.inr (h.resolve_left tiny))⟩
  rintro (hit|hit|h)
  · simp only [Cross.expect,ite_eq_right many,ite_eq_right go] at hit
    repeat' split at hit
    all_goals simp [Cross.mark,Image.pc] at hit
  · simp only [Cross.expect,ite_eq_right many,ite_eq_right go] at hit
    repeat' split at hit
    all_goals simp [Cross.mark,Image.pc] at hit
  · exact .inr h

-- The amount due after the dispatch, including the final observation.
def due (r : Regs) :=
  if len r < 8 then if low (r 3) = 0 then 1 else rest r else cost r

def completed (a : Image) (s : State) (l : Log) :=
  ∃ used, used ≤ 9 ∧ Solves (code a) (policy a .k) (mark a 1 s l)
    (used+due s.r) (delivered a s.r l)

theorem tiny (e : Entry a) (vk : Kernel a) (ok : Rights s.r l.mem) (short : len s.r < 8) :
    completed a s l := by
  have lt : low (s.r 1) < 8 := short
  have small : low (s.r 1) < 64 := Nat.lt_trans short (by decide : 8 < 64)
  have route := e s l
  simp only [Cross.expect,ite_eq_left small,ite_eq_left lt,
    show ((low (s.r 3) == 0) != false) = true ↔ low (s.r 3) = 0 by simp] at route
  unfold completed
  simp only [due,ite_eq_left short]
  by_cases h : low (s.r 3) = 0
  · rw [ite_eq_left h] at route ⊢
    refine Cycle.resume (fuel:=9) (post:=delivered a s.r l) route ?_
    refine ⟨by decide,rfl,?_⟩
    intro n
    refine ⟨_,vk.stop _ _ _,_,?_,fun _ _ => rfl⟩
    rw [zeroBins ok h]; rfl
  · rw [ite_eq_right h] at route ⊢
    have z : len s.r/8 = 0 := by omega
    have start : Pending s.r l (len s.r/8*8) l := by rw [z];exact ⟨ok,rfl⟩
    exact Cycle.resume (fuel:=9) route
      (remainder (s:=Cross.flag s (low (s.r 1)) 8) vk start (fun _ _ => rfl))

theorem complete (e : Entry a) (v : Blocks a) (vk : Kernel a)
    (ok : Rights s.r l.mem) (uses : Uses s.r) :
    completed a s l := by
  rcases uses with short | takes
  · exact tiny e vk ok short
  obtain ⟨t,route,init⟩ := Cross.expected (a:=a) (s:=s) (l:=l) takes
  have hit := (e s l).trans route
  have big : ¬len s.r < 8 := takes.1
  unfold completed
  simp only [due,ite_eq_right big]
  exact Cycle.resume (fuel:=9) hit (grouped (s:=t) v vk ok (Nat.le_of_not_lt big) init)

theorem through (e : Entry a) (v : Blocks a) (vk : Kernel a)
    (ok : Rights s.r l.mem) (uses : Uses s.r) :
    Meets (code a) (policy a .k) (mark a 1 s l) (9+due s.r) (reaches a s.r l) := by
  obtain ⟨used,le,_,_,go⟩ := complete (s:=s) (l:=l) e v vk ok uses
  intro spare
  rw [show spare+(9+due s.r) = spare+(9-used)+(used+due s.r) by omega]
  exact go _

-- Compare the two complete ordinary updates. The caller of the K
-- fragment still has the result store and epilogue to execute.
open Scatter

def Matches (a b : Image) :=
  ∀ (s t : State) (l : Log), Arguments s.r t.r → Rights s.r l.mem →
    Uses s.r → ∀ u v,
    let n := len s.r
    let trace := walk s.r n l
    let keys := projectTargets s.r l.mem
    capture (krun a (mark a 1 s l) (u+(9+due s.r))) =
      some (BitVec.ofNat 64 (a.pc 100),trace) ∧
    capture (orun b (mark b 0 t l) (v+(1+bill .other (len t.r)))) =
      some (t.r 30,trace) ∧
    Rights s.r trace.mem ∧ Snapshot keys s.r trace.mem ∧
    Result keys 0 n l.mem trace.mem ∧ trace.events.length = 3*n+l.events.length

theorem matchUpdates {b} (e : Entry a) (v : Blocks a) (vk : Kernel a) (vo : Other b) :
    Matches a b := by
  intro s t l args ok uses u w
  obtain ⟨_,h,⟨q,rfl,_⟩⟩ := through (s:=s) (l:=l) e v vk ok uses u
  obtain ⟨_,j,⟨f,rfl,_⟩,_⟩ := (peer (s:=t) (l:=l) vo (args.preserve ok)).2.2 w
  have right : len t.r = len s.r := by unfold len;rw [args.size]
  dsimp only [krun,orun]
  rw [h,j]
  simp only [capture,right,sameUpdates args,destination,true_and]
  have all := accounting (targets:=projectTargets s.r l.mem) ok (fun _ _ => rfl) (Nat.le_refl _)
  rwa [Nat.sub_self] at all

-- Oracle independent of walk, group boundaries, and the address formula
-- used by the verifier. Keys alternate between 0 and 4 and both bins wrap.
namespace Samples
open Walking.Checks

def source (n : Nat) (tag : Word) : State :=
  {Walking.Checks.input n tag with r := fun i => match i with
   | 3 => 5
   | 4 => 0
   | 5 => 4
   | _ => (Walking.Checks.input n tag).r i}

def data : Log :=
  ⟨fun p => if p == 2048 || p == 2064 then 0xfffffffe
    else if p < 2048 && p.toNat % 8 == 0 then 4 else 0,[.read 2784]⟩

def view (out : Option Outcome) :=
  (capture out).map fun (pc,l) => (pc,l.events,l.mem 2048,l.mem 2064,l.mem 2052)

def oracle (pc : Word) (n : Nat) :=
  let events := (List.range n).reverse.flatMap fun i =>
    let addr := if i%2 == 0 then 2048 else 2064
    [Event.write addr (valueAt (i/2+1)),.read addr,.read (BitVec.ofNat 64 (100+4*i))]
  some (pc,events ++ [.read 2784],valueAt ((n+1)/2),valueAt (n/2),(0 : Word))

def trial (a b : Image) (n : Nat) :=
  let ticks := 3+n/8*54+(if n%8 == 0 then 3 else 9*(n%8)+5)
  let k := fun i f => krun a (mark a i (source n 77) data) f
  let o := orun b (mark b 0 (source n 99) data) (8*n+5)
  let target := oracle (BitVec.ofNat 64 (a.pc 100)) n
  view (k 1 (9+ticks)) == target && view o == oracle 99 n &&
    (n < 8 || (view (k 30 ticks) == target && (k 30 (ticks-1)).isNone))

def grid (a b : Image) :=
  [0,1,7,8,9,15,16,17,23,31,32,63,64,65,129,257].all (trial a b)

def early (a : Image) :=
  let bad := {a with words := a.words.set 86 0x54fff960}
  view (krun bad (mark bad 1 (source 16 77) data) 123) ==
    oracle (BitVec.ofNat 64 (a.pc 100)) 8

def wrongKey (a : Image) :=
  let bad := {a with words := a.words.set 35 0xb85f412b}
  let out := krun bad (mark bad 1 (source 8 77) data) 69
  (capture out).map (fun (_,l) => (l.mem 2048,l.mem 2064)) == some (1,3)

def high (a b : Image) :=
  let k := source 64 77
  let o := source 64 99
  let s := {k with r := change k.r 3 0x100000005}
  let t := {o with r := change (change o.r 1 0x200000040) 3 0x200000005}
  let wrap := Walking.Checks.history 1
  let all := source 9 77
  view (krun a (mark a 1 s data) 447) == oracle (BitVec.ofNat 64 (a.pc 100)) 64 &&
    view (orun b (mark b 0 t data) 517) == oracle 99 64 &&
    summary (krun a (mark a 1 all wrap) 76) == expect (BitVec.ofNat 64 (a.pc 100)) 0 9 &&
    summary (orun b (mark b 0 (source 9 99) wrap) 77) == expect 99 0 9

def edges (a : Image) :=
  let goal := BitVec.ofNat 64 (a.pc 100)
  let runs := fun s ticks n =>
    let k := krun a (mark a 1 s data)
    view (k ticks) == oracle goal n && (k (ticks-1)).isNone
  let large := source 64 77
  let altered := fun i v => {large with r := change large.r i v}
  let cut := fun s => ((mark a 1 s data).run (code a)
    (before (policy a .k) (Cross.stops a)) 10).map Point.pc
  let empty := source 0 77
  runs {empty with r := change empty.r 3 0} 4 0 &&
    runs (source 7 77) (6+9*7+5) 7 && runs (source 8 77) (5+3+54+3) 8 &&
    runs large (9+3+8*54+3) 64 &&
    runs (altered 4 0xffffffff) (7+3+8*54+3) 64 &&
    runs (altered 5 0x100000005) (7+3+8*54+3) 64 &&
    cut (altered 5 0x100000000) == some (a.pc 7) &&
    cut (altered 5 0x100000003) == some (a.pc 22) &&
    cut (altered 5 0x100000004) == some (a.pc 30)

-- Exchange two equal-valued loads. A histogram-only check misses
-- the difference. Look at the complete, ordered history as well.
def exchanged (a : Image) :=
  let dup := {a with words := a.words.set 35 0xb85f812b}
  let b := {a with words := dup.words.set 47 0xb85f012b}
  let replay := fun im => capture (krun im (mark im 1 (source 8 77) data) 65)
  match replay a,replay b,replay dup with
  | some (pa,u),some (pb,v),some (pd,w) =>
    let swap := (u.events.set 17 (.read 100)).set 23 (.read 108)
    pa == pb && pa == pd && u.mem 2048 == v.mem 2048 && u.mem 2064 == v.mem 2064 &&
      u.events[17]? == some (Event.read 108) && u.events[23]? == some (Event.read 100) &&
      v.events == swap && w.events == u.events.set 23 (.read 108) && w.events != swap
  | _,_,_ => false

theorem addressWidth :
    let r := (source 64 77).r
    ¬ Arguments r (change r 0 (100+2^32)) ∧ ¬ Arguments r (change r 2 (2048+2^32)) := by
  constructor
  · intro h
    have bad : (100+2^32 : Word) = 100 := h.base
    exact absurd bad (by decide)
  · intro h
    have bad : (2048+2^32 : Word) = 2048 := h.dest
    exact absurd bad (by decide)

-- A full group with a remainder and more than one trip around the
-- back edge. The live length has nonzero upper bits.
theorem witness : Uses (source 257 77).r ∧ Rights (source 257 77).r data.mem := by
  refine ⟨Or.inr ?_,by unfold Fits;decide,by unfold Fits;decide,by decide,?_⟩
  · unfold Cross.Takes;decide
  intro i h
  change i.toNat < 257 at h
  have p : (100+i*4 : Word).toNat < 2048 := by
    rw [BitVec.toNat_add,BitVec.toNat_mul]
    change (100+i.toNat*4%2^64)%2^64 < 2048
    omega
  have off (n : Word) (bound : 2048 ≤ n.toNat) : (100+i*4 : Word) ≠ n := by
    intro eq;rw [eq] at p;omega
  change low (data.mem (100+i*4)) < low 5
  simp only [data,Bool.or_eq_true,beq_iff_eq,off 2048 (by decide),off 2064 (by decide),
    or_self,ite_false]
  split <;> decide

theorem special :
    ¬ Uses (change (source 64 77).r 5 0) ∧ ¬ Uses (change (source 64 77).r 5 3) := by
  unfold Uses Cross.Takes;decide

end Samples

end Bulk
