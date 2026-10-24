import Validator.Utf8.Classes
import Validator.Utf8.Layer

/-!
[inferred] UTF-8-specific scalar windows and their correspondence to literal
NEON lanes. Generic EXT, XOR, and packing facts remain in Layer.lean.
-- @ref LLP 0002.003#113-s1-the-crux — byte-level obligations separated from layer lemmas.
-/
namespace Validator.Utf8
open Showcase

def errorByte (p3 p2 p1 b : Byte) : Byte :=
  firstBits p1 &&& secondBits b ^^^
    (truthByte (decide (0xe0 ≤ p2) ^^ decide (0xf0 ≤ p3)) &&& 0x80)

def doneByte (p3 p2 p1 : Byte) : Bool :=
  decide (p1 ≤ 0xbf) && decide (p2 ≤ 0xdf) && decide (p3 ≤ 0xef)

def scanByte (p3 p2 p1 : Byte) : List Byte → Bool
  | [] => doneByte p3 p2 p1
  | b :: bs => errorByte p3 p2 p1 b == 0 && scanByte p2 p1 b bs

theorem error_class (p3 p2 p1 b : Byte) :
    errorByte p3 p2 p1 b = errorClass (classify p3) (classify p2) (classify p1) (classify b) := by
  simp only [errorByte, errorClass, specialClass, first_class p1, second_class b,
    third_class, fourth_class]

theorem done_class (p3 p2 p1 : Byte) :
    doneByte p3 p2 p1 = clean (classify p3) (classify p2) (classify p1) := by
  have h1 : decide (p1 ≤ 0xbf) = decide ((classify p1).val < 4) :=
    congrArg Prod.fst (eof_class p1)
  have h2 : decide (p2 ≤ 0xdf) = decide ((classify p2).val < 6) :=
    congrArg (fun t => t.2.1) (eof_class p2)
  have h3 : decide (p3 ≤ 0xef) = decide ((classify p3).val < 10) :=
    congrArg (fun t => t.2.2) (eof_class p3)
  simp only [doneByte, clean, h1, h2, h3]

theorem scan_class (bs : List Byte) (p3 p2 p1 : Byte) :
    scanByte p3 p2 p1 bs = scan (classify p3) (classify p2) (classify p1) (bs.map classify) := by
  induction bs generalizing p3 p2 p1 with
  | nil => exact done_class p3 p2 p1
  | cons b bs ih => simp only [List.map, scanByte, scan, error_class, ih]

theorem lane_special (input prev1 : V128) (i : Nat) (hi : i < 16) :
    lane (Lookup.special input prev1) i = firstBits (lane prev1 i) &&& secondBits (lane input i) := by
  simp only [Lookup.special, lane_and, lane_tbl _ _ _ hi, lane_vshr _ _ _ hi,
    lane_splat _ _ hi, firstBits, secondBits]

theorem lane_errors (previous input : V128) (i : Nat) (hi : i < 16) :
    lane (Lookup.errors previous input) i =
      errorByte (Layer.preceding previous input i 3) (Layer.preceding previous input i 2)
        (Layer.preceding previous input i 1) (lane input i) := by
  simp only [Lookup.errors, Layer.lane_xor, lane_and, lane_special _ _ _ hi,
    vge, lane_zip _ _ _ _ hi, lane_splat _ _ hi, Layer.truth_xor, errorByte,
    Layer.lane_previous _ _ _ 1 hi (by decide),
    Layer.lane_previous _ _ _ 2 hi (by decide),
    Layer.lane_previous _ _ _ 3 hi (by decide)]

theorem block_scan (previous input : V128) (bs : List Byte) :
    (Lookup.allZero (Lookup.errors previous input) &&
      scanByte (lane input 13) (lane input 14) (lane input 15) bs) =
    scanByte (lane previous 13) (lane previous 14) (lane previous 15) (Layer.bytes input ++ bs) := by
  simp only [Lookup.allZero, Layer.bytes, Layer.range16, List.all_cons, List.all_nil,
    List.map_cons, List.map_nil, List.cons_append, List.nil_append, scanByte,
    Bool.and_true, Bool.and_assoc]
  rw [lane_errors previous input 0 (by decide)]
  rw [lane_errors previous input 1 (by decide)]
  rw [lane_errors previous input 2 (by decide)]
  rw [lane_errors previous input 3 (by decide)]
  rw [lane_errors previous input 4 (by decide)]
  rw [lane_errors previous input 5 (by decide)]
  rw [lane_errors previous input 6 (by decide)]
  rw [lane_errors previous input 7 (by decide)]
  rw [lane_errors previous input 8 (by decide)]
  rw [lane_errors previous input 9 (by decide)]
  rw [lane_errors previous input 10 (by decide)]
  rw [lane_errors previous input 11 (by decide)]
  rw [lane_errors previous input 12 (by decide)]
  rw [lane_errors previous input 13 (by decide)]
  rw [lane_errors previous input 14 (by decide)]
  rw [lane_errors previous input 15 (by decide)]
  dsimp only [Layer.preceding]
  rfl

set_option maxRecDepth 4096
set_option maxHeartbeats 4000000

theorem done_not_gt (b c : Byte) :
    (truthByte (decide (c < b)) == 0) = decide (b ≤ c) := by
  by_cases h : c < b
  · have hn : ¬b ≤ c := by
      simp only [BitVec.lt_def, BitVec.le_def] at *
      omega
    simp [truthByte, h, hn]
  · have hn : b ≤ c := by
      simp only [BitVec.lt_def, BitVec.le_def] at *
      omega
    simp [truthByte, h, hn]

theorem byte_le_ff (b : Byte) : decide (b ≤ 0xff) = true := by
  have h : b ≤ 0xff := by
    change b.toNat ≤ 255
    have := b.isLt
    omega
  simp only [h, decide_true]

theorem lane_incomplete (input : V128) (i : Nat) (hi : i < 16) :
    lane (Lookup.incomplete input) i =
      truthByte (decide ((if i = 15 then 0xbf else if i = 14 then 0xdf else
        if i = 13 then 0xef else 0xff) < lane input i)) := by
  simp only [Lookup.incomplete, vgt, lane_zip _ _ _ _ hi, lane_pack _ _ hi]

theorem block_done (input : V128) :
    Lookup.allZero (Lookup.incomplete input) =
      doneByte (lane input 13) (lane input 14) (lane input 15) := by
  simp only [Lookup.allZero, Layer.range16, List.all_cons, List.all_nil]
  rw [lane_incomplete input 0 (by decide)]
  rw [lane_incomplete input 1 (by decide)]
  rw [lane_incomplete input 2 (by decide)]
  rw [lane_incomplete input 3 (by decide)]
  rw [lane_incomplete input 4 (by decide)]
  rw [lane_incomplete input 5 (by decide)]
  rw [lane_incomplete input 6 (by decide)]
  rw [lane_incomplete input 7 (by decide)]
  rw [lane_incomplete input 8 (by decide)]
  rw [lane_incomplete input 9 (by decide)]
  rw [lane_incomplete input 10 (by decide)]
  rw [lane_incomplete input 11 (by decide)]
  rw [lane_incomplete input 12 (by decide)]
  rw [lane_incomplete input 13 (by decide)]
  rw [lane_incomplete input 14 (by decide)]
  rw [lane_incomplete input 15 (by decide)]
  simp +decide only [done_not_gt, byte_le_ff, Bool.true_and, Bool.and_true,
    doneByte, ite_true, ite_false]
  simp only [Bool.and_comm]

end Validator.Utf8
