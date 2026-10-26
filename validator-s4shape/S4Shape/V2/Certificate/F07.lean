import S4Shape.V2.Certificate.F06

-- @ref LLP 0002.003#34-producers — check one function against the independent certificate lowerer.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered07 : Certificate.lowerFunctionState compilationProgram checkedAllocation
    compilationEmit shapeLowered06.fresh = .ok (state shapeLowered07) := by snapshot_rfl

theorem preparations07 : Certificate.loopPreparationsSupported compilationEmit.body = true := by
  decide +kernel

#print axioms lowered07
end S4Shape.V2.CertificateProof
