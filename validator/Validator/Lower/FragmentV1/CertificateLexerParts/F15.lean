import Validator.Lower.FragmentV1.CertificateLexerParts.F14

-- @ref LLP 0002.003#34-producers — isolate one kernel lowering check to bound peak memory.
namespace ConcreteCertificate
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem lowered15 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_941 Lower.FragmentV1Alloc.lexerLowered14.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered15) := by
  snapshot_rfl
#print axioms lowered15

end ConcreteCertificate
