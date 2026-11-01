import Layout.Dscan.SliceG.Getters
import Layout.Dscan.SliceG.Finite

/-! [observed] Kernel checking of every word of the unchanged 6,728-byte suffix.
[inferred] The getter bridge transfers these small checks to the frozen lists.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve all gaps and final padding, not only the declared pool.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def suffixCell (index : Nat) : Bool := oldRead (4423+index) == newRead (4266+index)

theorem suffix_00 : Finite.Range suffixCell 0 64 := by decide +kernel
theorem suffix_01 : Finite.Range suffixCell 64 64 := by decide +kernel
theorem suffix_02 : Finite.Range suffixCell 128 64 := by decide +kernel
theorem suffix_03 : Finite.Range suffixCell 192 64 := by decide +kernel
theorem suffix_04 : Finite.Range suffixCell 256 64 := by decide +kernel
theorem suffix_05 : Finite.Range suffixCell 320 64 := by decide +kernel
theorem suffix_06 : Finite.Range suffixCell 384 64 := by decide +kernel
theorem suffix_07 : Finite.Range suffixCell 448 64 := by decide +kernel
theorem suffix_08 : Finite.Range suffixCell 512 64 := by decide +kernel
theorem suffix_09 : Finite.Range suffixCell 576 64 := by decide +kernel
theorem suffix_10 : Finite.Range suffixCell 640 64 := by decide +kernel
theorem suffix_11 : Finite.Range suffixCell 704 64 := by decide +kernel
theorem suffix_12 : Finite.Range suffixCell 768 64 := by decide +kernel
theorem suffix_13 : Finite.Range suffixCell 832 64 := by decide +kernel
theorem suffix_14 : Finite.Range suffixCell 896 64 := by decide +kernel
theorem suffix_15 : Finite.Range suffixCell 960 64 := by decide +kernel
theorem suffix_16 : Finite.Range suffixCell 1024 64 := by decide +kernel
theorem suffix_17 : Finite.Range suffixCell 1088 64 := by decide +kernel
theorem suffix_18 : Finite.Range suffixCell 1152 64 := by decide +kernel
theorem suffix_19 : Finite.Range suffixCell 1216 64 := by decide +kernel
theorem suffix_20 : Finite.Range suffixCell 1280 64 := by decide +kernel
theorem suffix_21 : Finite.Range suffixCell 1344 64 := by decide +kernel
theorem suffix_22 : Finite.Range suffixCell 1408 64 := by decide +kernel
theorem suffix_23 : Finite.Range suffixCell 1472 64 := by decide +kernel
theorem suffix_24 : Finite.Range suffixCell 1536 64 := by decide +kernel
theorem suffix_25 : Finite.Range suffixCell 1600 64 := by decide +kernel
theorem suffix_26 : Finite.Range suffixCell 1664 18 := by decide +kernel

theorem suffix_cells : Finite.Range suffixCell 0 1682 :=
  (Finite.append suffix_00 (Finite.append suffix_01 (Finite.append suffix_02 (Finite.append suffix_03 (Finite.append suffix_04 (Finite.append suffix_05 (Finite.append suffix_06 (Finite.append suffix_07 (Finite.append suffix_08 (Finite.append suffix_09 (Finite.append suffix_10 (Finite.append suffix_11 (Finite.append suffix_12 (Finite.append suffix_13 (Finite.append suffix_14 (Finite.append suffix_15 (Finite.append suffix_16 (Finite.append suffix_17 (Finite.append suffix_18 (Finite.append suffix_19 (Finite.append suffix_20 (Finite.append suffix_21 (Finite.append suffix_22 (Finite.append suffix_23 (Finite.append suffix_24 (Finite.append suffix_25 suffix_26))))))))))))))))))))))))))

theorem suffix_eq : oldWords.toList.drop map.oldCodeWords = words.toList.drop map.newCodeWords := by
  apply List.ext_getElem?
  intro index
  change (oldWords.toList.drop 4423)[index]? = (words.toList.drop 4266)[index]?
  simp only [List.getElem?_drop,Array.getElem?_toList,old_read,new_read]
  by_cases inside : index < 1682
  · have cell := Finite.cell suffix_cells index (Nat.zero_le _) (by omega)
    exact beq_iff_eq.mp cell
  · simp only [oldRead,newRead,ite_eq_right (by omega : ¬ 4423+index < 6105),
      ite_eq_right (by omega : ¬ 4266+index < 5948)]

#print axioms suffix_eq
end Layout.Dscan.SliceG
