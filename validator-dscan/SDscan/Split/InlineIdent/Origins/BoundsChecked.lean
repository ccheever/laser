import SDscan.Split.InlineIdent.Origins.Bounds00
import SDscan.Split.InlineIdent.Origins.Bounds01
import SDscan.Split.InlineIdent.Origins.Bounds02
import SDscan.Split.InlineIdent.Origins.Bounds03
import SDscan.Split.InlineIdent.Origins.Bounds04
import SDscan.Split.InlineIdent.Origins.Bounds05
import SDscan.Split.InlineIdent.Origins.Bounds06
import SDscan.Split.InlineIdent.Origins.Bounds07
import SDscan.Split.InlineIdent.Origins.Bounds08

/-! [inferred] Numeric metadata used by cyclic private-word separation.
-- @ref LLP 0002.003#34-producers — all frame atoms and source memory offsets are checked.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_data_bounds : originDataBounds = true := by decide +kernel

theorem origin_memory_form_chunks : (List.range 9).all originMemoryFormChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    origin_memory_form_00,origin_memory_form_01,origin_memory_form_02,origin_memory_form_03,origin_memory_form_04,origin_memory_form_05,origin_memory_form_06,origin_memory_form_07,origin_memory_form_08,Bool.true_and]

theorem origin_memory_form (index : Nat) (bound : index < 4359) :
    originMemoryForm (SShape.Certificate.target index) = true := by
  have chunkBound : index/512 < 9 := by omega
  have checked := List.all_eq_true.mp origin_memory_form_chunks (index/512) (List.mem_range.mpr chunkBound)
  have offsetBound : index%512 < min 512 (4359-512*(index/512)) := by omega
  have result := List.all_eq_true.mp checked (index%512) (List.mem_range.mpr offsetBound)
  have position : 512*(index/512)+index%512 = index := by omega
  have pair : originMemoryForm (SShape.Certificate.target index) = true ∧ originArithmeticForm (SShape.Certificate.target index) = true := by
    simpa only [position,Bool.and_eq_true] using result
  exact pair.1

theorem origin_arithmetic_form (index : Nat) (bound : index < 4359) :
    originArithmeticForm (SShape.Certificate.target index) = true := by
  have chunkBound : index/512 < 9 := by omega
  have checked := List.all_eq_true.mp origin_memory_form_chunks (index/512) (List.mem_range.mpr chunkBound)
  have offsetBound : index%512 < min 512 (4359-512*(index/512)) := by omega
  have result := List.all_eq_true.mp checked (index%512) (List.mem_range.mpr offsetBound)
  have position : 512*(index/512)+index%512 = index := by omega
  have pair : originMemoryForm (SShape.Certificate.target index) = true ∧ originArithmeticForm (SShape.Certificate.target index) = true := by
    simpa only [position,Bool.and_eq_true] using result
  exact pair.2

#print axioms origin_data_bounds
#print axioms origin_memory_form
end SDscan.Split.InlineIdent
