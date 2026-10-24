import Validator.Utf8.Layer

/-!
[inferred] Generic block copying and zero-fill laws. No UTF-8 rules occur here.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — bounded scratch lanes.
-/
namespace Validator.Utf8.Layer
open Showcase

def fill (bs : List Byte) : List Byte := bs.take 16 ++ List.replicate (16-bs.length) 0

theorem packed_bytes (bs : List Byte) :
    bytes (pack 8 16 fun i => bs[i]?.getD 0) = fill bs := by
  apply List.ext_getElem?
  intro i
  by_cases hi : i < 16
  · have hl : (bytes (pack 8 16 fun j => bs[j]?.getD 0))[i]? = some (bs[i]?.getD 0) := by
      simp [bytes, List.getElem?_map, List.getElem?_range hi, lane_pack _ _ hi]
    rw [hl]
    by_cases hb : i < bs.length
    · have hm : i < min 16 bs.length := by omega
      simp [fill, List.getElem?_append, List.length_take, hm, List.getElem?_eq_getElem hb]
    · have hm : ¬i < min 16 bs.length := by omega
      have hn : bs[i]? = none := List.getElem?_eq_none_iff.mpr (by omega)
      have hr : i - min 16 bs.length < 16 - bs.length := by omega
      simp [fill, hn, List.getElem?_append, List.length_take, hm, hr]
  · have hl : (bytes (pack 8 16 fun j => bs[j]?.getD 0))[i]? = none :=
      List.getElem?_eq_none_iff.mpr (by simp; omega)
    rw [hl]
    have hn : (fill bs).length ≤ i := by simp [fill]; omega
    exact (List.getElem?_eq_none_iff.mpr hn).symm

def flatten (bs : List Byte) : List Byte :=
  if bs.isEmpty then [] else fill bs ++ flatten (bs.drop 16)
termination_by bs.length
decreasing_by
  have hn : bs.length > 0 := by cases bs <;> simp_all
  simp only [List.length_drop]; omega

def paddingCount (bs : List Byte) : Nat :=
  if bs.isEmpty then 0 else (16-bs.length) + paddingCount (bs.drop 16)
termination_by bs.length
decreasing_by
  have hn : bs.length > 0 := by cases bs <;> simp_all
  simp only [List.length_drop]; omega

theorem flatten_eq (bs : List Byte) :
    flatten bs = bs ++ List.replicate (paddingCount bs) 0 := by
  rw [flatten, paddingCount]
  by_cases he : bs.isEmpty = true
  · have hnil : bs = [] := by cases bs <;> simp_all
    subst bs; simp
  · simp only [he, Bool.false_eq_true, ↓reduceIte]
    rw [flatten_eq (bs.drop 16)]
    by_cases hl : 16 ≤ bs.length
    · have hz : 16-bs.length = 0 := by omega
      simp only [fill, hz, List.replicate_zero, List.append_nil, Nat.zero_add]
      rw [← List.append_assoc, List.take_append_drop]
    · have hle : bs.length ≤ 16 := by omega
      rw [List.drop_eq_nil_of_le hle]
      simp [fill, List.take_of_length_le hle, paddingCount]
termination_by bs.length
decreasing_by
  have hn : bs.length > 0 := by cases bs <;> simp_all
  simp only [List.length_drop]; omega

end Validator.Utf8.Layer
