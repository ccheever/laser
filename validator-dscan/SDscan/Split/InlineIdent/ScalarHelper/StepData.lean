import SDscan.Split.InlineIdent.ScalarHelper.HyphenFull

/-! [inferred] Each actual scalar scan path writes only its checked private scratch words.
-- @ref LLP 0002.003#34-producers — descriptor homes and physical source ranges are independently checked.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

abbrev scalarClobbers : List Nat := [0,1,11,12,13,17,30]

def scalarScanPathCheck (indices : List Nat) : Bool :=
  indices.all (fun i => decide ((1832 ≤ i ∧ i < 1889) ∨ (1267 ≤ i ∧ i < 1282))) &&
  (indices.map scalarGet).all scalarPrivateCheck &&
  (indices.map scalarGet).all (scalarWordCheck 0x20e8) &&
  (indices.map scalarGet).all (scalarWordCheck 0x20f0)

theorem scalar_word_path_checked : scalarScanPathCheck scalarWordIndices = true := by decide +kernel
 theorem scalar_stop_path_checked : scalarScanPathCheck scalarOrdinaryStopIndices = true := by decide +kernel
 theorem scalar_hyphen_path_checked : ∀ band : Fin 5,
    scalarScanPathCheck (scalarHyphenPathIndices band.val) = true := by decide +kernel

theorem scalar_word_gp (s : FragmentV1Machine.State) (r : Fin 31) (absent : r.val ∉ scalarClobbers) :
    (Word.execute (scalarWordIndices.map scalarGet) s).machine.x r = s.machine.x r := by
  rw [scalar_word_source_pin]
  exact scalar_frame_execute scalarClobbers scalarWordPath (by decide +kernel) s r absent

theorem scalar_stop_path_gp (s : FragmentV1Machine.State) (r : Fin 31) (absent : r.val ∉ scalarClobbers) :
    (Word.execute (scalarOrdinaryStopIndices.map scalarGet) s).machine.x r = s.machine.x r := by
  rw [scalar_stop_source_pin]
  exact scalar_frame_execute scalarClobbers scalarOrdinaryStopPath (by decide +kernel) s r absent

theorem scalar_hyphen_encoding : ∀ byte : Byte, (byte == 45) = (byte.setWidth 64 == (45 : Addr)) := by decide +kernel

#print axioms scalar_hyphen_path_checked
end SDscan.Split.InlineIdent.ScalarHelper
