import SDscan.Split.InlineIdent.ScalarHelper.HyphenFollow

/-! [inferred] The five scalar letter paths use the original inline words.
-- @ref LLP 0002.003#34-producers — attach the reduced letter-state proof to the uniform source getter.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem scalar_letter_get (index : Nat) (lo : 1870 ≤ index) (hi : index < 1886) :
    scalarGet index = atScalarLetter index := by
  have checked : ∀ offset : Fin 16, atScalar (1870+offset.val) = atScalarLetter (1870+offset.val) := by decide +kernel
  have position : 1870+(index-1870) = index := by omega
  exact (scalar_get_helper index (by omega) (by omega)).trans
    (by simpa only [position] using checked ⟨index-1870,by omega⟩)

theorem scalar_letter_bounds (band : Nat) (bound : band < 5) :
    ∀ index ∈ scalarLetterPlan band, 1870 ≤ index ∧ index < 1886 := by
  have checked : ∀ band : Fin 5, ∀ index ∈ scalarLetterPlan band.val, 1870 ≤ index ∧ index < 1886 := by decide +kernel
  exact checked ⟨band,bound⟩

theorem scalar_letter_indices_pin (band : Nat) (bound : band < 5) :
    (scalarLetterPlan band).map scalarGet = (scalarLetterPlan band).map atScalarLetter :=
  List.map_congr_left fun index member => scalar_letter_get index
    (scalar_letter_bounds band bound index member).1 (scalar_letter_bounds band bound index member).2

theorem scalar_advance_source_pin : [1886,1887,1888].map scalarGet = scalarAdvanceCode :=
  (scalar_map_helper _ (by decide +kernel)).trans (by decide +kernel)

#print axioms scalar_letter_indices_pin
end SDscan.Split.InlineIdent.ScalarHelper
