import Layout.Dscan.SliceB.Blocks
import Layout.Dscan.SliceB.Bodies

/-! [inferred] An actual decoded fetch selects a nonopaque block and fixes
both concrete coordinates, including a deleted terminator's boundary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — adapt checked coordinates to actual memory fetch at arbitrary image bases.
-/
namespace Layout.Dscan.SliceB
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem decoded_of_placed (base : Addr) (s : Arm64.State)
    (placed : Placed oldImage.words base s.mem) (word : Nat)
    (bound : word < oldWords.size) (i : Instr)
    (atPC : s.pc = base+BitVec.ofNat 64 (4*word))
    (decoded : decode (s.mem.readLE s.pc 4) = some i) :
    oldWords[word]?.bind decode = some i := by
  have hp : Placed oldWords.toList base s.mem := by
    simpa only [oldWords,List.toList_toArray] using placed
  rw [atPC,hp word bound] at decoded
  simpa only [Array.getElem?_eq_getElem bound,Option.bind_some,Array.getElem_toList] using decoded

theorem proof : AdapterSlice := by
  intro c checked oldBase newBase s newPC i related placed decoded
  obtain ⟨o,n,inside,mapped,oldPC,newCoord⟩ := related
  have aligned : o % 4 = 0 := by
    by_cases h : o % 4 = 0
    · exact h
    · simp [Certificate.relocate,inside,h] at mapped
  have wordInside : o/4 < c.map.oldCodeWords := by omega
  obtain ⟨b,member,lo,hi⟩ := old_cover checked (o/4) wordInside
  let k := o/4-b.oldStart
  have kInside : k < b.words := by dsimp [k]; omega
  have wordEq : b.oldStart+k = o/4 := by dsimp [k]; omega
  have offsetEq : o = 4*(b.oldStart+k) := by omega
  have relocated := relocate_in_block checked member (o/4) lo hi
  have newOffset : n = 4*(b.newStart+k) := by
    have offsetWord : 4*(o/4) = o := by omega
    rw [offsetWord,mapped] at relocated
    exact Option.some.inj relocated
  have oldCoord : s.pc = oldBase+BitVec.ofNat 64 (4*(b.oldStart+k)) := by
    simpa only [offsetEq] using oldPC
  have oldBound : b.oldStart+k < oldWords.size :=
    Nat.lt_of_lt_of_le (by omega) (sizes_checked checked).1
  have wordDecoded := decoded_of_placed oldBase s placed (b.oldStart+k) oldBound i oldCoord decoded
  refine ⟨b,member,k,kInside,oldCoord,?_,wordDecoded,
    block_facts checked member k kInside ⟨i,wordDecoded⟩⟩
  simpa only [newOffset] using newCoord

#print axioms proof
end Layout.Dscan.SliceB
