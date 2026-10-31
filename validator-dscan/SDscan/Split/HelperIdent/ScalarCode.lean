import SDscan.Split.HelperIdent.AtLocated
import SDscan.Split.HelperIdent.Prefix
import SShape.Split.Values.MacroTarget

/-! [observed] Literal scalar helper slices and byte classifier correspondence.
-- @ref LLP 0002.003#34-producers — attach scalar-path summaries to the pinned predecessor words.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
local instance : Inhabited Arm64.Instr := ⟨.branch false 0⟩

def sourceSlice (offset count : Nat) : List Arm64.Instr := (sourceCode.toList.drop offset).take count

theorem scalar_source_pin : ∀ j : Fin 66,
    SShape.Certificate.target (1828+j.val) = sourceCode[j.val]! := by decide +kernel

theorem scalar_lookup (offset : Nat) (bound : offset < 66) :
    SShape.shapedImage.intentions[1828+offset]? = sourceCode.toList[offset]? := by
  rw [SShape.Lookup.target (1828+offset) (by omega),scalar_source_pin ⟨offset,bound⟩]
  have codeSize : sourceCode.size = 66 := by decide +kernel
  rw [Array.getElem?_toList,Array.getElem?_eq_getElem (by rw [codeSize]; omega)]
  simp only [getElem!_pos sourceCode offset (by rw [codeSize]; omega)]

 theorem source_slice_located (offset count : Nat) (inside : offset+count ≤ 66)
    (s : FragmentV1Machine.State) (linear : Recipe.linear (sourceSlice offset count) = true)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(1828+offset))) :
    Word.Located SShape.shapedImage (sourceSlice offset count) s := by
  apply Word.located_of_linear_slice SShape.shapedImage (sourceSlice offset count) s (1828+offset) linear ?_ pc
  intro j bound
  have small : j < count := Nat.lt_of_lt_of_le bound (List.length_take_le _ _)
  change SShape.shapedImage.intentions[1828+offset+j]? = ((sourceCode.toList.drop offset).take count)[j]?
  rw [List.getElem?_take_of_lt small,List.getElem?_drop,Nat.add_assoc]
  exact scalar_lookup (offset+j) (by omega)

def scalarWord : List Arm64.Instr := sourceSlice 9 11

theorem scalar_word_code : scalarWord = MacroTarget.word 12 0 := by decide +kernel

 theorem scalar_word_value (s : Arm64.State) :
    (Lower.execList scalarWord s).x 0 = if foldedWord (s.x 12) then 1 else 0 := by
  rw [scalar_word_code]
  exact MacroTarget.word_value s 12 0 (by decide) (by decide) (by decide)

 theorem scalar_word_byte : ∀ byte : Byte,
    foldedWord (byte.setWidth 64) = Spec.continues byte 0 := by decide +kernel

 theorem least_clamp_stopped {keep : Nat → Bool} {start bound last limit : Nat}
    (scan : LeastBoundary keep start bound last) (ordered : start ≤ limit) (stopped : last < bound) :
    LeastBoundary keep start limit (min last limit) := by
  refine ⟨by have := scan.1; omega,by omega,?_,?_⟩
  · intro i lower upper
    exact scan.2.2.1 i lower (by omega)
  · intro below
    have same : min last limit = last := by omega
    rw [same]
    exact scan.2.2.2 stopped

#print axioms scalar_word_byte
#print axioms scalar_word_value
end SDscan.Split.HelperIdent
