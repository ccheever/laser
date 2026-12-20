-- @ref LLP 0049.017.014#grouped-updates
import Flow
import Denial

namespace Stack
open Route Lap Rows Slot

-- Use the same word interpreter for the private frame and a separate
-- caller-supplied output cell. Every admitted access here is 8 bytes.
inductive Event where
  | read (addr : Word)
  | write (addr value : Word)
  deriving DecidableEq

inductive Stop where
  | atPC (pc : Nat)
  | back (link : Word)
  deriving DecidableEq

structure End where
  r : Regs
  stop : Stop
  mem : Memory
  log : List Event

def watch (exits : List Nat) : Policy (Memory × List Event) End where
  fetch := extended
  exits := exits
  call _ _ _ _ := none
  store64 a v s := some (put64 s.1 a v,.write a v :: s.2)
  load64 a s := some (Slot.load64 s.1 a,s.1,.read a :: s.2)
  obs s l a := match a with
    | .exit pc => some ⟨s.r,.atPC pc,l.1,l.2⟩
    | _ => none
  done s l pc := some ⟨s.r,.back pc,l.1,l.2⟩

def visit (a : Image) (i n : Nat) (stops : List Nat) (r : Regs) (m : Memory) :=
  execute (a.code i n) (watch (stops.map a.pc)) (n+1) (a.pc i) {r := r} (m,[])

-- D8 and D9 are the spilled low halves of Q8 and Q9. The vector code in
-- the validator has finished before we quantify over this incoming file.
def down (sp : Word) := sp + 0xfffffffffffffff0
def pushed (q : Regs) := change q 31 (down (q 31))
def spill (q : Regs) (m : Memory) :=
  let b := down (q 31)
  put64 (put64 m b (q 41)) (b+8) (q 40)
def openFrame (a : Image) (q : Regs) (m : Memory) : End :=
  let b := down (q 31)
  ⟨pushed q,.atPC (a.pc 1),spill q m,[.write (b+8) (q 40),.write b (q 41)]⟩

def loaded (r : Regs) (m : Memory) :=
  let s := change (change (change r 0 0) 41 (load64 m (r 31))) 40 (load64 m (r 31+8))
  change s 31 (r 31+16)

def closeFrame (r : Regs) (m : Memory) : End :=
  let a := r 6+0
  let fresh := put64 m a 0
  ⟨loaded r fresh,.back (r 30),fresh,[.read (r 31+8),.read (r 31),.write a 0]⟩

def resume (p : Image) (r : Regs) (m : Memory) : End :=
  if low (r 0) = 0 then
    let a := r 31+8
    ⟨change r 8 (load64 m a),.atPC (p.pc 34),m,[.read a]⟩
  else ⟨r,.atPC (p.pc 15),m,[]⟩

structure Checked (a p : Image) : Prop where
  push : ∀ q m, visit a 0 1 [1] q m = some (openFrame a q m)
  pop : ∀ i, i = 11 ∨ i = 100 → ∀ t m, visit a i 4 [] t m = some (closeFrame t m)
  caller : ∀ t m, visit p 32 2 [15,34] t m = some (resume p t m)

theorem up (sp : Word) : down sp + 16 = sp := by
  simp [down,BitVec.add_assoc]

theorem back (m : Memory) (a v : Word) : load64 (put64 m a v) a = v := by
  simp [load64,put64,put,low]
  ext i hi
  simp [BitVec.getElem_setWidth,BitVec.getElem_shiftLeft]
  by_cases h : i < 32
  · simp [h,BitVec.getLsbD_eq_getElem hi]
  · simp [h,show i-32 < 32 by omega,show 32+(i-32)=i by omega,BitVec.getLsbD_eq_getElem hi]

theorem pair (q : Regs) (m : Memory) :
    let b := down (q 31)
    let mem := put64 (spill q m) (q 31+8+0) 0
    load64 mem b = q 41 ∧ load64 mem (b+8) = q 40 := by
  have first := back m (down (q 31)) (q 41)
  have second := back m (down (q 31)+8) (q 40)
  simp only [spill,load64,put64,put,down,BitVec.add_assoc] at *
  simp at *
  exact ⟨first,second⟩

end Stack

namespace Stack
open Route Lap Rows Slot

def after (q : Regs) (m : Memory) := put64 (spill q m) (q 31+8+0) 0

-- Exit through the same return link and reload the just-written word
-- in the caller. The observation includes registers used by the report.
def Closed (a p : Image) (q : Regs) (m : Memory) (t : Regs) (pc : Nat) :=
  ∃ x y, visit a pc 4 [] t (spill q m) = some x ∧ x.stop = .back (BitVec.ofNat 64 (p.pc 32)) ∧
    x.r 0 = 0 ∧ x.r 31 = q 31 ∧ x.r 41 = q 41 ∧ x.r 40 = q 40 ∧
    x.log = [.read (down (q 31)+8),.read (down (q 31)),.write (q 31+8+0) 0] ∧
    x.mem = after q m ∧
    visit p 32 2 [15,34] x.r x.mem = some y ∧ y.stop = .atPC (p.pc 34) ∧
    y.log = [.read (q 31+8)] ∧ y.mem = x.mem ∧ y.r 8 = 0 ∧ y.r 19 = q 19 ∧ y.r 31 = q 31

theorem closed {a p q t pc} (check : Checked a p)
    (ret : q 30 = BitVec.ofNat 64 (p.pc 32)) (slot : q 6 = q 31+8)
    (keep : Groups.Keep (pushed q) t) (exit : pc = 11 ∨ pc = 100) (m : Memory) :
    Closed a p q m t pc := by
  have ptr : t 6 = q 31+8 := (keep 6 (by decide)).trans slot
  have same : t 31 = down (q 31) := keep _ (by decide)
  have dest : t 19 = q 19 := keep _ (by decide)
  have link : t 30 = BitVec.ofNat 64 (p.pc 32) := (keep 30 (by decide)).trans ret
  let x := closeFrame t (spill q m)
  have state : x.mem = after q m := by
    change put64 (spill q m) (t 6+0) 0 = _
    rw [ptr];rfl
  have zero : x.r 0 = 0 := rfl
  have sp : x.r 31 = q 31 := by
    change t 31+16 = _
    rw [same,up]
  have saved : x.r 41 = q 41 ∧ x.r 40 = q 40 := by
    change load64 x.mem (t 31) = _ ∧ load64 x.mem (t 31+8) = _
    rw [state,same]
    exact pair q m
  have written : load64 x.mem (x.r 31+8) = 0 := by
    rw [sp,state,after]
    simp only [show q 31+8+0 = q 31+8 by simp,back]
  have call := check.caller x.r x.mem
  rw [resume,ite_eq_left (show low (x.r 0) = 0 from by rw [zero];rfl)] at call
  refine ⟨x,_,check.pop pc exit t _,congrArg Stop.back link,zero,sp,saved.1,saved.2,
    ?_,state,call,rfl,?_,rfl,written,dest,sp⟩
  · change [Event.read (t 31+8),.read (t 31),.write (t 6+0) 0] = _
    rw [ptr,same]
  · change [Event.read (x.r 31+8)] = _
    rw [sp]

end Stack
