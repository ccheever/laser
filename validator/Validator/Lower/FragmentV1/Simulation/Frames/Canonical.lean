import Validator.Lower.FragmentV1.CallComposition

/-!
[inferred] Result stores use the declared scalar width, while BindingRel
requires the entire eight-byte slot to stay canonical. Preserve the old zero
high bytes explicitly rather than treating a narrow store as a full-slot store.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — canonical home bits survive result copies and inout writes.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false

theorem writeLE_byte (mem : Mem) (addr : Addr) (bytes : Nat) (value : BitVec (8 * bytes))
    (bound : bytes ≤ 2^64) (i : Nat) (hi : i < bytes) :
    (mem.writeLE addr bytes value) (addr + BitVec.ofNat 64 i) = value.extractLsb' (8*i) 8 := by
  rw [← Showcase.readLE_byte (mem.writeLE addr bytes value) addr bytes i hi,
    readLE_writeLE mem addr bytes value bound]

theorem extended_high_byte (value : BitVec width) (i : Nat) (high : width ≤ 8*i) :
    (value.setWidth 64).extractLsb' (8*i) 8 = 0 := by
  apply BitVec.eq_of_getLsbD_eq
  intro k hk
  simp only [BitVec.getLsbD_extractLsb', BitVec.getLsbD_setWidth]
  have zero : value.getLsbD (8*i+k) = false := by
    apply Bool.eq_false_iff.mpr
    intro bit
    have := BitVec.lt_of_getLsbD bit
    omega
  simp [zero]

theorem scalar_bits_high (ty : Ty) (value : Value) (scalar : ty ≠ .lane128)
    (typed : ty.accepts value = true) (i : Nat) (high : ty.bytes ≤ i) :
    (valueBits value).extractLsb' (8*i) 8 = 0 := by
  cases ty with
  | lane128 => exact False.elim (scalar rfl)
  | bool =>
    cases value with
    | lane128 bits => simp [Ty.accepts] at typed
    | bits width bits => simp [Ty.accepts] at typed
    | bool b =>
      have bit : valueBits (.bool b) = (if b then (1#1) else (0#1)).setWidth 64 := by
        cases b <;> rfl
      rw [bit]
      apply extended_high_byte
      change 1 ≤ i at high
      omega
  | int width sign kind =>
    have widthBEq (a b : Width) : (a == b) = decide (a = b) := by
      cases a <;> cases b <;> rfl
    cases value with
    | lane128 bits => simp [Ty.accepts] at typed
    | bool b => simp [Ty.accepts] at typed
    | bits other bits =>
      have same : width = other := by simpa [Ty.accepts, widthBEq] using typed
      subst other
      cases width
      all_goals apply extended_high_byte
      all_goals simp only [Ty.bytes, Width.bits] at high ⊢
      all_goals omega

theorem read_typed (ty : Ty) (mem : Mem) (addr : Addr) :
    ty.accepts (ty.read mem addr) = true := by
  cases ty with
  | bool => rfl
  | lane128 => rfl
  | int width sign kind => cases width <;> rfl

theorem scalar_size_bytes (ty : Ty) (scalar : ty ≠ .lane128) :
    (scalarSize ty).bytes = ty.bytes ∧ ty.bytes ≤ 8 := by
  cases ty with
  | lane128 => exact False.elim (scalar rfl)
  | bool => exact ⟨rfl, by decide⟩
  | int width sign kind => cases width <;> exact ⟨rfl, by simp [Ty.bytes, Width.bits]⟩

/-- With unchanged zero high bytes, a narrow store establishes the full slot. -/
theorem narrow_store_full_slot (mem : Mem) (addr : Addr) (bytes : Nat) (value : Addr)
    (bound : bytes ≤ 8)
    (oldHigh : ∀ i, bytes ≤ i → i < 8 → mem (addr + BitVec.ofNat 64 i) = 0)
    (valueHigh : ∀ i, bytes ≤ i → i < 8 → value.extractLsb' (8*i) 8 = 0) :
    (mem.writeLE addr bytes (value.setWidth (8*bytes))).readLE addr 8 = value := by
  calc
    _ = (mem.writeLE addr 8 value).readLE addr 8 := by
      apply Lower.readLE_congr
      intro i hi
      by_cases low : i < bytes
      · rw [writeLE_byte _ _ bytes _ (by omega) i low,
          writeLE_byte _ _ 8 _ (by decide) i hi,
          BitVec.extractLsb'_setWidth_of_le (by omega)]
      · rw [Showcase.writeLE_frame, writeLE_byte _ _ 8 _ (by decide) i hi,
          oldHigh i (by omega) hi, valueHigh i (by omega) hi]
        intro j hj same
        have equal := congrArg BitVec.toNat ((BitVec.add_right_inj addr).mp same)
        have ib : i < 2^64 := by omega
        have jb : j < 2^64 := by omega
        simp only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt ib, Nat.mod_eq_of_lt jb] at equal
        omega
    _ = value := readLE_writeLE mem addr 8 value (by decide)

theorem canonical_scalar_store (ty : Ty) (value : Value) (mem : Mem) (addr : Addr)
    (scalar : ty ≠ .lane128) (typed : ty.accepts value = true)
    (canonical : mem.readLE addr 8 = valueBits (ty.read mem addr)) :
    (mem.writeLE addr (scalarSize ty).bytes
      ((valueBits value).setWidth (8 * (scalarSize ty).bytes))).readLE addr 8 = valueBits value := by
  obtain ⟨size, bound⟩ := scalar_size_bytes ty scalar
  rw [size]
  apply narrow_store_full_slot mem addr ty.bytes (valueBits value) bound
  · intro i high hi
    have old := congrArg (fun bits : Addr => bits.extractLsb' (8*i) 8) canonical
    rw [Showcase.readLE_byte mem addr 8 i hi,
      scalar_bits_high ty (ty.read mem addr) scalar (read_typed ty mem addr) i high] at old
    exact old
  · intro i high _
    exact scalar_bits_high ty value scalar typed i high

theorem scalar_read_full_congr (ty : Ty) (left right : Mem) (addr : Addr) (scalar : ty ≠ .lane128)
    (full : left.readLE addr 8 = right.readLE addr 8) : ty.read left addr = ty.read right addr := by
  have bytes (j : Nat) (bound : j < 8) : left (addr + BitVec.ofNat 64 j) = right (addr + BitVec.ofNat 64 j) := by
    have extracted := congrArg (fun bits : Addr => bits.extractLsb' (8*j) 8) full
    simpa only [Showcase.readLE_byte _ addr 8 j bound] using extracted
  cases ty with
  | bool =>
    have byte : left addr = right addr := by simpa using bytes 0 (by decide)
    simp only [Ty.read, byte]
  | int width sign kind =>
    have bound : width.bits / 8 ≤ 8 := by cases width <;> decide
    exact congrArg (fun bits => Value.bits width (bits.setWidth width.bits))
      (Lower.readLE_congr left right addr (width.bits/8) (fun j hj => bytes j (by omega)))
  | lane128 => exact False.elim (scalar rfl)

theorem scalar_store_read (ty : Ty) (value : Value) (mem : Mem) (addr : Addr)
    (scalar : ty ≠ .lane128) (typed : ty.accepts value = true) :
    ty.read (mem.writeLE addr (scalarSize ty).bytes
      ((valueBits value).setWidth (8*(scalarSize ty).bytes))) addr = value := by
  cases ty with
  | lane128 => exact False.elim (scalar rfl)
  | bool =>
    cases value with
    | bits width bits => simp [Ty.accepts] at typed
    | lane128 bits => simp [Ty.accepts] at typed
    | bool b =>
      have byte := writeLE_byte mem addr 1 ((valueBits (.bool b)).setWidth 8) (by decide) 0 (by decide)
      have first : (mem.writeLE addr 1 ((valueBits (.bool b)).setWidth 8)) addr = (if b then 1 else 0) := by
        cases b <;> simpa [valueBits] using byte
      cases b <;> simp only [Ty.read, scalarSize, Arm64.Size.bytes, first] <;> rfl
  | int width sign kind =>
    have widthBEq (a b : Width) : (a == b) = decide (a = b) := by cases a <;> cases b <;> rfl
    cases value with
    | bool b => simp [Ty.accepts] at typed
    | lane128 bits => simp [Ty.accepts] at typed
    | bits other bits =>
      have equal : width = other := by simpa [Ty.accepts, widthBEq] using typed
      subst other
      cases width
      all_goals simp [Ty.read, scalarSize, Width.bits, Arm64.Size.bytes, valueBits,
        readLE_writeLE, BitVec.setWidth_setWidth_of_le]

theorem scalar_read_of_bits (ty : Ty) (value : Value) (mem : Mem) (addr : Addr)
    (scalar : ty ≠ .lane128) (typed : ty.accepts value = true)
    (full : mem.readLE addr 8 = valueBits value) : ty.read mem addr = value := by
  let zero : Mem := fun _ => 0
  have canonical : zero.readLE addr 8 = valueBits (ty.read zero addr) := by
    cases ty with
    | lane128 => exact False.elim (scalar rfl)
    | bool => simp [zero, Ty.read, valueBits, Mem.readLE]
    | int width sign kind => cases width <;> simp [zero, Ty.read, valueBits, Mem.readLE, Width.bits]
  let stored := zero.writeLE addr (scalarSize ty).bytes ((valueBits value).setWidth (8*(scalarSize ty).bytes))
  have storedFull := canonical_scalar_store ty value zero addr scalar typed canonical
  exact (scalar_read_full_congr ty mem stored addr scalar (full.trans storedFull.symm)).trans
    (scalar_store_read ty value zero addr scalar typed)

theorem copyResult_frame_canonical (s : Arm64.State) (result : Nat)
    (caller : FunctionFrame) (home : Home) (value : Value)
    (direct : home.indirect = false) (memory : home.register = none)
    (scalar : home.ty ≠ .lane128) (typed : home.ty.accepts value = true)
    (resultValue : s.mem.readLE (s.x 6 + BitVec.ofNat 64 result) 8 = valueBits value)
    (canonical : s.mem.readLE (s.x 6 + BitVec.ofNat 64 (caller.offset + home.offset)) 8 =
      valueBits (home.ty.read s.mem (s.x 6 + BitVec.ofNat 64 (caller.offset + home.offset)))) :
    (Lower.execList (copyResult result caller home) s).mem.readLE
      (s.x 6 + BitVec.ofNat 64 (caller.offset + home.offset)) 8 = valueBits value := by
  rw [copyResult_frame s result caller home direct memory scalar, resultValue]
  exact canonical_scalar_store home.ty value s.mem _ scalar typed canonical

theorem copyResult_indirect_canonical (s : Arm64.State) (result : Nat)
    (caller : FunctionFrame) (home : Home) (value : Value)
    (indirect : home.indirect = true) (scalar : home.ty ≠ .lane128)
    (typed : home.ty.accepts value = true)
    (resultValue : s.mem.readLE (s.x 6 + BitVec.ofNat 64 result) 8 = valueBits value)
    (canonical :
      let target := s.mem.readLE (s.x 6 + BitVec.ofNat 64 (caller.offset + home.offset)) 8
      s.mem.readLE target 8 = valueBits (home.ty.read s.mem target)) :
    (Lower.execList (copyResult result caller home) s).mem.readLE
      (s.mem.readLE (s.x 6 + BitVec.ofNat 64 (caller.offset + home.offset)) 8) 8 = valueBits value := by
  rw [copyResult_indirect s result caller home indirect scalar, resultValue]
  exact canonical_scalar_store home.ty value s.mem _ scalar typed canonical

#print axioms canonical_scalar_store
#print axioms scalar_read_of_bits
#print axioms copyResult_frame_canonical
#print axioms copyResult_indirect_canonical

end Validator.Lower.FragmentV1.Simulation.Frames
