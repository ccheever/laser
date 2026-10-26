import S4Shape.V2.Compilation
import S4Shape.V2.Validation
import S4Shape.V2.Certificate

/-!
[inferred] The original exact four compilation rows and lowering certificate
follow from just two source-construction equalities. Every static check below
is proved on the explicit normal forms; no compiler result is hypothesized.
-- @ref LLP 0002.003#34-producers — keep the actual compiler, allocation and image in the final assembly.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc

set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem shape_validated (forms : CallerNormalForms) : shapeProgram.validate = .ok () := by
  rw [compilation_program_eq forms]
  exact compilation_validated

theorem shape_allocation_checked (forms : CallerNormalForms) : check shapeProgram shapeAllocation = .ok () := by
  rw [compilation_program_eq forms,compilation_allocation_eq forms]
  exact compilation_check

theorem shape_lowered_exact (forms : CallerNormalForms) :
    lowerProgram shapeProgram shapeAllocation = .ok shapeSymbolic := by
  rw [compilation_program_eq forms,compilation_allocation_eq forms,compilation_allocation_plan]
  exact shape_lowered

theorem shape_resolved_exact (forms : CallerNormalForms) :
    resolveSymbolic shapeProgram shapeSymbolic = .ok shapeResolved := by
  rw [compilation_program_eq forms,compilation_resolved_eq forms,CertificateProof.resolved_data_eq]
  exact shape_resolved

def shape_compilation_rows (forms : CallerNormalForms) : CompilationRows where
  validated := shape_validated forms
  allocationChecked := shape_allocation_checked forms
  symbolic := shapeSymbolic
  lowered := shape_lowered_exact forms
  resolved := shape_resolved_exact forms

theorem shape_compiles (forms : CallerNormalForms) : compiler.compile shapeProgram = .ok shapeImage :=
  shape_compiles_of_rows (shape_compilation_rows forms)

theorem shape_certificate (forms : CallerNormalForms) :
    Certificate.LoweringCertificate shapeProgram shapeAllocation shapeImage := by
  rw [compilation_program_eq forms,compilation_allocation_eq forms,compilation_allocation_plan,
    compilation_image_eq forms]
  exact CertificateProof.compilation_certificate

#print axioms shape_validated
#print axioms shape_allocation_checked
#print axioms shape_lowered_exact
#print axioms shape_resolved_exact
#print axioms shape_compilation_rows
#print axioms shape_compiles
#print axioms shape_certificate
end S4Shape.V2
