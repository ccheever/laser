import S4Shape.V2.Certificate.F11

-- @ref LLP 0002.003#34-producers — check one function against the independent certificate lowerer.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered12 : Certificate.lowerFunctionState compilationProgram checkedAllocation
    LaserFragment.fn_938 shapeLowered11.fresh = .ok (state shapeLowered12) := by snapshot_rfl

theorem preparations12 : Certificate.loopPreparationsSupported LaserFragment.fn_938.body = true := by
  decide +kernel

#print axioms lowered12
end S4Shape.V2.CertificateProof
