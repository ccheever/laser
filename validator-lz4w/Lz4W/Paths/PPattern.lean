import Lz4W.Paths.PPeriodic

/-! [inferred] Bit-level facts for the offset 1/2/4 pattern builders. All bit
positions are split finitely in the kernel; the loaded bytes remain symbolic.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — small-period repeated vectors.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def pattern1 (x : BitVec 8) : BitVec 128 := Arm64.lanes 8 (fun _ => x)

def repeat2Word (x : BitVec 16) : BitVec 64 :=
  let a := x.setWidth 64 ||| (x.setWidth 64 <<< 16)
  a ||| (a <<< 32)

def repeat4Word (x : BitVec 32) : BitVec 64 :=
  x.setWidth 64 ||| (x.setWidth 64 <<< 32)

def pattern2 (x : BitVec 16) : BitVec 128 := repeat2Word x ++ repeat2Word x

def pattern4 (x : BitVec 32) : BitVec 128 := repeat4Word x ++ repeat4Word x

theorem insert_halves (old : BitVec 128) (x : BitVec 64) :
    insertLane 64 (insertLane 64 old 0 x) 1 x = x ++ x := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  have bits : ∀ j : Fin 128,
      (insertLane 64 (insertLane 64 old 0 x) 1 x).getLsbD j.val =
        (x ++ x).getLsbD j.val := by
    simp only [BitVec.getLsbD_append]
    simp [Fin.forall_fin_succ, insertLane]
  exact bits ⟨i, hi⟩

theorem pattern1_byte (x : BitVec 8) (j : Nat) (hj : j < 16) :
    Showcase.lane (pattern1 x) j = x := by
  rw [pattern1, Lower.lanes_pack]
  exact Showcase.lane_pack _ j hj

theorem pattern2_bits (x : BitVec 16) (i : Nat) (hi : i < 128) :
    (pattern2 x).getLsbD i = x.getLsbD (i % 16) := by
  have bits : ∀ j : Fin 128, (pattern2 x).getLsbD j.val = x.getLsbD (j.val % 16) := by
    simp only [pattern2, BitVec.getLsbD_append]
    simp [Fin.forall_fin_succ, repeat2Word]
  exact bits ⟨i, hi⟩

theorem pattern4_bits (x : BitVec 32) (i : Nat) (hi : i < 128) :
    (pattern4 x).getLsbD i = x.getLsbD (i % 32) := by
  have bits : ∀ j : Fin 128, (pattern4 x).getLsbD j.val = x.getLsbD (j.val % 32) := by
    simp only [pattern4, BitVec.getLsbD_append]
    simp [Fin.forall_fin_succ, repeat4Word]
  exact bits ⟨i, hi⟩

theorem pattern2_byte (x : BitVec 16) (j : Nat) (hj : j < 16) :
    Showcase.lane (pattern2 x) j = x.extractLsb' (8 * (j % 2)) 8 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [Showcase.lane, BitVec.getLsbD_extractLsb', show i < 8 from hi,
    decide_true, Bool.true_and]
  rw [pattern2_bits x (8*j+i) (by omega)]
  congr 1
  omega

theorem pattern4_byte (x : BitVec 32) (j : Nat) (hj : j < 16) :
    Showcase.lane (pattern4 x) j = x.extractLsb' (8 * (j % 4)) 8 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [Showcase.lane, BitVec.getLsbD_extractLsb', show i < 8 from hi,
    decide_true, Bool.true_and]
  rw [pattern4_bits x (8*j+i) (by omega)]
  congr 1
  omega

theorem pattern1_model (dst : Addr) (history : ByteArray) (m : Mem)
    (hh : 1 ≤ history.size) (h : Prefix dst history 1 0 m) (written j : Nat) (hj : j < 16) :
    Showcase.lane (pattern1 (m.readLE (ptr dst (history.size - 1)) 1)) j =
      modelByte history 1 (history.size + written + j) := by
  rw [pattern1_byte _ j hj]
  have hb : m.readLE (ptr dst (history.size - 1)) 1 =
      m (ptr dst (history.size - 1)) := by
    simpa using Showcase.readLE_byte m (ptr dst (history.size - 1)) 1 0 (by decide)
  rw [hb, h _ (by omega), modelByte_old history 1 _ (by omega)]
  simp only [modelByte, show ¬history.size + written + j < history.size by omega,
    ↓reduceIte, Nat.mod_one, Nat.add_zero]

theorem pattern2_model (dst : Addr) (history : ByteArray) (m : Mem)
    (hh : 2 ≤ history.size) (h : Prefix dst history 2 0 m)
    (written j : Nat) (hw : written % 2 = 0) (hj : j < 16) :
    Showcase.lane (pattern2 (m.readLE (ptr dst (history.size - 2)) 2)) j =
      modelByte history 2 (history.size + written + j) := by
  rw [pattern2_byte _ j hj, Showcase.readLE_byte _ _ 2 (j % 2) (by omega)]
  change m (ptr (ptr dst (history.size - 2)) (j % 2)) = _
  rw [ptr_ptr, h _ (by omega), modelByte_old history 2 _ (by omega)]
  rw [show history.size + written + j = history.size + (written + j) by omega,
    modelByte_new]
  simp [Nat.add_mod, hw]

theorem pattern4_model (dst : Addr) (history : ByteArray) (m : Mem)
    (hh : 4 ≤ history.size) (h : Prefix dst history 4 0 m)
    (written j : Nat) (hw : written % 4 = 0) (hj : j < 16) :
    Showcase.lane (pattern4 (m.readLE (ptr dst (history.size - 4)) 4)) j =
      modelByte history 4 (history.size + written + j) := by
  rw [pattern4_byte _ j hj, Showcase.readLE_byte _ _ 4 (j % 4) (by omega)]
  change m (ptr (ptr dst (history.size - 4)) (j % 4)) = _
  rw [ptr_ptr, h _ (by omega), modelByte_old history 4 _ (by omega)]
  rw [show history.size + written + j = history.size + (written + j) by omega,
    modelByte_new]
  simp [Nat.add_mod, hw]

end Lz4W.Paths.P
