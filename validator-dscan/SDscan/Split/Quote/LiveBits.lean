import SDscan.Split.Quote.DeadFacts

/-! [inferred] Interpret the finite scratch-register masks as sets of
required equalities. These lemmas give the semantic meaning of the existing
kernel-checked backward-liveness data.
-- @ref LLP 0002.003#34-producers — interpret checked mask inclusion.
-/
namespace SDscan.Split.Quote.LiveBits
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def Included (a b : Nat) : Prop := ∀ i, i < 7 → a.testBit i = true → b.testBit i = true

theorem complement (b i : Nat) (bound : b < 128) (index : i < 7) :
    (127-b).testBit i = !(b.testBit i) := by
  have equal : 127-b = 2^7-(b+1) := by omega
  rw [equal,Nat.testBit_two_pow_sub_succ (by omega)]
  simp [index]

theorem included_of_check (a b : Nat) (bound : b < 128) (checked : a &&& (127-b) = 0) : Included a b := by
  intro i hi bit
  have zero := congrArg (fun n => n.testBit i) checked
  simp only [Nat.testBit_and,complement b i bound hi,bit,Bool.true_and,Nat.testBit_zero] at zero
  cases value : b.testBit i <;> simp_all

theorem carried_of_check (next defs before : Nat) (defsBound : defs < 128) (beforeBound : before < 128)
    (checked : next &&& (127-defs) &&& (127-before) = 0)
    (i : Nat) (hi : i < 7) (wanted : next.testBit i = true) (notWritten : defs.testBit i = false) :
    before.testBit i = true := by
  apply included_of_check _ before beforeBound checked i hi
  simp only [Nat.testBit_and,complement defs i defsBound hi,wanted,notWritten,Bool.not_false,Bool.and_self]

def Agree (mask : Nat) (s t : State) : Prop :=
  (∀ r : Fin 31, r.val ≠ 8 ∨ mask.testBit 0 = true → s.x r = t.x r) ∧
  (∀ r : Fin 32, 6 ≤ r.val ∨ mask.testBit (r.val+1) = true → s.v r = t.v r)

theorem gp_input (mask : Nat) (s t : State) (same : Agree mask s t) (r : Reg)
    (included : Included (Dead.gp r) mask) : s.readX r = t.readX r := by
  by_cases valid : r.toNat < 31
  · by_cases eight : r.toNat = 8
    · have reg : r = 8#5 := BitVec.eq_of_toNat_eq eight
      have bit : (Dead.gp r).testBit 0 = true := by rw [reg]; rfl
      simpa only [State.readX,valid,↓reduceDIte] using
        same.1 ⟨r.toNat,valid⟩ (Or.inr (included 0 (by decide) bit))
    · simpa only [State.readX,valid,↓reduceDIte] using same.1 ⟨r.toNat,valid⟩ (Or.inl eight)
  · simp [State.readX,valid]

theorem vector_bit (r : Reg) (bound : r.toNat < 6) : (Dead.vec r).testBit (r.toNat+1) = true := by
  simp [Dead.vec,bound,Nat.testBit_two_pow]

theorem vec_input (mask : Nat) (s t : State) (same : Agree mask s t) (r : Reg)
    (included : Included (Dead.vec r) mask) : s.readV r = t.readV r := by
  by_cases low : r.toNat < 6
  · have bound : r.toNat+1 < 7 := by omega
    exact same.2 ⟨r.toNat,r.isLt⟩ (Or.inr (included (r.toNat+1) bound (vector_bit r low)))
  · exact same.2 ⟨r.toNat,r.isLt⟩ (Or.inl (show 6 ≤ r.toNat from by omega))

theorem included_left (a b mask : Nat) (h : Included (a ||| b) mask) : Included a mask := by
  intro i hi bit
  apply h i hi
  simp [Nat.testBit_or,bit]

theorem included_right (a b mask : Nat) (h : Included (a ||| b) mask) : Included b mask := by
  intro i hi bit
  apply h i hi
  simp [Nat.testBit_or,bit]

#print axioms carried_of_check
#print axioms gp_input
end SDscan.Split.Quote.LiveBits
