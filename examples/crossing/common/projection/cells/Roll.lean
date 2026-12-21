-- @ref LLP 0049.017.014#chunk-contracts
import Octets

namespace Staging
open Octets Route
set_option maxRecDepth 10000
set_option maxHeartbeats 1300000

-- A checked procedure carries the register and access convention.
-- The wide variant borrows x8. Only the paired one may clobber x9.
structure Image where
  base : Nat
  words : List Nat
  pair : Bool

def Image.pc (a : Image) (i : Nat) := a.base + 4*i
def Image.code (a : Image) : Code := a.words.zipIdx.map fun (w,i) => (a.pc i,w)

def run (a : Image) (i k : Nat) (s : State) (v : View) :=
  execute a.code watch k (a.pc i) s v

def flags (s : State) : State :=
  {s with wordFlags:=true,zero:=none,flags:=some (low (s.r 3),low (s.r 1))}
def tag (s : State) : State :=
  {s with wordFlags:=false,flags:=none,zero:=some ((s.r 1 &&& 1) == 0)}

def enter (a : Image) (s : State) (v : View) (k : Nat) :=
  if low (s.r 3) < low (s.r 1) then run a 15 (k+3) (flags s) v
  else if (s.r 1 &&& 1) == 0 then
    if ((low (s.r 1) == 0) != false) then run a 11 k (tag s) v
    else run a 5 k (tag s) v
  else run a 15 (k+1) (tag s) v

def endAt (s : State) (v : View) (result : Word) : Option Out :=
  some ((s.set 8 result).set 0 0, s.r 30, write (s.r 4) result v)

def next (s : State) (x y : Word) :=
  ((((s.set 8 x).set 9 y).set 0 (s.r 0+8)).set 2 (s.r 2+8)).set 1 (s.r 1-2)

def jump (a : Image) (k : Nat) (t : State) (v : View) :=
  if (low (t.r 1) == 0) != true then run a 5 k t v else run a 11 k t v

-- A procedure supplies four local equations. The loop proof only
-- depends on the live state, including the real memory observations.
structure Laws (a : Image) : Prop where
  start : ∀ s v k, run a 0 (k+5) s v = enter a s v k
  work : ∀ s v k, ∃ x y, (a.pair = false → y = s.r 9) ∧ run a 5 (k+6) s v =
    jump a k (next s x y) (copy a.pair (s.r 0) (s.r 2) v)
  yes : ∀ s v k, run a 11 (k+4) s v = endAt s v 1
  no : ∀ s v k, run a 15 (k+4) s v = endAt s v 0

def count (x : Word) := (low x).toNat

theorem width (x : Word) : count x = x.toNat%4294967296 := by
  simp [count,low,BitVec.toNat_setWidth,Nat.mod_eq_of_lt (show x.toNat % 2^32 < 2^64 by omega)]

theorem less (x : Word) (h : 2 ≤ count x) : count (x-2) = count x-2 := by
  rw [width] at h
  rw [width,width,BitVec.toNat_sub]
  change (2^64-2+x.toNat)%2^64%4294967296 = _
  omega

theorem even (x : Word) : (x &&& 1) == 0 ↔ count x % 2 = 0 := by
  rw [beq_iff_eq,←BitVec.toNat_inj,BitVec.toNat_and,width]
  change x.toNat &&& 1 = 0 ↔ _
  rw [Nat.and_one_is_mod]
  omega

def keeps (a : Image) (s t : State) :=
  ∀ i, i ≠ 0 → i ≠ 1 → i ≠ 2 → i ≠ 8 → (i ≠ 9 ∨ a.pair = false) → t.r i = s.r i

def Result (a : Image) (s : State) (v : View) (w : Word) (out : Option Out) :=
  ∃ t, out = some (t,s.r 30,write (s.r 4) w v) ∧ t.r 0 = 0 ∧ keeps a s t

theorem got (a : Image) (s v w) : Result a s v w (endAt s v w) := by
  refine ⟨_,rfl,rfl,?_⟩
  intro i a _ _ b _
  simp [State.set,a,b]

theorem loop {a} (law : Laws a) (n k : Nat) (s : State) (v : View)
    (len : count (s.r 1) = 2*(n+1)) :
    Result a s (move a.pair (n+1) (s.r 0) (s.r 2) v) 1 (run a 5 (k+4+6*(n+1)) s v) := by
  induction n using Nat.strongRecOn generalizing s v with
  | ind n ih =>
    rw [Nat.mul_succ 6,←Nat.add_assoc]
    obtain ⟨x,y,keep,body⟩ := law.work s v (k+4+6*n)
    rw [body,move]
    let t := next s x y
    let u := copy a.pair (s.r 0) (s.r 2) v
    have w : count (t.r 1) = count (s.r 1)-2 := less _ (by omega)
    suffices ok : Result a t (move a.pair n (t.r 0) (t.r 2) u) 1 (jump a (k+4+6*n) t u) by
      obtain ⟨r,eq,z,live⟩ := ok
      refine ⟨r,eq,z,?_⟩
      intro i h0 h1 h2 h8 h9
      rw [live i h0 h1 h2 h8 h9]
      by_cases ninth : i = 9
      · subst i; simp [t,next,State.set,keep (h9.resolve_left (by simp))]
      simp [t,next,State.set,h0,h1,h2,h8,ninth]
    have zero : low (t.r 1) = 0 ↔ n = 0 := by
      rw [←BitVec.toNat_inj]
      change count (t.r 1) = 0 ↔ _
      omega
    cases n with
    | zero =>
      simp only [jump,zero.mpr rfl,beq_self_eq_true,bne_self_eq_false, Bool.false_eq_true,ite_false]
      rw [show k+4+6*0=k+4 by omega,law.yes]
      exact got _ _ _ _
    | succ j =>
      have nz : low (t.r 1) ≠ 0 := fun e => by have := zero.mp e; omega
      simp only [jump,beq_eq_false_iff_ne.mpr nz,Bool.false_bne,ite_true]
      exact ih j (by omega) _ _ (by omega)

def accepts (s : State) := count (s.r 1) ≤ count (s.r 3) ∧ count (s.r 1)%2 = 0

def prepared (a : Image) (s : State) (v : View) :=
  move a.pair (count (s.r 1)/2) (s.r 0) (s.r 2) v

def budget (s : State) (k : Nat) := k+4+6*(count (s.r 1)/2)+5

-- All lengths, including zero, arbitrary high halves and initial flags.
-- No room, alignment or aliasing promises are needed for control flow.
theorem full {a} (p : Laws a) (s : State) (v : View) (k : Nat) :
    if count (s.r 1) ≤ count (s.r 3) ∧ count (s.r 1)%2 = 0 then
      Result a s (prepared a s v) 1 (run a 0 (budget s k) s v)
    else Result a s v 0 (run a 0 (budget s k) s v) := by
  let n := count (s.r 1)/2
  have finish (s : State) (i : Nat) : run a 15 (k+4+6*n+i) s v = endAt s v 0 := by
    rw [show k+4+6*n+i = k+6*n+i+4 by omega,p.no]
  unfold budget
  rw [p.start,enter]
  have len : low (s.r 3) < low (s.r 1) ↔ count (s.r 3) < count (s.r 1) := Iff.rfl
  by_cases ok : accepts s
  · unfold accepts at ok
    rw [ite_eq_left ok,ite_eq_right (mt len.mp (by omega)),ite_eq_left ((even _).mpr ok.2)]
    have zero : low (s.r 1) = 0 ↔ n = 0 := by
      rw [←BitVec.toNat_inj]
      change count (s.r 1) = 0 ↔ _
      unfold n; omega
    change Result a s (move a.pair n _ _ v) 1 (if _ then run a _ (k+4+6*n) _ v else run a _ (k+4+6*n) _ v)
    generalize en : n = m at *
    cases m with
    | zero =>
      simp only [zero.mpr rfl,beq_self_eq_true,Bool.true_bne, Bool.not_false,ite_true]
      rw [show k+4+6*0=k+4 by omega,p.yes]
      exact got _ (tag s) v _
    | succ j =>
      have nz : low (s.r 1) ≠ 0 := fun e => by have := zero.mp e; omega
      simp only [beq_eq_false_iff_ne.mpr nz,bne_self_eq_false,Bool.false_eq_true,ite_false]
      exact loop p j k (tag s) v (show count (s.r 1) = _ by unfold n at en; omega)
  unfold accepts at ok
  rw [ite_eq_right ok]
  split
  · rw [finish]; exact got _ (flags s) _ _
  have fits := mt len.mpr (by assumption)
  rw [ite_eq_right (mt (even _).mp (by omega)),finish]
  exact got _ (tag s) _ _

end Staging
