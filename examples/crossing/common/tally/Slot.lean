-- @ref LLP 0049.017.014#carrying-a-vector-result
import Saved
namespace Slot
open Route Lap Envelope

-- An initialized stack disjoint from the packet. Bytes of an aligned
-- 64-bit field are backed by two consecutive little-endian cells.
def put64 (m : Memory) (a v : Word) :=
  put (put m a (low v)) (a+4) (low (v >>> 32))

def load64 (m : Memory) (a : Word) := low (m a) ||| (low (m (a+4)) <<< 32)

structure Output where
  r : Regs
  link : Word
  stack : Memory
  writes : List Word

-- Log every four-byte cell, including both halves of a wide field.
abbrev Cells := List Word
def writePolicy : Policy (Memory × Cells) Output where
  fetch := extended
  call _ _ _ _ := none
  store a v l := some (put l.1 a v,a::l.2)
  store64 a v l := some (put64 l.1 a v,(a+4)::a::l.2)
  done s l link := some ⟨s.r,link,l.1,l.2⟩

inductive Decision where
  | stop (pc : Nat) (result dest sp : Word)
  | call (r : Regs)

def nextCall (dest pc abort report : Nat) (m : Memory) :
    Policy (Option Regs × Cells) (Decision × Cells) where
  fetch := extended
  exits := [pc,abort,report]
  call target link s log := do
    guard (target == (dest : Int) && link == BitVec.ofNat 64 pc && log.1.isNone)
    return (s,some (s.set 30 link).r,log.2)
  obs s log action := do
    let .exit atPC := action | none
    match log.1 with
    | none => return (.stop atPC (s.r 8) (s.r 19) (s.r 31),log.2)
    | some r => return (.call r,log.2)
  load a l := some (m a,l.1,a::l.2)
  load64 a l := some (load64 m a,l.1,(a+4)::a::l.2)

def cells (slot : Word) : Cells := [slot+8+4,slot+8,slot+0+4,slot+0]
def status (sp : Word) : Cells := [sp+16+4,sp+16]
def reads (sp : Word) : Cells := (sp+24+4)::(sp+24)::status sp

def record (m : Memory) (slot a b : Word) :=
  put (put (put64 m (slot+0) 0) (slot+8) (low a)) (slot+8+4) (low b)

theorem fields (m : Memory) (sp a b : Word) :
    let mem := record m (sp+16) a b
    load64 mem (sp+16) = 0 ∧ low (mem (sp+24)) = low a ∧ low (mem (sp+24+4)) = low b := by
  simp only [record,load64,put64,put,BitVec.add_assoc]
  simp [low]

-- x31 is the live SP for addressing. Call-clobbered registers not
-- read by the caller have no effect on this projection.
def args (r : Regs) (m : Memory) (pc : Nat) :=
  let sp := r 31
  let x := change (change r 8 (load64 m (sp+16))) 3 (low (r 22-r 21))
  let y := change (change x 4 (low (m (sp+24)))) 5 (low (m (sp+24+4)))
  let z := change (change y 1 (low (r 21))) 2 (r 20 + low (r 21)*4)
  change (change (change z 6 (sp+8)) 0 (r 20)) 30 (BitVec.ofNat 64 pc)

structure Interface where
  short : Regs → Memory → Option Output
  full : Regs → Memory → Option Output
  inspect : Regs → Memory → Option (Decision × Cells)
  abort : Nat
  report : Nat
  retPC : Nat

def Interface.proceed (p : Interface) (r : Regs) (m : Memory) :=
  (p.inspect r m).map Prod.fst

def emitted (r : Regs) (m : Memory) (a b : Word) : Output :=
  ⟨change r 0 0,r 30,record m (r 3) a b,cells (r 3)⟩

structure Equations (p : Interface) : Prop where
  tiny : ∀ r m, p.short r m = some (emitted r m 0 0)
  strong : ∀ r m, p.full r m = some (emitted r m (r 10) (r 9))
  reload : ∀ r m, p.inspect r m =
    if low (r 0) = 0 then
      if load64 m (r 31+16) = 0 then
        if low (r 22) < low (r 21) then some (.stop p.report 0x100000000 (r 19) (r 31),status (r 31))
        else some (.call (args r m p.retPC),reads (r 31))
      else some (.stop p.report (load64 m (r 31+16)) (r 19) (r 31),status (r 31))
    else some (.stop p.abort (r 8) (r 19) (r 31),[])

theorem Equations.call {p} (h : Equations p) (r : Regs) (m : Memory) :
    p.proceed r m =
    if low (r 0) = 0 then
      if load64 m (r 31+16) = 0 then
        if low (r 22) < low (r 21) then some (.stop p.report 0x100000000 (r 19) (r 31)) else some (.call (args r m p.retPC))
      else some (.stop p.report (load64 m (r 31+16)) (r 19) (r 31))
    else some (.stop p.abort (r 8) (r 19) (r 31)) := by
  rw [Interface.proceed,h.reload]
  split
  · split
    · split <;> rfl
    · rfl
  · rfl

end Slot

namespace Slot
open Route Lap Envelope

def view (r : Regs) :=
  change (change r 1 (low (r 2))) 2 (low (r 1 - r 2))

theorem all {r m} (ok : Producer.All r m) : Scan.Before (view r) m (low (view r 1)) := by
  intro i h
  change i < low (low (r 2)) at h
  change low (m (r 0+i*4)) < low (low (r 1-r 2))
  rw [Calls.low_low] at h ⊢
  simpa [data,addr] using ok i.toNat h

structure Context (r : Regs) (sp : Word) : Prop where
  stack : r 31 = sp
  slot : r 3 = sp+16
  ptr : r 20 = r 0
  count : low (r 22) = low (r 1)
  cut : low (r 21) = low (r 2)

theorem sub {x y a b : Word} (u : low x = low a) (v : low y = low b) :
    low (x-y) = low (a-b) := by
  apply BitVec.eq_of_toNat_eq
  have eq1 := congrArg BitVec.toNat u
  have eq2 := congrArg BitVec.toNat v
  simp only [Batch.low_nat,BitVec.toNat_sub] at *
  have hx := x.isLt
  have ha := a.isLt
  have hy := y.isLt
  have hb := b.isLt
  omega

-- In the calling convention, a nonzero status or a reported error
-- must never reach the updater.
theorem no_call {p r m} (link : Equations p)
    (fail : low (r 0) ≠ 0 ∨ load64 m (r 31+16) ≠ 0 ∨ low (r 22) < low (r 21)) :
    ∃ v, p.proceed r m = some (.stop p.abort v (r 19) (r 31)) ∨
      p.proceed r m = some (.stop p.report v (r 19) (r 31)) := by
  rw [link.call]
  split
  · split
    · split
      · exact ⟨_,.inr rfl⟩
      · simp_all
    · exact ⟨_,.inr rfl⟩
  · exact ⟨_,.inl rfl⟩

end Slot

namespace Slot
open Route Lap Envelope

structure Transport (r : Regs) (m : Memory) (q : Regs) : Prop where
  split : Scan.Split (view r) q
  rights : Rights q m
  extrema : 63 < low (r 2) →
    Producer.Success (data m (r 0)) (low (r 2)).toNat (low (r 1-r 2))
      (change (change q 10 (q 4)) 9 (q 5))

-- This predicate concerns the result cut, independent of the particular
-- helper used after it. The callee must return the original SP.
def Delivered (p : Interface) (r t q : Regs) (sp : Word) (stack : Memory) (out : Output) :=
  (if 63 < low (r 2) then p.full t stack else p.short t stack) = some out ∧
    out.link = r 30 ∧ out.r 31 = sp ∧ out.writes = cells (sp+16) ∧
    p.inspect out.r out.stack = some (.call q,reads sp) ∧
    q 31 = sp ∧ q 6 = sp+8 ∧ q 19 = r 19 ∧ q 30 = BitVec.ofNat 64 p.retPC ∧
    ∃ a b, out.stack = record stack (sp+16) a b

def Pass (p : Interface) (r t q : Regs) (sp : Word) (stack : Memory) :=
  ∃ out, Delivered p r t q sp stack out

theorem receive {p : Interface} {site r m live t sp} (link : Equations p)
    (proof : Producer.Checked site)
    (ok : Producer.Accepted site r m live t) (frame : Context r sp)
    (cut : ¬ low (r 1) < low (r 2)) (fit : Scan.Extent (view r)) (stack : Memory) :
    ∃ q, Pass p r t q sp stack ∧ Transport r m q := by
  let a := if 63 < low (r 2) then t 10 else 0
  let b := if 63 < low (r 2) then t 9 else 0
  let out := emitted t stack a b
  let fresh := out.r
  have saved (i) (h : Saved.Keep i) := Saved.accepted proof ok h
  have store : (if 63 < low (r 2) then p.full t stack else p.short t stack) = some out := by
    unfold out a b
    split <;> first | exact link.strong t stack | exact link.tiny t stack
  have slot : t 3 = sp+16 := (saved 3 (by unfold Saved.Keep;decide)).trans frame.slot
  have ret : out.link = r 30 := saved 30 (by unfold Saved.Keep;decide)
  have fieldsOK : load64 out.stack (sp+16) = 0 ∧ low (out.stack (sp+24)) = low a ∧
      low (out.stack (sp+24+4)) = low b := by
    change load64 (record stack (t 3) a b) (sp+16) = 0 ∧
      low (record stack (t 3) a b (sp+24)) = low a ∧
      low (record stack (t 3) a b (sp+24+4)) = low b
    rw [slot]
    exact fields _ _ _ _
  have len : low (fresh 22) = low (r 1) :=
    (congrArg low (saved 22 (by unfold Saved.Keep;decide))).trans frame.count
  have count : low (fresh 21) = low (r 2) :=
    (congrArg low (saved 21 (by unfold Saved.Keep;decide))).trans frame.cut
  let q := args fresh out.stack p.retPC
  have stable : fresh 31 = sp := (saved 31 (by unfold Saved.Keep;decide)).trans frame.stack
  have invoke : p.inspect fresh out.stack = some (.call q,reads sp) := by
    rw [link.reload,ite_eq_left (show low (fresh 0) = 0 from rfl)]
    rw [stable,ite_eq_left fieldsOK.1]
    rw [len,count,ite_eq_right cut]
  have ptr : fresh 20 = r 0 := (saved 20 (by unfold Saved.Keep;decide)).trans frame.ptr
  have splitOK : Scan.Split (view r) q := by
    refine ⟨ptr,?_,?_,?_⟩
    · change low (low (fresh 21)) = low (low (r 2))
      rw [count]
    · change fresh 20 + low (fresh 21)*4 = r 0 + low (low (r 2))*4
      rw [ptr,count,Calls.low_low]
    · change low (low (fresh 22-fresh 21)) = low (low (r 1-r 2))
      rw [sub len count]
  refine ⟨q,⟨out,store,ret,stable,congrArg cells slot,invoke,stable,
      congrArg (·+8) stable,saved 19 (by unfold Saved.Keep;decide),rfl,a,b,?_⟩,splitOK,
    Scan.transfer fit (all (Producer.authorized ok)) splitOK,?_⟩
  · change record stack (t 3) a b = _
    rw [slot]
  intro big
  rcases ok with ⟨small,_⟩|⟨_,_,range,valid⟩
  · exact False.elim (Nat.not_lt_of_ge small big)
  have bot : q 4 = t 10 := by
    change low (out.stack (fresh 31+24)) = t 10
    rw [stable,fieldsOK.2.1,show a=t 10 from ite_eq_left big,(narrow range).1]
  have top : q 5 = t 9 := by
    change low (out.stack (fresh 31+24+4)) = t 9
    rw [stable,fieldsOK.2.2,show b=t 9 from ite_eq_left big,(narrow range).2]
  rw [bot,top]
  exact ⟨range,valid⟩

end Slot

namespace Slot
open Route Lap
abbrev Zeros := List (Word × Word)
def begin (dest pc : Nat) : Policy (Option Regs × Zeros) (Regs × Zeros) where
  fetch := extended
  exits := [pc]
  store64 a v log := some (log.1,(a,v)::log.2)
  call target link s log := do
    guard (target == (dest : Int) && link == BitVec.ofNat 64 pc && log.1.isNone)
    return (s,some (s.set 30 link).r,log.2)
  obs _ log _ := log.1.map (·,log.2)

def entry (r : Regs) (link : Nat) :=
  let t := change (change (change (change r 19 (r 3)) 21 (r 2)) 22 (r 1)) 20 (r 0)
  change (change (change t 1 (low (r 1))) 3 (r 31+16)) 30 (BitVec.ofNat 64 link)

theorem context (r : Regs) (link : Nat) : Context (entry r link) (r 31) :=
  ⟨rfl,rfl,rfl,(Calls.low_low _).symm,rfl⟩

theorem after_edits {r m q after} (full : Transport r m q) (fit : Scan.Extent (view r))
    (same : Scan.SameKeys (view r) m after) : Rights q after := by
  have allKeys : Scan.Before (view r) m (low (view r 1)) := by
    intro i lt
    rw [←full.split.size] at lt
    have ok := full.rights.valid i lt
    rw [full.split.ptr,full.split.limit] at ok
    exact ok
  exact Scan.across fit allKeys same full.split
end Slot
