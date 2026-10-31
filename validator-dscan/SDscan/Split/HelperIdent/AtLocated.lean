import SDscan.Split.HelperIdent.AtSummary

/-! [inferred] Place the exact byte-at path in either unchanged instruction
image. Only the final guard, short branch and return are non-linear words.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep all local summaries attached to actual fetched instructions.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
local instance : Inhabited Instr := ⟨.branch false 0⟩

def AtInImage (image : Image) : Prop := ∀ j : Fin 15,
  image.intentions[1267+j.val]? = some atCode[j.val]!

theorem at_in_source : AtInImage SShape.shapedImage := by
  intro j
  rw [SShape.Lookup.target (1267+j.val) (by have := j.isLt; omega),at_source_pin j]

theorem at_in_target : AtInImage localImage := at_target_pin

def atSlice (offset count : Nat) : List Instr := (atCode.toList.drop offset).take count

theorem at_slice_located (image : Image) (pins : AtInImage image) (length : image.intentions.length = 4359)
    (offset count : Nat) (inside : offset+count ≤ 15) (s : FragmentV1Machine.State)
    (linear : Recipe.linear (atSlice offset count) = true)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(1267+offset))) :
    Word.Located image (atSlice offset count) s := by
  apply Word.located_of_linear_slice image (atSlice offset count) s (1267+offset) linear ?_ pc
  intro j bound
  have small : j < count := Nat.lt_of_lt_of_le bound (List.length_take_le _ _)
  change image.intentions[1267+offset+j]? = ((atCode.toList.drop offset).take count)[j]?
  rw [List.getElem?_take_of_lt small,List.getElem?_drop]
  have pin := pins ⟨offset+j,by omega⟩
  have codeSize : atCode.size = 15 := by decide +kernel
  have indexing : atCode.toList[offset+j]? = some atCode[offset+j]! := by
    rw [Array.getElem?_toList,Array.getElem?_eq_getElem (by rw [codeSize]; omega)]
    simp only [getElem!_pos atCode (offset+j) (by rw [codeSize]; omega)]
  rw [Nat.add_assoc]
  exact pin.trans indexing.symm

 theorem at_head_located (image : Image) (pins : AtInImage image) (length : image.intentions.length = 4359)
    (s : FragmentV1Machine.State) (pc : s.machine.pc = s.entry.input.imageBase+5068) :
    Word.Located image atHead s := by
  have split : atHead = atSlice 0 5 ++ [.branchCond (2#4) (16#64)] := by decide +kernel
  rw [split,Word.located_append]
  refine ⟨at_slice_located image pins length 0 5 (by decide) s (by decide +kernel) pc,?_,trivial⟩
  refine ⟨1272,by rw [length]; decide,pins ⟨5,by decide⟩,?_⟩
  rw [Word.execute_machine,Recipe.linear_pc _ s.machine (by decide +kernel),pc]
  change s.entry.input.imageBase+5068+20#64 = s.entry.input.imageBase+5088#64
  bv_omega

 theorem at_read_located (image : Image) (pins : AtInImage image) (length : image.intentions.length = 4359)
    (s : FragmentV1Machine.State) (pc : s.machine.pc = s.entry.input.imageBase+5092) :
    Word.Located image atRead s := by
  have split : atRead = atSlice 6 2 ++ [.branch false (8#64)] := by decide +kernel
  rw [split,Word.located_append]
  refine ⟨at_slice_located image pins length 6 2 (by decide) s (by decide +kernel) pc,?_,trivial⟩
  refine ⟨1275,by rw [length]; decide,pins ⟨8,by decide⟩,?_⟩
  rw [Word.execute_machine,Recipe.linear_pc _ s.machine (by decide +kernel),pc]
  change s.entry.input.imageBase+5092+8#64 = s.entry.input.imageBase+5100#64
  bv_omega

 theorem at_tail_located (image : Image) (pins : AtInImage image) (length : image.intentions.length = 4359)
    (s : FragmentV1Machine.State) (pc : s.machine.pc = s.entry.input.imageBase+5108) :
    Word.Located image atTail s := by
  have split : atTail = atSlice 10 2 ++ [.branch false (4#64)] ++ atSlice 13 1 ++ [.branchReg (30#5) true] := by decide +kernel
  rw [split,Word.located_append,Word.located_append,Word.located_append]
  have first := at_slice_located image pins length 10 2 (by decide) s (by decide +kernel) pc
  have pc1 : (Word.execute (atSlice 10 2) s).machine.pc = s.entry.input.imageBase+5116 := by
    rw [Word.execute_machine,Recipe.linear_pc _ s.machine (by decide +kernel),pc]
    change s.entry.input.imageBase+5108+8#64 = s.entry.input.imageBase+5116
    bv_omega
  have branch : Word.Located image [.branch false (4#64)] (Word.execute (atSlice 10 2) s) :=
    ⟨⟨1279,by rw [length]; decide,pins ⟨12,by decide⟩,pc1⟩,trivial⟩
  have pc2 : (Word.execute (atSlice 10 2++[.branch false (4#64)]) s).machine.pc = s.entry.input.imageBase+5120 := by
    rw [Word.execute_append]
    change (Word.execute (atSlice 10 2) s).machine.pc+4#64 = _
    rw [pc1]; bv_omega
  have load := at_slice_located image pins length 13 1 (by decide) (Word.execute (atSlice 10 2++[.branch false (4#64)]) s)
    (by decide +kernel) pc2
  refine ⟨⟨⟨first,branch⟩,load⟩,?_,trivial⟩
  refine ⟨1281,by rw [length]; decide,pins ⟨14,by decide⟩,?_⟩
  rw [Word.execute_append,Word.execute_machine,Recipe.linear_pc _ _ (by decide +kernel)]
  rw [pc2,Word.execute_entry]
  change s.entry.input.imageBase+5120+4#64 = s.entry.input.imageBase+5124#64
  bv_omega

#print axioms at_tail_located
end SDscan.Split.HelperIdent

namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem at_located (image : Image) (pins : AtInImage image) (length : image.intentions.length = 4359)
    (s : FragmentV1Machine.State) (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (pc : s.machine.pc = s.entry.input.imageBase+5068) : Word.Located image (atPath (atInside s.machine)) s := by
  have head := at_head_located image pins length s pc
  have fields := at_head_fields s.machine nowrap
  unfold atPath
  rw [Word.located_append,Word.located_append]
  refine ⟨⟨head,?_⟩,?_⟩
  · cases inside : atInside s.machine with
    | false =>
      have outside : (atCapacity s.machine).toNat ≤ (atIndex s.machine).toNat := by
        simp only [atInside,decide_eq_false_iff_not] at inside
        omega
      simp only [inside,Bool.false_eq_true,↓reduceIte]
      exact at_slice_located image pins length 9 1 (by decide) (Word.execute atHead s) (by decide +kernel) (by
        rw [Word.execute_machine,fields.2.2,if_pos outside,pc]
        change s.entry.input.imageBase+5068+36 = s.entry.input.imageBase+5104#64
        bv_omega)
    | true =>
      have below : ¬ (atCapacity s.machine).toNat ≤ (atIndex s.machine).toNat := by
        simp only [atInside,decide_eq_true_eq] at inside
        omega
      simp only [inside,↓reduceIte]
      apply at_read_located image pins length
      rw [Word.execute_machine,fields.2.2,if_neg below,pc]
      change s.entry.input.imageBase+5068+24 = s.entry.input.imageBase+5092
      bv_omega
  · apply at_tail_located image pins length
    rw [Word.execute_append]
    cases inside : atInside s.machine with
    | false =>
      have outside : (atCapacity s.machine).toNat ≤ (atIndex s.machine).toNat := by
        simp only [atInside,decide_eq_false_iff_not] at inside
        omega
      simp only [inside,Bool.false_eq_true,↓reduceIte]
      rw [Word.execute_machine,(at_zero_fields _).2.2.2,Word.execute_machine,fields.2.2,if_pos outside,pc]
      change s.entry.input.imageBase+5068+36+4 = s.entry.input.imageBase+5108
      bv_omega
    | true =>
      have below : ¬ (atCapacity s.machine).toNat ≤ (atIndex s.machine).toNat := by
        simp only [atInside,decide_eq_true_eq] at inside
        omega
      simp only [inside,↓reduceIte]
      rw [Word.execute_machine,(at_read_fields _).2.2.2,Word.execute_machine,fields.2.2,if_neg below,pc]
      change s.entry.input.imageBase+5068+24+16 = s.entry.input.imageBase+5108
      bv_omega

#print axioms at_located
end SDscan.Split.HelperIdent
