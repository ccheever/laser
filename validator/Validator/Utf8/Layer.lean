import Validator.Showcase.Variant.LayerOps

/-!
[inferred] Reusable vector layer; these laws contain no UTF-8 tables or predicates.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — lane-level composition.
-/
namespace Validator.Utf8.Layer
open Showcase

@[simp] theorem lane_xor (a b : V128) (i : Nat) :
    lane (a ^^^ b) i = lane a i ^^^ lane b i := BitVec.extractLsb'_xor

@[simp] theorem truth_xor (a b : Bool) : truthByte a ^^^ truthByte b = truthByte (a ^^ b) := by
  cases a <;> cases b <;> decide

@[simp] theorem truth_zero (a : Bool) : (truthByte a == 0) = !a := by
  cases a <;> decide

def preceding (previous input : V128) (i distance : Nat) : Byte :=
  if distance ≤ i then lane input (i-distance) else lane previous (16+i-distance)

theorem lane_previous (previous input : V128) (i distance : Nat)
    (hi : i < 16) (hd : distance ≤ 16) :
    lane (vext previous input (16-distance)) i = preceding previous input i distance := by
  simp only [vext, lane_pack _ _ hi, preceding]
  split <;> split <;> rename_i h h' <;> try omega
  · congr 1; omega
  · congr 1; omega

def bytes (v : V128) : List Byte := (List.range 16).map (lane v)

theorem range16 : List.range 16 = [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15] := by decide

@[simp] theorem bytes_length (v : V128) : (bytes v).length = 16 := by simp [bytes]

@[simp] theorem bytes_get (v : V128) (i : Nat) (hi : i < 16) :
    (bytes v)[i]?.getD 0 = lane v i := by simp [bytes, hi]

end Validator.Utf8.Layer
