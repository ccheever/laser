import S4Shape.V2.Certificate.F16

-- @ref LLP 0002.003#34-producers — check one function against the independent certificate lowerer.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered17 : Certificate.lowerFunctionState compilationProgram checkedAllocation
    compilationScan shapeLowered16.fresh = .ok (state shapeLowered17) := by snapshot_rfl

theorem preparations17 : Certificate.loopPreparationsSupported compilationScan.body = true := by
  decide +kernel

#print axioms lowered17
end S4Shape.V2.CertificateProof
