import S4V2R.Lite.Stage.Validation.F17

-- @ref LLP 0002.003#34-producers — assemble validation from independent source checks.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem compilation_prefix_checked : S4Shape.V2.Validation.prefixCheck program = .ok () := by snapshot_rfl

private theorem validation_from_parts (p : Program)
    (hp : S4Shape.V2.Validation.prefixCheck p = .ok ()) (hf : S4Shape.V2.Validation.allFunctions p = .ok ()) :
    p.validate = .ok () := by
  rw [S4Shape.V2.Validation.validate_factor,hp,hf]
  rfl

theorem compilation_validated : program.validate = .ok () := by
  apply validation_from_parts program compilation_prefix_checked
  apply S4Shape.V2.Validation.for_functions_ok
  intro fn member
  change fn ∈ [LaserFragment.fn_950, LaserFragment.fn_942, LaserFragment.fn_944, LaserFragment.fn_939, LaserFragment.fn_940, LaserFragment.fn_948, S4Shape.V2.compilationEmit, LaserFragment.fn_943, S4Shape.V2.compilationIdent, LaserFragment.fn_949, LaserFragment.fn_937, LaserFragment.fn_938, LaserFragment.fn_946, LaserFragment.fn_947, LaserFragment.fn_941, LaserFragment.fn_951, LaserFragment.fn_934, LaserFragment.fn_935] at member
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact Validation.checked00
  · exact Validation.checked01
  · exact Validation.checked02
  · exact Validation.checked03
  · exact Validation.checked04
  · exact Validation.checked05
  · exact Validation.checked06
  · exact Validation.checked07
  · exact Validation.checked08
  · exact Validation.checked09
  · exact Validation.checked10
  · exact Validation.checked11
  · exact Validation.checked12
  · exact Validation.checked13
  · exact Validation.checked14
  · exact Validation.checked15
  · exact Validation.checked16
  · exact Validation.checked17

#print axioms compilation_validated
end S4V2R.Lite.Stage
