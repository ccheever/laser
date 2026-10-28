import Tile.Binary

namespace Tile.Q4

open Binary

-- @ref LLP 0010#572-what-laser-offers-on-inference — [inferred] prove unpacking and dequantization against the pinned q4b32 layout.

abbrev Byte := Fin 256

/-- Exactly eighteen bytes; the first two are the little-endian fp16 scale. -/
abbrev Block := Fin 18 → Byte

def scaleWord (b : Block) : Nat := (b 0).val + 256 * (b 1).val

def scaleWordImpl (b : Block) : Nat := (b 0).val ||| ((b 1).val <<< 8)

theorem scale_word_exact (b : Block) : scaleWordImpl b = scaleWord b := by
  have h : (b 0).val < 2 ^ 8 := (b 0).isLt
  rw [scaleWordImpl, Nat.or_comm, ← Nat.shiftLeft_add_eq_or_of_lt h]
  simp [scaleWord, Nat.shiftLeft_eq, Nat.mul_comm, Nat.add_comm]

theorem scale_word_bound (b : Block) : scaleWord b < 65536 := by
  have h0 := (b 0).isLt
  have h1 := (b 1).isLt
  unfold scaleWord
  omega

def exponent16 (bits : Nat) : Nat := bits / 1024 % 32

def fraction16 (bits : Nat) : Nat := bits % 1024

/-- Exponent field 31 (both infinities and all NaNs) is explicitly excluded. -/
def Finite16 (bits : Nat) : Prop := exponent16 bits < 31

/-- Exact finite binary16 interpretation. For exponent zero this covers
subnormals and both signs of zero; otherwise it includes the implicit bit. -/
def halfSpec (bits : Nat) : Number :=
  let e := exponent16 bits
  let f := fraction16 bits
  ⟨decide (bits / 32768 % 2 = 1), if e = 0 then f else 1024 + f,
    if e = 0 then -24 else (e : Int) - 25⟩

def value16 (bits : Nat) : Rat := value (halfSpec bits)

/-- The bit operations performed when unpacking the fp16 scale. -/
def halfImpl (bits : Nat) : Number :=
  let e := (bits >>> 10) &&& 31
  let f := bits &&& 1023
  ⟨decide (((bits >>> 15) &&& 1) = 1), if e = 0 then f else 1024 + f,
    if e = 0 then -24 else (e : Int) - 25⟩

theorem half_unpack_exact (bits : Nat) : halfImpl bits = halfSpec bits := by
  have h1 (n : Nat) : n &&& 1 = n % 2 := Nat.and_two_pow_sub_one_eq_mod n 1
  have h5 (n : Nat) : n &&& 31 = n % 32 := Nat.and_two_pow_sub_one_eq_mod n 5
  have h10 (n : Nat) : n &&& 1023 = n % 1024 := Nat.and_two_pow_sub_one_eq_mod n 10
  simp only [halfImpl, halfSpec, exponent16, fraction16, h1, h5, h10,
    Nat.shiftRight_eq_div_pow]
  rfl

/-- Specification: low nibbles precede high nibbles, rather than interleaving. -/
def nibbleSpec (b : Block) (i : Fin 32) : Nat :=
  if h : i.val < 16 then (b ⟨2 + i.val, by omega⟩).val % 16
  else (b ⟨2 + (i.val - 16), by have := i.isLt; omega⟩).val / 16

/-- Implementation: byte offset modulo sixteen, shift by zero or four, mask. -/
def nibbleImpl (b : Block) (i : Fin 32) : Nat :=
  ((b ⟨2 + i.val % 16, by have := Nat.mod_lt i.val (by decide : 0 < 16); omega⟩).val
    >>> (if i.val < 16 then 0 else 4)) &&& 15

theorem nibble_exact (b : Block) (i : Fin 32) : nibbleImpl b i = nibbleSpec b i := by
  have h4 (n : Nat) : n &&& 15 = n % 16 := Nat.and_two_pow_sub_one_eq_mod n 4
  have hi := i.isLt
  unfold nibbleImpl nibbleSpec
  split <;> rename_i h
  · simp [Nat.mod_eq_of_lt h, h4, Nat.shiftRight_eq_div_pow]
  · have hm : i.val % 16 = i.val - 16 := by omega
    simp only [hm, Nat.shiftRight_eq_div_pow, h4]
    have hb := (b ⟨2 + (i.val - 16), by omega⟩).isLt
    apply Nat.mod_eq_of_lt
    omega

theorem nibble_bound (b : Block) (i : Fin 32) : nibbleSpec b i < 16 := by
  unfold nibbleSpec
  split
  · exact Nat.mod_lt _ (by decide)
  · rename_i h
    have hi := i.isLt
    have hb := (b ⟨2 + (i.val - 16), by omega⟩).isLt
    omega

def centered (q : Nat) : Int := (q : Int) - 8

def decode (b : Block) (i : Fin 32) : Rat :=
  value16 (scaleWord b) * (centered (nibbleSpec b i) : Rat)

theorem half_bounds {bits : Nat} (hf : Finite16 bits) :
    (halfSpec bits).significand < 2048 ∧
    -24 ≤ (halfSpec bits).exponent ∧ (halfSpec bits).exponent ≤ 5 := by
  have he : exponent16 bits < 31 := hf
  have hfrac : fraction16 bits < 1024 := Nat.mod_lt _ (by decide)
  by_cases hz : exponent16 bits = 0
  · simp only [halfSpec, hz, ↓reduceIte]
    omega
  · simp only [halfSpec, hz, ↓reduceIte]
    omega

theorem half_fits32 {bits : Nat} (hf : Finite16 bits) : Fits32 (halfSpec bits) := by
  have hb := half_bounds hf
  unfold Fits32
  omega

theorem centered_bounds {q : Nat} (hq : q < 16) :
    -8 ≤ centered q ∧ centered q ≤ 7 ∧ (centered q).natAbs ≤ 8 := by
  unfold centered
  omega

theorem factor_fits32 {q : Nat} (hq : q < 16) : Fits32 (ofInt (centered q)) := by
  have hb := centered_bounds hq
  simp only [Fits32, ofInt]
  omega

theorem product_fits32 {bits q : Nat} (hf : Finite16 bits) (hq : q < 16) :
    Fits32 (mul (halfSpec bits) (ofInt (centered q))) := by
  have hb := half_bounds hf
  have hc := centered_bounds hq
  simp only [Fits32, mul, ofInt]
  have hp : (halfSpec bits).significand * (centered q).natAbs ≤ 2047 * 8 :=
    Nat.mul_le_mul (by omega) hc.2.2
  omega

theorem scale_conversion_exact (b : Block) (hf : Finite16 (scaleWord b)) :
    round32 (halfImpl (scaleWordImpl b)) = some (halfSpec (scaleWord b)) := by
  rw [scale_word_exact, half_unpack_exact]
  exact round32_exact (half_fits32 hf)

/-- Convert the unpacked half and the centered integer to fp32, then perform
one fp32 multiplication with RNE. `none` means fp32 overflow only. This
function does not reject nonfinite fp16 scales: exponent field 31 decodes as an
ordinary finite number here, so every headline theorem takes `Finite16` as a
premise instead. -/
def implementation (b : Block) (i : Fin 32) : Option Number := do
  let d ← round32 (halfImpl (scaleWordImpl b))
  let k ← round32 (ofInt (centered (nibbleImpl b i)))
  round32 (mul d k)

theorem dequantization_exact (b : Block) (i : Fin 32) (hf : Finite16 (scaleWord b)) :
    implementation b i = some (mul (halfSpec (scaleWord b)) (ofInt (centered (nibbleSpec b i)))) := by
  unfold implementation
  rw [scale_conversion_exact b hf, nibble_exact,
    round32_exact (factor_fits32 (nibble_bound b i))]
  exact round32_exact (product_fits32 hf (nibble_bound b i))

theorem product_representable (b : Block) (i : Fin 32) (hf : Finite16 (scaleWord b)) :
    Representable32 (decode b i) := by
  refine ⟨mul (halfSpec (scaleWord b)) (ofInt (centered (nibbleSpec b i))),
    product_fits32 hf (nibble_bound b i), ?_⟩
  rw [mul_value, ofInt_value]
  rfl

theorem implementation_eq_spec (b : Block) (i : Fin 32) (hf : Finite16 (scaleWord b)) :
    (implementation b i).map value = some (decode b i) := by
  rw [dequantization_exact b i hf]
  simp only [Option.map_some, mul_value, ofInt_value]
  rfl

end Tile.Q4
