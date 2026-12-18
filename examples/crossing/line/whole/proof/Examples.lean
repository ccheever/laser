-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
import Source
namespace Line.Search
open ArmBlock Laser.Dispatch

-- A concrete family including all ties, every dispatch edge and the limit.
-- Uninitialized bytes have no successful read. Use nonzero upper halves,
-- ADR wrapping around zero, and a gap between text, result and input.
def readZero (n p : Nat) : Option Nat :=
  if 4096 ≤ p ∧ p < 4096+4*n ∧ p%4 = 0 then some 0 else none

def fixture (n : Nat) (h : n ≤ 1048576) : Input where
  env := ⟨0, readZero n, 1024⟩
  base := 4096
  cap := n
  n := n
  x := 0
  a := fun _ => 0
  e := fun _ => 0
  cap32 := by omega
  used32 := by omega
  pos32 := by decide
  origin := by simp
  aligned := by simp
  extent := by omega
  slot := by simp
  apart := by left; simp

def regs (n : Nat) : State where
  r := fun r => match r with
    | 0 => 4096 | 1 | 2 => 18446744069414584320+n
    | 3 => 18446744069414584320 | 4 => 1024 | _ => 0
  v := fun _ => ⟨0,0,0,0⟩
  f := ⟨false,false⟩
  result := none

theorem ties (n : Nat) (h : n ≤ 1048576) :
    ∃ t, Runs words (restrict (fixture n h)) 0 (regs n) 96 t ∧
      fetch words 96 = some .ret ∧ t.r 0 = 0 ∧ t.result = some n ∧
      clobbers.kept (regs n) t := by
  let i := fixture n h
  have args : Args i (regs n) := by
    have w : W (18446744069414584320+n) = n := by unfold W; omega
    exact ⟨rfl,w,w,(by exact (by decide : W 18446744069414584320 = 0)),rfl,rfl⟩
  have v : Ready i := by
    refine ⟨⟨h,Nat.le_refl _⟩,?_,(by decide : 0 < 4294967296),?_⟩
    · intro j hj
      clear hj
      change 0 = total (fun _ => 0) j
      induction j with
      | zero => rfl
      | succ j ih => rw [total, Nat.add_zero, ← ih]
    · intro j b
      change j < n at b
      change readZero n (4096 + 4*j) = some 0
      exact ite_eq_left (by omega)
  have ans : i.spec = n := by
    rw [v.spec]
    exact allLeft v.sorted i.x 0 n (by rw [Nat.zero_add]; exact Nat.le_refl _) (Nat.le_refl _)
  have result := (agreement args (fun _ => v)).2.2.2
  rw [ans] at result
  exact result

def invalid : Input :=
  {fixture 0 (by decide) with n := 1, used32 := by decide}

-- Even with no readable word, used > capacity returns the sentinel.
example : ∃ t, Runs words (restrict invalid) 0 ((regs 0).set 2 1) 96 t ∧
    fetch words 96 = some .ret ∧ t.r 0 = 0 ∧ t.result = some 4294967295 ∧
    clobbers.kept ((regs 0).set 2 1) t := by
  have a : Args invalid ((regs 0).set 2 1) :=
    ⟨rfl,(by decide),(by decide),(by decide),rfl,rfl⟩
  have no : ¬invalid.ok := by decide
  have h := boundedHit a (fun ok => False.elim (no ok))
  rw [Input.spec, ite_eq_right no] at h
  exact h

example : ¬Ready {fixture 8 (by decide) with
    env := ⟨0, readZero 7, 1024⟩} := by
  intro v
  have m := v.init 7 (by decide)
  contradiction

example : ¬Ready {fixture 4 (by decide) with e := broken} := by
  intro v
  have ord := ordered v.sorted (i:=1) (j:=2) (by decide) (by decide)
  exact (by decide : ¬ (2 ≤ 0)) ord
#print axioms ties
end Line.Search

-- Identity is stricter than semantic layout. The high-half MOVZ encoding
-- of zero is different but has exactly the same action. MOVZ #1 does not.
open ArmBlock Laser.Dispatch Line.Search
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
example : words[95]? ≠ some 0x52a00000 := by decide +kernel
example : Layout (words.set 95 0x52a00000) := by constructor <;> decide +kernel
example : ¬Layout (words.set 95 0x52800020) := by
  intro c
  exact (by decide +kernel :
    matchesAt (words.set 95 0x52800020) 94 finish ≠ true) c.output

-- In contrast, this particular bit flip changes the decoded action
-- or makes decoding fail at every PC (including the return).
example : (List.range 135).all (fun pc =>
    let w := words[pc]?.getD 0
    decide (decode pc (w ^^^ 1) ≠ decode pc w)) = true := by decide +kernel

-- The ordering precondition matters to functional equivalence.
open Laser.Portable
-- The frame theorem alone allows over-declaring writes. Pin both banks
-- independently, including untouched x1 and the write through w8.
example : gpr = [0,2,5,6,7,8,10] ∧ simd = [0,1,2] ∧ nzcv = true := by decide +kernel

def brokenRegs : Nat → Nat
  | 0 => 4096 | 1 | 2 => 4 | 3 => 1 | _ => 0
example : run (fun p => some (if p = 4096 then 2 else 0)) Line.Search.budget
    (initial brokenRegs params 0) program = .value 4 ∧ Line.rank Line.broken 1 0 4 = 3 := by
  decide +kernel
