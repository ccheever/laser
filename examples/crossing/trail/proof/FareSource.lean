-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Facts
namespace Trail.Fare
open ArmBlock Laser.Portable

section Contract
-- Any incoming ID is legal. Count in Nat and prove that the K
-- additions and the machine additions fit independently.
def total (xs : Nat → Nat) : Nat → Nat
  | 0 => 0
  | i+1 => total xs i + (1 + word (xs i)%256)

theorem bounded (xs : Nat → Nat) (i : Nat) : total xs i ≤ 256*i := by
  induction i with
  | zero => exact Nat.le_refl _
  | succ i ih => rw [total]; omega

theorem lowByte (n : Nat) : n &&& 255 = n%256 := Nat.and_two_pow_sub_one_eq_mod n 8

def prefixAt (m : Memory) (p n : Nat) (xs : Nat → Nat) :=
  ∀ i, i < n → m (p+4*i) = some (xs i)

end Contract

def cursor (i n : Nat) := progress (reader.source.atLoop (.induction "i")) i n

def running (s : Locals) (p c sum : Nat) :=
  s (reader.source.slot "trail") = some (.view p c) ∧
  s (reader.source.slot "total") = some (.scalar sum)

variable {xs : Nat → Nat} {m : Memory} {i n p c : Nat}

theorem addWord (s : Locals) (state : running s p c (total xs i))
    (readable : prefixAt m p n xs) (more : i < n) (valid : n ≤ c) (small : c ≤ 1048576) :
    ∃ t, walk m 3 s (cursor i n) = some ([],t,cursor (i+1) n) ∧
      running t p c (total xs (i+1)) := by
  have bound := bounded xs (i+1)
  rw [total] at bound
  have near : i < c := by omega
  have lo : 1+word (xs i)%256 < 4294967296 := by omega
  have hi : total xs i + (1+word (xs i)%256) < 4294967296 := by omega
  have view : s 0 = some (.view p c) := state.1
  have sum : s 2 = some (.scalar (total xs i)) := state.2
  unfold cursor
  conv in (occs := *) reader.source.atLoop _ => cbv
  simp [progress,walk,tick,Expr.eval,Math.apply,checked,more,load,put,near,view,sum,
    readable i more,lowByte,hi,lo]
  exact ⟨view,rfl⟩

theorem rest {i : Nat} (s : Locals) (state : running s p c (total xs i))
    (readable : prefixAt m p n xs) (le : i ≤ n) (valid : n ≤ c) (small : c ≤ 1048576) :
    run m (3*(n-i)+2) s (cursor i n) = .value (total xs n) := by
  by_cases h : i = n
  · subst i
    have sum : s 2 = some (.scalar (total xs n)) := state.2
    unfold cursor
    conv in reader.source.atLoop _ => cbv
    simp [progress,run,tick,Expr.eval,sum]
  have lt : i < n := by omega
  obtain ⟨t,steps,next⟩ := addWord s state readable lt valid small
  rw [show 3*(n-i)+2 = (3*(n-(i+1))+2)+3 by omega,transfer steps]
  exact rest (i:=i+1) t next readable lt valid small
termination_by n-i
decreasing_by omega

section Contract
def answer (xs : Nat → Nat) (c n : Nat) :=
  if c > 1048576 ∨ n > c then 4294967295 else total xs n

end Contract

theorem portable (r : Nat → Nat) (readable : c ≤ 1048576 → n ≤ c → prefixAt m (r 0) n xs)
    (cap : word (r 1) = c) (used : word (r 2) = n) :
    run m (3*n+5) (initial r reader.source.params 0) reader.source.body = .value (answer xs c n) := by
  change run m _ (initial r other0.params 0) other0.body = _
  by_cases bad : c > 1048576 ∨ n > c
  · rw [show 3*n+5 = (3*n+3)+1+1 by omega]
    rw [answer,ite_eq_left bad]
    by_cases big : 1048576 < c
    · simp [run,tick,other0,initial,put,Test.eval,Expr.eval,Cmp.apply,checked,cap,used,big]
    have large : c < n := by omega
    simp [run,tick,other0,initial,put,Test.eval,Expr.eval,Cmp.apply,checked,cap,used,big,large]
  have valid : n ≤ c := by omega
  have small : c ≤ 1048576 := by omega
  obtain ⟨s,enter,state⟩ : ∃ s, walk m 3 (initial r other0.params 0) other0.body =
      some ([],s,cursor 0 n) ∧ running s (r 0) c (total xs 0) := by
    unfold cursor
    conv in reader.source.atLoop _ => cbv
    simp [other0,walk,tick,initial,put,Test.eval,Expr.eval,Cmp.apply,checked,cap,used,
      Nat.not_lt.mpr small,Nat.not_lt.mpr valid,progress]
    exact ⟨rfl,rfl⟩
  rw [show 3*n+5 = (3*n+2)+3 by omega, transfer enter,answer,ite_eq_right bad]
  exact rest s state (readable small valid) (Nat.zero_le _) valid small

#print axioms portable
end Trail.Fare
