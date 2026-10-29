import SShape.PureCases

-- @ref LLP 0002.003#34-producers — pin all four byte predicates and the exact guarded newline recipe.
namespace SShape.MacroChecks
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem pure0 : PureCases.check 0 = true := by decide +kernel
theorem pure1 : PureCases.check 1 = true := by decide +kernel
theorem pure2 : PureCases.check 2 = true := by decide +kernel
theorem pure3 : PureCases.check 3 = true := by decide +kernel
theorem macro_count : Certificate.proposal.macros.size = 4 := by decide +kernel
theorem point_start : Certificate.point 0 = 0 := by decide +kernel
theorem point_stop : Certificate.point 4419 = 4359 := by decide +kernel
theorem newline_source : (List.range 15).map (fun j => Certificate.source (76+j)) =
    ([0xeb0901bf,0x9a9f27e3,0xeb0901bf,0x54000102,0xf96650c1,0x386d6823,0xf100287f,0x9a9f17e0,0xd2800021,0xca010003,0x14000001,0xb4000083,0x910005a0,0xaa0003ed,0x17fffff2] : List (BitVec 32)).filterMap Arm64.decode := by decide +kernel
theorem newline_target : (List.range 8).map (fun j => Certificate.target (76+j)) =
    ([0xeb0901bf,0x540000e2,0xf96650c1,0x386d6820,0xf100281f,0x54000060,0x910005ad,0x17fffff9] : List (BitVec 32)).filterMap Arm64.decode := by decide +kernel
theorem newline_dead : (Certificate.row 91).live.all (fun r => r ∉ [0,1,2,3,4,32]) = true := by decide +kernel
#print axioms pure0
#print axioms pure1
#print axioms pure2
#print axioms pure3
end SShape.MacroChecks
