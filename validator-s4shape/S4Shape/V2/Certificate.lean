import S4Shape.V2.Certificate.F17
import S4Shape.V2.Resolution
import S4Shape.V2.CompilationImage

-- @ref LLP 0002.003#34-producers — assemble the independent syntactic certificate from bounded checks.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered : Certificate.lowerProgram compilationProgram checkedAllocation = .ok (state shapeSymbolic) := by
  rw [Certificate.lowerProgram_from_root compilationProgram checkedAllocation compilationRoot shape_root,
    shape_others]
  rw [Certificate.lowerFunctions_step lowered00, state_fresh, Certificate.lowerFunctions_step lowered01, state_fresh,
    Certificate.lowerFunctions_step lowered02, state_fresh, Certificate.lowerFunctions_step lowered03, state_fresh,
    Certificate.lowerFunctions_step lowered04, state_fresh, Certificate.lowerFunctions_step lowered05, state_fresh,
    Certificate.lowerFunctions_step lowered06, state_fresh, Certificate.lowerFunctions_step lowered07, state_fresh,
    Certificate.lowerFunctions_step lowered08, state_fresh, Certificate.lowerFunctions_step lowered09, state_fresh,
    Certificate.lowerFunctions_step lowered10, state_fresh, Certificate.lowerFunctions_step lowered11, state_fresh,
    Certificate.lowerFunctions_step lowered12, state_fresh, Certificate.lowerFunctions_step lowered13, state_fresh,
    Certificate.lowerFunctions_step lowered14, state_fresh, Certificate.lowerFunctions_step lowered15, state_fresh,
    Certificate.lowerFunctions_step lowered16, state_fresh, Certificate.lowerFunctions_step lowered17, state_fresh, Certificate.lowerFunctions]
  simp only [shapeSymbolic, state_append, bind, Except.bind, pure, Except.pure]
  rfl

def resolved : Certificate.Resolved :=
  ⟨shapeResolvedData.instructions,shapeResolvedData.nodes,shapeResolvedData.calls⟩

theorem resolved_eq : Certificate.resolve compilationPools.offsets (state shapeSymbolic) = .ok resolved := by
  apply Certificate.resolve_of_parts compilationPools.offsets (state shapeSymbolic)
    shapeLabels17 shapeAllLabels.1 resolved
  · exact (gather shapeSymbolic.items 0 {}).trans shape_labels
  · exact (pools_agree shapeLabels17.1 compilationPools.offsets).trans shape_allLabels
  · exact (resolve_items shapeLabels17.1 shapeAllLabels.1 shapeSymbolic.items 0).trans
      shape_resolved_instructions
  · exact (resolve_nodes shapeLabels17.1 shapeSymbolic.nodes).trans shape_resolved_nodes
  · exact (resolve_calls shapeLabels17.1 shapeSymbolic.calls).trans shape_resolved_calls

theorem resolved_data_eq : compilationResolved = shapeResolvedData := by snapshot_rfl

theorem pool_offsets : compilationImage.poolOffsets = compilationPools.offsets := by snapshot_rfl

theorem compilation_entry_shape : EntryShape compilationProgram := by decide +kernel

theorem compilation_no_lanes :
    compilationProgram.functions.any (fun fn => fn.locals.any (fun d => d.ty == .lane128)) = false := by
  decide +kernel

theorem compilation_preparations :
    compilationProgram.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) = true := by
  apply List.all_eq_true.mpr
  intro fn member
  change fn ∈ [LaserFragment.fn_950, LaserFragment.fn_942, LaserFragment.fn_944, LaserFragment.fn_939, LaserFragment.fn_940, LaserFragment.fn_948, compilationEmit, LaserFragment.fn_943, compilationIdent, LaserFragment.fn_949, LaserFragment.fn_937, LaserFragment.fn_938, LaserFragment.fn_946, LaserFragment.fn_947, LaserFragment.fn_941, LaserFragment.fn_951, compilationScan, compilationRoot] at member
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact preparations01
  · exact preparations02
  · exact preparations03
  · exact preparations04
  · exact preparations05
  · exact preparations06
  · exact preparations07
  · exact preparations08
  · exact preparations09
  · exact preparations10
  · exact preparations11
  · exact preparations12
  · exact preparations13
  · exact preparations14
  · exact preparations15
  · exact preparations16
  · exact preparations17
  · exact preparations00

theorem compilation_certificate : Certificate.LoweringCertificate compilationProgram checkedAllocation compilationImage := by
  apply Certificate.of_resolved compilationProgram checkedAllocation compilationImage (state shapeSymbolic) resolved
  · exact ⟨rfl,rfl⟩
  · rfl
  · exact compilation_entry_shape
  · exact compilation_no_lanes
  · exact compilation_preparations
  · exact lowered
  · rw [pool_offsets]
    exact resolved_eq
  · exact congrArg Resolved.instructions resolved_data_eq
  · exact congrArg Resolved.nodes resolved_data_eq
  · exact congrArg Resolved.calls resolved_data_eq

#print axioms compilation_certificate
end S4Shape.V2.CertificateProof
