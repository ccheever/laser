import S4Shape.V2.Compilation
import S4Shape.V2.Validation
import S4Shape.V2.Certificate

/-!
[observed] The four compilation rows and lowering certificate are unconditional
kernel proofs for the canonical literal program. The compilation view is equal
by constructor equality; no generator identity or hash is a theorem premise.
-- @ref LLP 0002.003#34-producers — keep the actual compiler, allocation and image in the final assembly.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc

set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem shape_validated : shapeProgram.validate = .ok () := by
  rw [compilation_program_eq]
  exact compilation_validated

theorem shape_allocation_checked : check shapeProgram shapeAllocation = .ok () := by
  rw [compilation_program_eq,compilation_allocation_eq]
  exact compilation_check

theorem shape_lowered_exact :
    lowerProgram shapeProgram shapeAllocation = .ok shapeSymbolic := by
  rw [compilation_program_eq,compilation_allocation_eq,compilation_allocation_plan]
  exact shape_lowered

theorem shape_resolved_exact :
    resolveSymbolic shapeProgram shapeSymbolic = .ok shapeResolved := by
  rw [compilation_program_eq,compilation_resolved_eq,CertificateProof.resolved_data_eq]
  exact shape_resolved

def shape_compilation_rows : CompilationRows where
  validated := shape_validated
  allocationChecked := shape_allocation_checked
  symbolic := shapeSymbolic
  lowered := shape_lowered_exact
  resolved := shape_resolved_exact

theorem shape_compiles : compiler.compile shapeProgram = .ok shapeImage :=
  shape_compiles_of_rows shape_compilation_rows

theorem shape_certificate :
    Certificate.LoweringCertificate shapeProgram shapeAllocation shapeImage := by
  rw [compilation_program_eq,compilation_allocation_eq,compilation_allocation_plan,
    compilation_image_eq]
  exact CertificateProof.compilation_certificate

#print axioms shape_validated
#print axioms shape_allocation_checked
#print axioms shape_lowered_exact
#print axioms shape_resolved_exact
#print axioms shape_compilation_rows
#print axioms shape_compiles
#print axioms shape_certificate
end S4Shape.V2
