import S4Shape.V2.Certificate.F14

-- @ref LLP 0002.003#34-producers — check one function against the independent certificate lowerer.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered15 : Certificate.lowerFunctionState compilationProgram checkedAllocation
    LaserFragment.fn_941 shapeLowered14.fresh = .ok (state shapeLowered15) := by snapshot_rfl

theorem preparations15 : Certificate.loopPreparationsSupported LaserFragment.fn_941.body = true := by
  decide +kernel

#print axioms lowered15
end S4Shape.V2.CertificateProof
