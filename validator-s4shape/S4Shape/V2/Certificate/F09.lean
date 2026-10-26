import S4Shape.V2.Certificate.F08

-- @ref LLP 0002.003#34-producers — check one function against the independent certificate lowerer.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered09 : Certificate.lowerFunctionState compilationProgram checkedAllocation
    compilationIdent shapeLowered08.fresh = .ok (state shapeLowered09) := by snapshot_rfl

theorem preparations09 : Certificate.loopPreparationsSupported compilationIdent.body = true := by
  decide +kernel

#print axioms lowered09
end S4Shape.V2.CertificateProof
