import Validator.Lower.FragmentV1.CertificateLexerParts.F03

-- @ref LLP 0002.003#34-producers — isolate one kernel lowering check to bound peak memory.
namespace ConcreteCertificate
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem lowered04 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_939 Lower.FragmentV1Alloc.lexerLowered03.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered04) := by
  snapshot_rfl
#print axioms lowered04

end ConcreteCertificate
