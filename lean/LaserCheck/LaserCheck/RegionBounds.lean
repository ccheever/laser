-- @ref LLP 0046.044.001#revision — an immutable record walk in element
-- units. Instantiating the premises for actual instructions is separate.
import Std

namespace Laser.RegionBounds

-- An early exit gives only a prefix. The stride and predicate are fixed
-- by the loan for every visit. A field predicate can mention other
-- fields of the same record and immutable extents of other views.
inductive Walk (step : Nat) (P : Nat → Prop) : Nat → Prop
  | empty : Walk step P 0
  | visit {p} : Walk step P p → P p → Walk step P (p + step)

variable {step extent : Nat} {P : Nat → Prop}

theorem Walk.exact (h : Walk step P extent) : step ∣ extent := by
  induction h with
  | empty => exact Nat.dvd_zero _
  | visit _ _ ih => exact Nat.dvd_add ih (Nat.dvd_refl _)

-- A strict gap between two multiples has space for at least one record.
theorem room {a b : Nat} (ha : step ∣ a) (hb : step ∣ b) (hlt : a < b) :
    a + step ≤ b := by
  have hd := Nat.le_of_dvd (Nat.sub_pos_of_lt hlt) (Nat.dvd_sub hb ha)
  omega

theorem Walk.read (h : Walk step P extent) {p : Nat} (aligned : step ∣ p)
    (inside : p < extent) : P p := by
  induction h with
  | empty => omega
  | @visit i prev current ih =>
    by_cases earlier : p < i
    · exact ih earlier
    have := room aligned (Nat.dvd_add prev.exact (Nat.dvd_refl step)) inside
    have : p = i := by omega
    exact this.symm ▸ current

-- Recovery after a different load schedule, including a single field
-- read from a pair. The later storage must agree with the original loan.
theorem field {input later : Nat → Nat} {slot : Nat} {Q : Nat → Prop}
    (h : Walk step (fun base => Q (input (base + slot))) extent)
    (same : ∀ i, i < extent → later i = input i)
    {i : Nat} (hi : i < extent) (hs : i % step = slot) : Q (later i) := by
  have e : i - slot + slot = i := by
    have := Nat.mod_le i step
    omega
  have d : step ∣ i - slot := by
    have := Nat.mod_add_div i step
    exact ⟨i / step, by omega⟩
  have q : Q (input (i - slot + slot)) := h.read d (by omega)
  rwa [same i hi, ← e]

-- This is a byte extent statement only. A real base address must
-- separately support all offsets without machine-address wrap.
theorem groupedBytes {i n width bytes : Nat}
    (index : step ∣ i) (full : step ∣ n) (lt : i < n)
    (size : bytes ≤ step * width) :
    i * width + bytes ≤ n * width := by
  have := Nat.mul_le_mul_right width (room index full lt)
  rw [Nat.add_mul] at this
  omega

end Laser.RegionBounds
