import S4Shape.V2.Certificate.F10

-- @ref LLP 0002.003#34-producers — check one function against the independent certificate lowerer.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered11 : Certificate.lowerFunctionState compilationProgram checkedAllocation
    LaserFragment.fn_937 shapeLowered10.fresh = .ok (state shapeLowered11) := by snapshot_rfl

theorem preparations11 : Certificate.loopPreparationsSupported LaserFragment.fn_937.body = true := by
  decide +kernel

#print axioms lowered11
end S4Shape.V2.CertificateProof
