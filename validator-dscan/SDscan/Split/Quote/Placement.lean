import SDscan.Split.Quote.Code

/-! [observed] Check the two local decode tables against the actual image
lists, independently of the chunk getter used by the common literal check.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — quote fetches use exact physical words.
-/
namespace SDscan.Split.Quote
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

 theorem scalar_image_pin : (List.range 51).all (fun j =>
    decide (Arm64.decode ((before 2).words[3669+j]!) = some (scalar (3669+j)))) = true := by decide +kernel

 theorem vector_image_pin : (List.range 31).all (fun j =>
    decide (Arm64.decode ((after 2).words[4392+j]!) = some (vector (4392+j)))) = true := by decide +kernel

 theorem entry_image_pin : Arm64.decode ((after 2).words[3669]!) =
    some (.branch false (BitVec.ofNat 64 (4*(4392-3669)))) := by decide +kernel

 theorem scalar_image (i : Nat) (lo : 3669 ≤ i) (hi : i < 3720) :
    Arm64.decode ((before 2).words[i]!) = some (scalar i) := by
  have checked := of_decide_eq_true (List.all_eq_true.mp scalar_image_pin (i-3669)
    (List.mem_range.mpr (by omega)))
  simpa only [Nat.add_sub_of_le lo] using checked

 theorem vector_image (i : Nat) (lo : 4392 ≤ i) (hi : i < 4423) :
    Arm64.decode ((after 2).words[i]!) = some (vector i) := by
  have checked := of_decide_eq_true (List.all_eq_true.mp vector_image_pin (i-4392)
    (List.mem_range.mpr (by omega)))
  simpa only [Nat.add_sub_of_le lo] using checked

#print axioms scalar_image
#print axioms vector_image
end SDscan.Split.Quote
