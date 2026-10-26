import S4Shape.V2.Lowered
import Validator.Lower.FragmentV1.CertificateLexer

-- @ref LLP 0002.003#34-producers — check one function against the independent certificate lowerer.
namespace S4Shape.V2.CertificateProof
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lowered00 : Certificate.lowerFunctionState compilationProgram checkedAllocation
    compilationRoot 0 = .ok (state shapeLowered00) := by snapshot_rfl

theorem preparations00 : Certificate.loopPreparationsSupported compilationRoot.body = true := by
  decide +kernel

#print axioms lowered00
end S4Shape.V2.CertificateProof
