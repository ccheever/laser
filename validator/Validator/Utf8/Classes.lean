import Validator.Utf8.Spec
import Validator.Utf8.Lookup

/-!
[inferred] Fourteen interval classes preserve every table intersection and
Table 3-7 predicate. These are proof machinery, outside the trusted spec.
-- @ref LLP 0002.003#113-s1-the-crux — kernel-decided finite classifier identities.
-/
namespace Validator.Utf8
open Showcase
abbrev Class := Fin 14

def classify (b : Byte) : Class :=
  if b < 0x80 then 0 else if b < 0x90 then 1 else
  if b < 0xa0 then 2 else if b < 0xc0 then 3 else
  if b < 0xc2 then 4 else if b < 0xe0 then 5 else
  if b < 0xe1 then 6 else if b < 0xed then 7 else
  if b < 0xee then 8 else if b < 0xf0 then 9 else
  if b < 0xf1 then 10 else if b < 0xf4 then 11 else
  if b < 0xf5 then 12 else 13

def reprByte (c : Class) : Byte :=
  BitVec.ofNat 8 (#[0,0x80,0x90,0xa0,0xc0,0xc2,0xe0,0xe1,0xed,0xee,0xf0,0xf1,0xf4,0xf5][c.val]!)

def firstBits (b : Byte) : Byte :=
  tableByte Lookup.firstHigh (b >>> 4) &&& tableByte Lookup.firstLow (b &&& 15)
def secondBits (b : Byte) : Byte := tableByte Lookup.secondHigh (b >>> 4)

def specialClass (a b : Class) : Byte := firstBits (reprByte a) &&& secondBits (reprByte b)
def third (c : Class) : Bool := 6 ≤ c.val
def fourth (c : Class) : Bool := 10 ≤ c.val

def errorClass (p3 p2 p1 b : Class) : Byte :=
  specialClass p1 b ^^^ (truthByte (third p2 ^^ fourth p3) &&& 0x80)
def clean (p3 p2 p1 : Class) : Bool := p1.val < 4 && p2.val < 6 && p3.val < 10

def scan (p3 p2 p1 : Class) : List Class → Bool
  | [] => clean p3 p2 p1
  | b :: bs => errorClass p3 p2 p1 b == 0 && scan p2 p1 b bs

def classValid (bs : List Class) : Bool := Spec.valid (bs.map reprByte)

set_option maxRecDepth 4096
set_option maxHeartbeats 4000000

theorem first_class : ∀ b : Byte, firstBits b = firstBits (reprByte (classify b)) := by decide
theorem second_class : ∀ b : Byte, secondBits b = secondBits (reprByte (classify b)) := by decide
theorem third_class : ∀ b : Byte, decide (0xe0 ≤ b) = third (classify b) := by decide
theorem fourth_class : ∀ b : Byte, decide (0xf0 ≤ b) = fourth (classify b) := by decide

theorem eof_class : ∀ b : Byte,
    (decide (b ≤ 0xbf), decide (b ≤ 0xdf), decide (b ≤ 0xef)) =
    (decide ((classify b).val < 4), decide ((classify b).val < 6), decide ((classify b).val < 10)) := by decide

theorem ascii_repr : ∀ b : Byte, (reprByte (classify b) ≤ 0x7f) ↔ (b ≤ 0x7f) := by decide

theorem cont_repr : ∀ b : Byte, (Spec.continuation) (reprByte (classify b)) = (Spec.continuation) b := by decide

theorem lead2_repr : ∀ b : Byte, (Spec.between 0xc2 0xdf) (reprByte (classify b)) = (Spec.between 0xc2 0xdf) b := by decide

theorem e0_repr : ∀ b : Byte, (fun b : Byte => b == 0xe0) (reprByte (classify b)) = (fun b : Byte => b == 0xe0) b := by decide

theorem a0_repr : ∀ b : Byte, (Spec.between 0xa0 0xbf) (reprByte (classify b)) = (Spec.between 0xa0 0xbf) b := by decide

theorem e1_repr : ∀ b : Byte, (Spec.between 0xe1 0xec) (reprByte (classify b)) = (Spec.between 0xe1 0xec) b := by decide

theorem ed_repr : ∀ b : Byte, (fun b : Byte => b == 0xed) (reprByte (classify b)) = (fun b : Byte => b == 0xed) b := by decide

theorem le9f_repr : ∀ b : Byte, (Spec.between 0x80 0x9f) (reprByte (classify b)) = (Spec.between 0x80 0x9f) b := by decide

theorem ee_repr : ∀ b : Byte, (Spec.between 0xee 0xef) (reprByte (classify b)) = (Spec.between 0xee 0xef) b := by decide

theorem f0_repr : ∀ b : Byte, (fun b : Byte => b == 0xf0) (reprByte (classify b)) = (fun b : Byte => b == 0xf0) b := by decide

theorem ge90_repr : ∀ b : Byte, (Spec.between 0x90 0xbf) (reprByte (classify b)) = (Spec.between 0x90 0xbf) b := by decide

theorem f1_repr : ∀ b : Byte, (Spec.between 0xf1 0xf3) (reprByte (classify b)) = (Spec.between 0xf1 0xf3) b := by decide

theorem f4_repr : ∀ b : Byte, (fun b : Byte => b == 0xf4) (reprByte (classify b)) = (fun b : Byte => b == 0xf4) b := by decide

theorem le8f_repr : ∀ b : Byte, (Spec.between 0x80 0x8f) (reprByte (classify b)) = (Spec.between 0x80 0x8f) b := by decide


theorem valid_classify (bs : List Byte) :
    Spec.valid ((bs.map classify).map reprByte) = Spec.valid bs := by
  cases bs with
  | nil => rfl
  | cons a rest =>
    have i1 := valid_classify rest
    cases rest with
    | nil => simp only [List.map, Spec.valid, ascii_repr]
    | cons b rest =>
      have i2 := valid_classify rest
      cases rest with
      | nil =>
        simp only [List.map] at *
        simp only [Spec.valid, ascii_repr, lead2_repr, cont_repr]
      | cons c rest =>
        have i3 := valid_classify rest
        cases rest with
        | nil =>
          simp only [List.map] at *
          simp only [Spec.valid, ascii_repr, lead2_repr, cont_repr,
            e0_repr, a0_repr, e1_repr, ed_repr, le9f_repr, ee_repr]
        | cons d rest =>
          have i4 := valid_classify rest
          simp only [List.map] at *
          simp only [Spec.valid, ascii_repr, lead2_repr, cont_repr,
            e0_repr, a0_repr, e1_repr, ed_repr, le9f_repr, ee_repr,
            f0_repr, ge90_repr, f1_repr, f4_repr, le8f_repr, i1, i2, i3, i4]
termination_by bs.length

end Validator.Utf8
