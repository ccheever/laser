-- @ref LLP 0049.017.014#chunk-contracts
import Stages

namespace LowMask
open Route Wide Sweep Stream Locate ScanLaw Digits

theorem same (w : Word) {i : Nat} (lt : i < 8) :
    digit (low w).toNat i = digit w.toNat i := by
  apply Nat.eq_of_testBit_eq
  intro k
  rw [nibble,nibble]
  by_cases h : k < 4
  · simp [low,show k + 4*i < 64 by omega,show k+4*i < 32 by omega]
  · simp [h]

theorem clipped (w : Word) : min 8 (first (low w)) = min 8 (first w) := by
  unfold first
  rw [←List.findIdx_take,←List.findIdx_take]
  congr 1
  apply List.ext_getElem
  · simp
  intro i hi _
  simp only [List.length_take,List.length_ofFn] at hi
  rw [List.getElem_take,List.getElem_take,List.getElem_ofFn,List.getElem_ofFn]
  simp only [same w (show i < 8 by omega)]

theorem visible {w : Word} (nz : low w ≠ 0) : first (low w) < 8 := by
  have bound : (low w).toNat < 2^32 := by
    simp only [low,BitVec.toNat_setWidth]
    omega
  have lt : (low w).ctz.toNat < 32 := by
    have le := BitVec.two_pow_ctz_le_toNat_of_ne_zero nz
    apply Nat.lt_of_not_ge
    intro bad
    have := Nat.pow_le_pow_right (by decide : 0 < 2) bad
    omega
  have h : first (low w) ≤ 16 := by
    unfold first
    exact Nat.le_trans List.findIdx_le_length (Nat.le_of_eq List.length_ofFn)
  have e := congrArg BitVec.toNat (position nz)
  rw [←BitVec.ctz_eq_reverse_clz,BitVec.toNat_ushiftRight,Nat.shiftRight_eq_div_pow,
    small (by omega)] at e
  omega

def lane8 (j : Job) (i : Nat) := Reach.half j.m (j.data.atByte i)

theorem window {j : Job} {i} (room : i+8 ≤ j.data.count) :
    (List.ofFn (lane8 j i)).take 8 = j.data.block i 8 := by
  have view := Window.suffixView j.view i
  apply List.ext_getElem
  · simp [Input.length room]
  intro a ha _
  have lt : a < 8 := by simpa using ha
  rw [List.getElem_take,List.getElem_ofFn]
  simp only [lane8,Reach.half,lt,ite_true,Input.block,List.getElem_take]
  exact Window.atIndex view a (by unfold Input.count at room;rw [List.length_drop];omega)

theorem index {j : Job} {i} (ok : i ≤ j.data.first) (room : i+8 ≤ j.data.count) :
    min 8 (first (low (code (lane8 j i)))) = min 8 (j.data.first-i) := by
  rw [clipped,code,locate,←List.findIdx_take,window room]
  exact (congrArg (fun f => (j.data.block i 8).findIdx f) j.test.symm).trans (Input.localIndex ok _)

theorem quiet {j : Job} {i} (ok : i ≤ j.data.first) (room : i+8 ≤ j.data.count) :
    low (code (lane8 j i)) = 0 ↔ i+8 ≤ j.data.first := by
  have h := index ok room
  constructor
  · intro z
    rw [z,show first 0 = 16 by decide +kernel] at h;omega
  · intro x
    apply Classical.byContradiction
    intro nz
    have := visible nz
    omega

end LowMask
