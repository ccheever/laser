import SDscan.Split.Quote.Trim.Step0
import SDscan.Split.Quote.Trim.Step1
import SDscan.Split.Quote.Trim.Step2
import SDscan.Split.Quote.Trim.Step3
import SDscan.Split.Quote.Trim.Step4
import SDscan.Split.Quote.Trim.Step5

/-! [inferred] Assemble the small checked numeric transitions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — cover every instruction before the result store.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem step (i : Nat) (lo : 1066 ≤ i) (hi : i < 1248)
    (start limit : Nat) (small : start+3 < 2^64) (state : Arm64.State)
    (before : Facts start limit i state) : Facts start limit (nextIndex i state) (Arm64.exec (Dead.code i) state) := by
  by_cases h0 : i < 1098
  · exact chunk_0 i (by omega) h0 start limit small state before
  by_cases h1 : i < 1130
  · exact chunk_1 i (by omega) h1 start limit small state before
  by_cases h2 : i < 1162
  · exact chunk_2 i (by omega) h2 start limit small state before
  by_cases h3 : i < 1194
  · exact chunk_3 i (by omega) h3 start limit small state before
  by_cases h4 : i < 1226
  · exact chunk_4 i (by omega) h4 start limit small state before
  exact chunk_5 i (by omega) hi start limit small state before

#print axioms step
end SDscan.Split.Quote.Trim
