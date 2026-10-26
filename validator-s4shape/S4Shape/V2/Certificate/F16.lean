import S4Shape.V2.Certificate.F15

-- @ref LLP 0002.003#34-producers — check one function against the independent certificate lowerer.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered16 : Certificate.lowerFunctionState compilationProgram checkedAllocation
    LaserFragment.fn_951 shapeLowered15.fresh = .ok (state shapeLowered16) := by snapshot_rfl

theorem preparations16 : Certificate.loopPreparationsSupported LaserFragment.fn_951.body = true := by
  decide +kernel

#print axioms lowered16
end S4Shape.V2.CertificateProof
