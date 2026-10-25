import Validator.Lower.FragmentV1.CertificateLexerParts.F01

-- @ref LLP 0002.003#34-producers — isolate one kernel lowering check to bound peak memory.
namespace ConcreteCertificate
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem lowered02 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_942 Lower.FragmentV1Alloc.lexerLowered01.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered02) := by
  snapshot_rfl
#print axioms lowered02

end ConcreteCertificate
