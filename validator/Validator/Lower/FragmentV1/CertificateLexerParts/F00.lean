import Validator.Lower.FragmentV1.CertificateLexerParts.Base

-- @ref LLP 0002.003#34-producers — isolate one kernel lowering check to bound peak memory.
namespace ConcreteCertificate
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem lowered00 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_935 0 =
    .ok (state Lower.FragmentV1Alloc.lexerLowered00) := by
  snapshot_rfl
#print axioms lowered00

end ConcreteCertificate
