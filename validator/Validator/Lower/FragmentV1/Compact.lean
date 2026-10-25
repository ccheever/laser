import Validator.Lower.FragmentV1.Registers

/-!
[inferred] B2 omits zero high MOVK chunks; its list therefore differs from
session 2's fixed four-instruction constant. These rules cover the actual
compact recipe and its register/memory frames.
-- @ref LLP 0002.003#34-producers — prove the emitted scalar recipe, including skipped zero chunks.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false

def widePart (dst : Fin 31) (v : Addr) (k : Nat) : List Arm64.Instr :=
  if v.extractLsb' (16*k) 16 != 0 then
    [.moveWide .x64 .movk (reg dst) (v.extractLsb' (16*k) 16) (16*k)] else []

def compactConstant (dst : Fin 31) (v : Addr) : List Arm64.Instr :=
  [.moveWide .x64 .movz (reg dst) (v.extractLsb' 0 16) 0] ++
    widePart dst v 1 ++ widePart dst v 2 ++ widePart dst v 3

theorem keep_prefix {n : Nat} (x : BitVec n) (k : Nat) (hn : n ≤ k) :
    x.setWidth 64 &&& ~~~((65535#64) <<< k) = x.setWidth 64 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  by_cases hik : i < k
  · simp [BitVec.getLsbD_and, BitVec.getLsbD_not, BitVec.getLsbD_shiftLeft, hik, hi]
  · have hx : x.getLsbD i = false := BitVec.getLsbD_of_ge x i (by omega)
    simp [BitVec.getLsbD_and, BitVec.getLsbD_setWidth, hx]

theorem concat_chunks (v : Addr) (k : Nat) (hk : k+16 ≤ 64) :
    (v.extractLsb' 0 k).setWidth 64 |||
      ((v.extractLsb' k 16).setWidth 64 <<< k) =
    (v.extractLsb' 0 (k+16)).setWidth 64 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  by_cases hik : i < k
  · simp [BitVec.getLsbD_or, BitVec.getLsbD_setWidth, BitVec.getLsbD_shiftLeft,
      BitVec.getLsbD_extractLsb', hik, hi, show i < k+16 by omega]
  · by_cases hil : i < k+16
    · simp [BitVec.getLsbD_or, BitVec.getLsbD_setWidth, BitVec.getLsbD_shiftLeft,
        BitVec.getLsbD_extractLsb', hik, hi, hil, show i-k < 64 by omega,
        show i-k < 16 by omega, show k+(i-k) = i by omega]
    · simp [BitVec.getLsbD_or, BitVec.getLsbD_setWidth, BitVec.getLsbD_shiftLeft,
        BitVec.getLsbD_extractLsb', hik, hi, hil, show ¬i-k < 16 by omega]

theorem widePart_value (s : Arm64.State) (dst : Fin 31) (v : Addr) (k : Nat)
    (hk : 16*k+16 ≤ 64) (h : s.x dst = (v.extractLsb' 0 (16*k)).setWidth 64) :
    (Lower.execList (widePart dst v k) s).x dst =
      (v.extractLsb' 0 (16*k+16)).setWidth 64 := by
  unfold widePart
  split
  · simp only [Lower.execList_cons, Lower.execList_nil, Lower.exec_wide,
      Arm64.execMoveWide, Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
      BitVec.setWidth_eq, read_reg, write_reg_same, h]
    change (v.extractLsb' 0 (16*k)).setWidth 64 &&& ~~~((65535 : Addr) <<< (16*k)) |||
      ((v.extractLsb' (16*k) 16).setWidth 64 <<< (16*k)) = _
    exact (congrArg (fun x : Addr => x |||
      ((v.extractLsb' (16*k) 16).setWidth 64 <<< (16*k)))
      (keep_prefix (v.extractLsb' 0 (16*k)) (16*k) (Nat.le_refl _))).trans
      (concat_chunks v (16*k) hk)
  · rename_i hz
    have he : v.extractLsb' (16*k) 16 = 0 := by simpa using hz
    have hc := concat_chunks v (16*k) hk
    simpa [he, h] using hc

theorem compactConstant_value (s : Arm64.State) (dst : Fin 31) (v : Addr) :
    (Lower.execList (compactConstant dst v) s).x dst = v := by
  let s₀ := Arm64.exec (.moveWide .x64 .movz (reg dst) (v.extractLsb' 0 16) 0) s
  have h₀ : s₀.x dst = (v.extractLsb' 0 16).setWidth 64 := by
    simp [s₀, Arm64.execMoveWide, Arm64.State.write, Arm64.Width.bits]
  have h₁ := widePart_value s₀ dst v 1 (by decide) h₀
  have h₂ := widePart_value (Lower.execList (widePart dst v 1) s₀) dst v 2 (by decide) h₁
  have h₃ := widePart_value
    (Lower.execList (widePart dst v 2) (Lower.execList (widePart dst v 1) s₀))
    dst v 3 (by decide) h₂
  simpa [compactConstant, s₀] using h₃

theorem widePart_other (s : Arm64.State) (dst q : Fin 31) (v : Addr) (k : Nat)
    (h : q ≠ dst) : (Lower.execList (widePart dst v k) s).x q = s.x q := by
  unfold widePart
  split <;> simp [Arm64.execMoveWide, Arm64.State.write, Arm64.Width.bits, write_reg_other, h]

theorem compactConstant_other (s : Arm64.State) (dst q : Fin 31) (v : Addr) (h : q ≠ dst) :
    (Lower.execList (compactConstant dst v) s).x q = s.x q := by
  simp [compactConstant, widePart_other, Arm64.execMoveWide,
    Arm64.State.write, Arm64.Width.bits, write_reg_other, h]

theorem widePart_mem (s : Arm64.State) (dst : Fin 31) (v : Addr) (k : Nat) :
    (Lower.execList (widePart dst v k) s).mem = s.mem := by
  unfold widePart
  split <;> simp [Arm64.execMoveWide, Arm64.State.write,
    Arm64.Width.bits, Arm64.State.writeX, dst.isLt]

theorem compactConstant_mem (s : Arm64.State) (dst : Fin 31) (v : Addr) :
    (Lower.execList (compactConstant dst v) s).mem = s.mem := by
  simp [compactConstant, widePart_mem, Arm64.execMoveWide,
    Arm64.State.write, Arm64.Width.bits, Arm64.State.writeX, dst.isLt]

#print axioms compactConstant_value
#print axioms compactConstant_other
end Recipe
end Validator.Lower.FragmentV1
