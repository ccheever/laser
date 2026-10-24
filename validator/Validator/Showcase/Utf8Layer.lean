import Validator.Showcase.FragmentExt
import Validator.Utf8.LayerChunks
import Validator.Utf8.Lookup

/-!
[inferred] Generic vector reduction, zero tests, and byte-array laws.
-- @ref LLP 0002.003#113-s1-the-crux — reusable layer separate from program obligations.
-/
namespace Validator.Showcase.Utf8Layer
open Validator.Utf8

set_option linter.unusedSimpArgs false
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

theorem vec_ext (a b : V128) (h : ∀ i, i < 16 → lane a i = lane b i) : a = b := by
  apply BitVec.eq_of_getLsbD_eq
  intro j hj
  have hb := congrArg (fun x : Byte => x.getLsbD (j%8)) (h (j/8) (by omega))
  simpa [lane, BitVec.getLsbD_extractLsb', Nat.mod_lt, Nat.div_add_mod, Nat.mul_comm] using hb

theorem zero_iff (v : V128) : Lookup.allZero v = true ↔ v = 0 := by
  simp only [Lookup.allZero, List.all_eq_true, List.mem_range, beq_iff_eq]
  constructor
  · intro h; apply vec_ext; intro i hi; simpa [lane] using h i hi
  · intro h i _; simp [h, lane]

theorem zero_or (a b : V128) :
    Lookup.allZero (a ||| b) = (Lookup.allZero a && Lookup.allZero b) := by
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.and_eq_true, zero_iff]
  exact BitVec.or_eq_zero_iff

theorem fold_max_le (v : V128) (xs : List Nat) (a b : Byte) :
    (xs.foldl (fun a i => if a < lane v i then lane v i else a) a ≤ b) ↔
    a ≤ b ∧ ∀ i ∈ xs, lane v i ≤ b := by
  induction xs generalizing a with
  | nil => simp
  | cons i xs ih =>
    rw [List.foldl_cons, ih]
    have hh : (if a < lane v i then lane v i else a) ≤ b ↔ a ≤ b ∧ lane v i ≤ b := by
      simp only [BitVec.le_def, BitVec.lt_def]
      split <;> simp_all <;> omega
    rw [hh]
    simp only [List.mem_cons, forall_eq_or_imp]
    exact and_assoc

theorem umax_le (v : V128) (b : Byte) :
    FragmentExt.umax v ≤ b ↔ ∀ i, i < 16 → lane v i ≤ b := by
  rw [FragmentExt.umax, fold_max_le]
  simp [BitVec.le_def]

theorem umax_zero (v : V128) :
    (FragmentExt.umax v == 0) = Lookup.allZero v := by
  apply Bool.eq_iff_iff.mpr
  simp only [beq_iff_eq, zero_iff]
  constructor
  · intro h
    apply vec_ext
    intro i hi
    have hz : lane v i ≤ 0 := (umax_le v 0).mp (by rw [h]; exact BitVec.le_refl _) i hi
    have he : lane v i = 0 := by apply BitVec.eq_of_toNat_eq; simpa [BitVec.le_def] using hz
    simpa [lane] using he
  · intro h; subst v
    apply BitVec.eq_of_toNat_eq
    have hz := (umax_le (0 : V128) 0).mpr (by intros; simp [lane, BitVec.le_def])
    simpa [BitVec.le_def] using hz

theorem fmov_byte (b : Byte) :
    (((b.setWidth 128).extractLsb' 0 32).setWidth 64) = b.setWidth 64 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  by_cases h : i < 8
  · simp [BitVec.getLsbD_setWidth, BitVec.getLsbD_extractLsb', hi, show i < 32 by omega, show i < 128 by omega]
  · have hb : b.getLsbD i = false := BitVec.getLsbD_of_ge b i (by omega)
    simp [BitVec.getLsbD_setWidth, BitVec.getLsbD_extractLsb', hb]

theorem byte_ascii : ∀ b : Byte, b.getLsbD 7 = false ↔ b ≤ 127 := by decide

theorem umax_ascii (v : V128) :
    (FragmentExt.umax v).getLsbD 7 = false ↔ ∀ i, i < 16 → lane v i ≤ 127 := by
  rw [byte_ascii, umax_le]

/-- [inferred] Logical bytes, with no dependence on caller padding. -/
def bytes (m : Mem) (src : Addr) (n : Nat) : List Byte :=
  (List.range n).map fun i => m (src + BitVec.ofNat 64 i)

@[simp] theorem bytes_length (m : Mem) (src : Addr) (n : Nat) :
    (bytes m src n).length = n := by simp [bytes]

@[simp] theorem bytes_get (m : Mem) (src : Addr) (n i : Nat) (hi : i < n) :
    (bytes m src n)[i]?.getD 0 = m (src + BitVec.ofNat 64 i) := by
  simp [bytes, List.getElem?_map, List.getElem?_range hi]

theorem bytes_add (m : Mem) (src : Addr) (n k : Nat) :
    bytes m src (n+k) = bytes m src n ++ bytes m (src + BitVec.ofNat 64 n) k := by
  simp only [bytes, List.range_add, List.map_append, List.map_map]
  congr 1
  apply List.map_congr_left
  intro i _
  simp [BitVec.ofNat_add, BitVec.add_assoc, Nat.add_comm]

theorem load_bytes (m : Mem) (src : Addr) :
    Utf8.Layer.bytes (m.readLE src 16) = bytes m src 16 := by
  simp only [Utf8.Layer.bytes, bytes]
  apply List.map_congr_left
  intro i hi
  exact lane_load m src i (List.mem_range.mp hi)

@[simp] theorem low_ofNat (r : Nat) :
    (BitVec.ofNat 64 r).extractLsb' 0 8 = BitVec.ofNat 8 r := by
  apply BitVec.eq_of_toNat_eq
  simp [BitVec.extractLsb', Nat.mod_mod_of_dvd]

theorem flatten_aligned (bs : List Byte) (h : bs.length % 16 = 0) :
    Utf8.Layer.flatten bs = bs := by
  rw [Utf8.Layer.flatten]
  by_cases he : bs.isEmpty = true
  · have hn : bs = [] := by cases bs <;> simp_all
    simp [hn]
  · have hl : 16 ≤ bs.length := by
      have hn : 0 < bs.length := by cases bs <;> simp_all
      omega
    simp only [he,Bool.false_eq_true,↓reduceIte,Utf8.Layer.fill,
      show 16-bs.length = 0 by omega,List.replicate_zero,List.append_nil]
    rw [flatten_aligned (bs.drop 16) (by simp only [List.length_drop]; omega)]
    exact List.take_append_drop 16 bs
termination_by bs.length
decreasing_by simp only [List.length_drop]; omega

theorem preceding_shift (previous input : V128) (i d : Nat) :
    Layer.preceding previous input (i+1) (d+1) = Layer.preceding previous input i d := by
  dsimp [Layer.preceding]
  split <;> split <;> rename_i h h' <;> try omega
  all_goals congr 1 <;> omega

theorem or_ascii (a b : Byte) : a ||| b ≤ 127 ↔ a ≤ 127 ∧ b ≤ 127 := by
  rw [← byte_ascii,← byte_ascii,← byte_ascii]
  simpa only [BitVec.getLsbD_or] using (Bool.or_eq_false_iff (x := a.getLsbD 7) (y := b.getLsbD 7))

theorem byte_w32_zero : ∀ b : Byte,
    b.setWidth 32 = (0#32) ↔ b = 0 := by decide

theorem umax_w32_zero (v : V128) :
    (FragmentExt.umax v).setWidth 32 = (0#32) ↔ Lookup.allZero v = true := by
  rw [byte_w32_zero]
  simpa using Bool.eq_iff_iff.mp (umax_zero v)

end Validator.Showcase.Utf8Layer
