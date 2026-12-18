-- @ref LLP 0049.019.003#revision — verify the computed destination.
-- Premises: the decoded definitions reach the branch and the value
-- sampled by CLZ lies in [lo,hi]. No memory or equivalence conclusion.
set_option maxRecDepth 16384
set_option maxHeartbeats 5000000
namespace Laser.Dispatch

structure Jump where
  clz : Nat
  adr : Nat
  add : Nat
  br : Nat
  lo : Nat
  hi : Nat
  least : Nat
  most : Nat
  targets : List Nat

def Jump.decode (j : Jump) (words : List Nat) : Bool :=
  let c := words[j.clz]?.getD 0
  let a := words[j.adr]?.getD 0
  let s := words[j.add]?.getD 0
  let b := words[j.br]?.getD 0
  c &&& 0xfffffc00 == 0x5ac01000 &&
  a &&& 0x9f000000 == 0x10000000 &&
  s &&& 0xffe00000 == 0x8b000000 &&
  b &&& 0xfffffc1f == 0xd61f0000 &&
  c % 32 == s / 65536 % 32 && a % 32 == s / 32 % 32 &&
  s % 32 == b / 32 % 32 && s / 1024 % 64 <= 12

def Jump.byte (j : Jump) (words : List Nat) (k : Nat) : Int :=
  let a := words[j.adr]?.getD 0
  let s := words[j.add]?.getD 0
  let imm := a / 32 % 524288 * 4 + a / 536870912 % 4
  let delta := (imm : Int) - (if imm < 1048576 then 0 else 2097152)
  (4 * j.adr : Nat) + delta + (↑(k * 2^(s / 1024 % 64) : Nat) : Int)

def zeros (x : Nat) := if x = 0 then 32 else 31 - x.log2

def Jump.ok (j : Jump) (ws : List Nat) : Prop :=
  j.decode ws = true ∧ j.lo ≤ j.hi ∧ j.hi < 2^32 ∧
  j.least = zeros j.hi ∧ j.most = zeros j.lo ∧
  (List.range 33).all (fun k =>
    if j.least ≤ k ∧ k ≤ j.most then
      j.targets.any (fun t => decide (t < ws.length ∧ j.byte ws k = (4 * t : Nat)))
    else true) = true

instance (j : Jump) (ws : List Nat) : Decidable (j.ok ws) := by unfold Jump.ok; infer_instance

theorem decreasing {x y : Nat} (h : x ≤ y) : zeros y ≤ zeros x := by
  by_cases e : x = 0
  · simp [e, zeros]
    split <;> omega
  have f : y ≠ 0 := by omega
  have m : x.log2 ≤ y.log2 :=
    (Nat.le_log2 f).mpr (Nat.le_trans ((Nat.le_log2 e).mp (Nat.le_refl _)) h)
  simp only [zeros, ite_eq_right e, ite_eq_right f]
  omega

theorem covered {j : Jump} {ws : List Nat} (h : j.ok ws)
    (base : Int) (n : Nat) (l : j.lo ≤ n) (r : n ≤ j.hi) :
    j.decode ws = true ∧ ∃ t ∈ j.targets, t < ws.length ∧
      (base + j.byte ws (zeros n)) % 2^64 = (base + ↑(4 * t : Nat)) % 2^64 := by
  obtain ⟨d, _, _, a, b, all⟩ := h
  have lo : j.least ≤ zeros n := a ▸ decreasing r
  have hi : zeros n ≤ j.most := b ▸ decreasing l
  have k : zeros n ∈ List.range 33 := by
    rw [List.mem_range]
    unfold zeros
    split <;> omega
  have hit := List.all_eq_true.mp all _ k
  simp only [ite_eq_left (And.intro lo hi), List.any_eq_true, decide_eq_true_eq] at hit
  obtain ⟨t, mem, limit, exactByte⟩ := hit
  exact ⟨d, t, mem, limit, by rw [exactByte]⟩
