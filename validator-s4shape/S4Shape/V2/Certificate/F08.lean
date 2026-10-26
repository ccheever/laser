import S4Shape.V2.Certificate.F07

-- @ref LLP 0002.003#34-producers — check one function against the independent certificate lowerer.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered08 : Certificate.lowerFunctionState compilationProgram checkedAllocation
    LaserFragment.fn_943 shapeLowered07.fresh = .ok (state shapeLowered08) := by snapshot_rfl

theorem preparations08 : Certificate.loopPreparationsSupported LaserFragment.fn_943.body = true := by
  decide +kernel

#print axioms lowered08
end S4Shape.V2.CertificateProof
