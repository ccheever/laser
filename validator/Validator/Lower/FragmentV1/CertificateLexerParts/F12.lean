import Validator.Lower.FragmentV1.CertificateLexerParts.F11

-- @ref LLP 0002.003#34-producers — isolate one kernel lowering check to bound peak memory.
namespace ConcreteCertificate
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem lowered12 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_938 Lower.FragmentV1Alloc.lexerLowered11.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered12) := by
  snapshot_rfl
#print axioms lowered12

end ConcreteCertificate
