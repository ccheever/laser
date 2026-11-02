import CheckCost.Mirror.Function

-- @ref LLP 0010.002#3-stages — each mirror snapshot reuses its ordinary proof.
namespace CheckCost.Mirror
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
open ConcreteCertificate (state item node call)
set_option maxRecDepth 10000
set_option maxHeartbeats 400000

theorem lowered00 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_935 0 =
    .ok (state Lower.FragmentV1Alloc.lexerLowered00) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered00_eq]
  rfl
#print axioms lowered00

theorem lowered01 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_950 Lower.FragmentV1Alloc.lexerLowered00.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered01) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered01_eq]
  rfl
#print axioms lowered01

theorem lowered02 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_942 Lower.FragmentV1Alloc.lexerLowered01.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered02) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered02_eq]
  rfl
#print axioms lowered02

theorem lowered03 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_944 Lower.FragmentV1Alloc.lexerLowered02.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered03) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered03_eq]
  rfl
#print axioms lowered03

theorem lowered04 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_939 Lower.FragmentV1Alloc.lexerLowered03.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered04) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered04_eq]
  rfl
#print axioms lowered04

theorem lowered05 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_940 Lower.FragmentV1Alloc.lexerLowered04.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered05) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered05_eq]
  rfl
#print axioms lowered05

theorem lowered06 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_948 Lower.FragmentV1Alloc.lexerLowered05.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered06) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered06_eq]
  rfl
#print axioms lowered06

theorem lowered07 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_933 Lower.FragmentV1Alloc.lexerLowered06.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered07) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered07_eq]
  rfl
#print axioms lowered07

theorem lowered08 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_943 Lower.FragmentV1Alloc.lexerLowered07.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered08) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered08_eq]
  rfl
#print axioms lowered08

theorem lowered09 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_945 Lower.FragmentV1Alloc.lexerLowered08.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered09) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered09_eq]
  rfl
#print axioms lowered09

theorem lowered10 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_949 Lower.FragmentV1Alloc.lexerLowered09.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered10) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered10_eq]
  rfl
#print axioms lowered10

theorem lowered11 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_937 Lower.FragmentV1Alloc.lexerLowered10.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered11) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered11_eq]
  rfl
#print axioms lowered11

theorem lowered12 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_938 Lower.FragmentV1Alloc.lexerLowered11.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered12) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered12_eq]
  rfl
#print axioms lowered12

theorem lowered13 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_946 Lower.FragmentV1Alloc.lexerLowered12.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered13) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered13_eq]
  rfl
#print axioms lowered13

theorem lowered14 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_947 Lower.FragmentV1Alloc.lexerLowered13.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered14) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered14_eq]
  rfl
#print axioms lowered14

theorem lowered15 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_941 Lower.FragmentV1Alloc.lexerLowered14.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered15) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered15_eq]
  rfl
#print axioms lowered15

theorem lowered16 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_951 Lower.FragmentV1Alloc.lexerLowered15.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered16) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered16_eq]
  rfl
#print axioms lowered16

theorem lowered17 : Certificate.lowerFunctionState lexerS3
    Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_934 Lower.FragmentV1Alloc.lexerLowered16.fresh =
    .ok (state Lower.FragmentV1Alloc.lexerLowered17) := by
  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered17_eq]
  rfl
#print axioms lowered17

end CheckCost.Mirror
