import SDscan.Split.HelperIdent.CopyParts
import SDscan.Split.HelperIdent.CopyPair

/-! [observed] Exact vendor-prefix caller words and its sequential copy
blocks. [inferred] Static caller interfaces are kept separate from incoming
resource and execution proofs.
-- @ref LLP 0002.003#34-producers — retain both physical identifier-helper call contexts.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
local instance callerCodeInhabited : Inhabited Instr := ⟨.branch false 0⟩

def callerCode : Array Instr := helper_code% 0 2127 118
def callerSlice (offset count : Nat) : List Instr := (callerCode.toList.drop offset).take count

def callerAtCopies : List (Copy 3238) := [
  .store 9 1122,.store 10 1123,.store 14 1124,.store 4 1125,.store 15 1126,
  .store 19 1127,.store 20 1128,.store 21 1129,.store 22 1130,.store 23 1131,
  .store 24 1132,.store 25 1133,.store 26 1134,.store 27 1135,.store 28 1136,
  .store 12 1346,.store 13 1348,.load 0 1381,.store 0 284,.load 0 1382,.store 0 285,.store 3 278]
def callerAtReloads : List (Copy 3238) := [
  .load 9 1122,.load 10 1123,.load 14 1124,.load 11 1125,.load 15 1126,
  .load 19 1127,.load 20 1128,.load 21 1129,.load 22 1130,.load 23 1131,
  .load 24 1132,.load 25 1133,.load 26 1134,.load 27 1135,.load 28 1136,
  .load 12 1346,.load 13 1348,.load 3 286]
def callerHelperCopies : List (Copy 3238) := [
  .store 9 1122,.store 4 1123,.store 14 1124,.store 11 1125,.store 15 1126,
  .store 19 1127,.store 20 1128,.store 21 1129,.store 22 1130,.store 23 1131,
  .store 24 1132,.store 25 1133,.store 26 1134,.store 27 1135,.store 28 1136,
  .store 12 1346,.store 13 1348,.load 0 1381,.store 0 1053,.load 0 1382,.store 0 1054,.store 3 1048,.store 4 1049]

def callerGuard : List Instr := [one_target_instruction% 2127,one_target_instruction% 2128,
  one_target_instruction% 2129,one_target_instruction% 2130,one_target_instruction% 2131]
def callerSum : List Instr := [one_target_instruction% 2133,one_target_instruction% 2134,
  one_target_instruction% 2135,one_target_instruction% 2136]
def callerHelperSum : List Instr := callerSum++[one_target_instruction% 2203]

theorem caller_copy_pins : callerAtCopies.map Copy.instruction = callerSlice 10 22 ∧
    callerAtReloads.map Copy.instruction = callerSlice 33 18 ∧
    callerHelperCopies.map Copy.instruction = callerSlice 77 23 ∧
    callerAfter.map Copy.instruction = callerSlice 101 17 := by decide +kernel

theorem caller_pure_pins : callerGuard = callerSlice 0 5 ∧ callerSum = callerSlice 6 4 ∧
    callerHelperSum = callerSlice 72 5 := by decide +kernel

def CallerInImage (image : Image) : Prop := ∀ j : Fin 118, image.intentions[2127+j.val]? = some callerCode[j.val]!

theorem caller_source_pin : ∀ j : Fin 118, SShape.Certificate.target (2127+j.val) = callerCode[j.val]! := by decide +kernel

theorem caller_in_source : CallerInImage SShape.shapedImage := by
  intro j
  rw [SShape.Lookup.target (2127+j.val) (by have := j.isLt; omega),caller_source_pin]

theorem caller_in_target : CallerInImage localImage := by
  intro j
  rw [Lookup.target (2127+j.val) (by have := j.isLt; omega),code_unchanged (2127+j.val) (by have := j.isLt; omega) (by simp [changedAt]; omega)]
  exact congrArg some (caller_source_pin j)

theorem caller_slice_located (image : Image) (pins : CallerInImage image) (length : image.intentions.length = 4359)
    (offset count : Nat) (inside : offset+count ≤ 118) (s : FragmentV1Machine.State)
    (linear : Recipe.linear (callerSlice offset count) = true)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(2127+offset))) :
    Word.Located image (callerSlice offset count) s := by
  apply Word.located_of_linear_slice image (callerSlice offset count) s (2127+offset) linear ?_ pc
  intro j bound
  have small : j < count := Nat.lt_of_lt_of_le bound (List.length_take_le _ _)
  rw [callerSlice,List.getElem?_take_of_lt small,List.getElem?_drop]
  have pin := pins ⟨offset+j,by omega⟩
  have size : callerCode.size = 118 := by decide +kernel
  have same : callerCode.toList[offset+j]? = some callerCode[offset+j]! := by
    rw [Array.getElem?_toList,Array.getElem?_eq_getElem (by rw [size]; omega)]
    simp only [getElem!_pos callerCode (offset+j) (by rw [size]; omega)]
  rw [Nat.add_assoc]
  exact pin.trans same.symm

theorem caller_final_located (image : Image) (pins : CallerInImage image) (length : image.intentions.length = 4359)
    (offset count : Nat) (inside : offset+count < 118) (last : Instr)
    (pin : callerCode[offset+count]! = last) (s : FragmentV1Machine.State)
    (linear : Recipe.linear (callerSlice offset count) = true) (size : (callerSlice offset count).length = count)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(2127+offset))) :
    Word.Located image (callerSlice offset count++[last]) s := by
  rw [Word.located_append]
  refine ⟨caller_slice_located image pins length offset count (by omega) s linear pc,?_,trivial⟩
  refine ⟨2127+offset+count,by rw [length]; omega,?_,?_⟩
  · rw [Nat.add_assoc,pins ⟨offset+count,inside⟩,pin]
  · rw [Word.execute_machine,Recipe.linear_pc _ s.machine linear,pc,size,Word.execute_entry]
    simp only [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]

#print axioms caller_source_pin
end SDscan.Split.HelperIdent
