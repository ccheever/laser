import SDscan.Split.HelperIdent.Placement
import SDscan.Split.HelperIdent.Control
import SDscan.Split.HelperIdent.Safety

/-! [observed] Local list slices are checked once, then generic linear PC
lemmas establish each actual visit. The final branches keep their exact words.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — locate actual instructions without a whole-trace decision.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def slice (offset count : Nat) : List Instr := (targetCode.toList.drop offset).take count

theorem local_slice : (localImage.intentions.drop 1828).take 66 = targetCode.toList := by decide +kernel

theorem helper_lookup (offset : Nat) (bound : offset < 66) :
    localImage.intentions[1828+offset]? = targetCode.toList[offset]? := by
  have found := congrArg (fun code : List Instr => code[offset]?) local_slice
  rw [List.getElem?_take_of_lt bound,List.getElem?_drop] at found
  exact found

theorem slice_located (offset count : Nat) (inside : offset+count ≤ 66)
    (s : FragmentV1Machine.State) (linear : Recipe.linear (slice offset count) = true)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(1828+offset))) :
    Word.Located localImage (slice offset count) s := by
  apply Word.located_of_linear_slice localImage (slice offset count) s (1828+offset) linear ?_ pc
  intro j bound
  have small : j < count := Nat.lt_of_lt_of_le bound (List.length_take_le _ _)
  change localImage.intentions[1828+offset+j]? = ((targetCode.toList.drop offset).take count)[j]?
  rw [List.getElem?_take_of_lt small,List.getElem?_drop, Nat.add_assoc]
  exact helper_lookup (offset+j) (by omega)

theorem probe_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+7368) : Word.Located localImage probe s := by
  exact slice_located 14 24 (by decide) s (by decide +kernel) pc

theorem test_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+7464) : Word.Located localImage [test] s := by
  refine ⟨⟨1866,?_,?_,pc⟩,trivial⟩
  · rw [local_instruction_count]; decide
  · exact helper_lookup 38 (by decide)

theorem more_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+7468) : Word.Located localImage more s := by
  have split : more = slice 39 1 ++ [.branch false (BitVec.ofInt 64 (-104))] := by decide +kernel
  rw [split,Word.located_append]
  refine ⟨slice_located 39 1 (by decide) s (by decide +kernel) pc,?_⟩
  have nextPC := Recipe.linear_pc (slice 39 1) s.machine (by decide +kernel)
  have next : (Word.execute (slice 39 1) s).machine.pc = s.entry.input.imageBase+7472 := by
    rw [Word.execute_machine,nextPC,pc]
    change s.entry.input.imageBase+7468+4 = s.entry.input.imageBase+7472
    bv_omega
  refine ⟨⟨1868,?_,?_,?_⟩,trivial⟩
  · rw [local_instruction_count]; decide
  · exact helper_lookup 40 (by decide)
  · exact next

theorem hit_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+7476) : Word.Located localImage hit s := by
  have split : hit = slice 41 5 ++ [.branch false 60] := by decide +kernel
  rw [split,Word.located_append]
  refine ⟨slice_located 41 5 (by decide) s (by decide +kernel) pc,?_⟩
  have nextPC := Recipe.linear_pc (slice 41 5) s.machine (by decide +kernel)
  have next : (Word.execute (slice 41 5) s).machine.pc = s.entry.input.imageBase+7496 := by
    rw [Word.execute_machine,nextPC,pc]
    change s.entry.input.imageBase+7476+20 = s.entry.input.imageBase+7496
    bv_omega
  refine ⟨⟨1874,?_,?_,?_⟩,trivial⟩
  · rw [local_instruction_count]; decide
  · exact helper_lookup 46 (by decide)
  · exact next

#print axioms local_slice
#print axioms probe_located
#print axioms hit_located
end SDscan.Split.HelperIdent
