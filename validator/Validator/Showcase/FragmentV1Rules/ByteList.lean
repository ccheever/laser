import Validator.Showcase.FragmentV1Rules.ByteRead

/-!
[inferred] List views of byte arrays for literal-byte and pool reasoning.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bytes retain their exact mathematical meaning.
-/
namespace Validator.Showcase.FragmentV1.Hoare
theorem byteList_loop (bs : ByteArray) (i : Nat) (r : List UInt8) :
    ByteArray.toList.loop bs i r = r.reverse ++ bs.data.toList.drop i := by
  fun_induction ByteArray.toList.loop bs i r with
  | case1 i r h ih =>
    rw [ih]
    simp only [List.reverse_cons,List.append_assoc]
    congr 1
    rw [List.drop_eq_getElem_cons (show i < bs.data.toList.length from h)]
    simp only [List.cons_append,List.nil_append,List.cons.injEq,and_true]
    simp [ByteArray.get!, Array.getElem_toList, h]
  | case2 i r h =>
    rw [List.drop_eq_nil_of_le (show bs.data.toList.length ≤ i from Nat.le_of_not_gt h),List.append_nil]

theorem byteList_eq (bs : ByteArray) : bs.toList = bs.data.toList := by
  simpa only [ByteArray.toList,List.reverse_nil,List.nil_append,List.drop_zero] using byteList_loop bs 0 []

end Validator.Showcase.FragmentV1.Hoare
