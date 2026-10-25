import Validator.Lower.FragmentV1Alloc.Allocation

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — kernel-check this function frame independently.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def lexerFrame14 : FunctionFrame := {
  function := "hex", offset := 16560, bytes := 720,
  homes := [
    Home.mk "c@429" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 0 false (some 9),
    Home.mk "$eagerPredicateArgument0" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 8 false (some 10),
    Home.mk "$lhs1" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 16 false (some 11),
    Home.mk "$rhs2" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 24 false (some 12),
    Home.mk "$shortCircuitLeft3" (Validator.Showcase.FragmentV1.Ty.bool) 32 false (some 13),
    Home.mk "$shortCircuitResult4" (Validator.Showcase.FragmentV1.Ty.bool) 40 false (some 14),
    Home.mk "$lhs5" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 48 false (some 15),
    Home.mk "$rhs6" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 56 false (some 19),
    Home.mk "$shortCircuitLeft7" (Validator.Showcase.FragmentV1.Ty.bool) 64 false (some 20),
    Home.mk "$shortCircuitResult8" (Validator.Showcase.FragmentV1.Ty.bool) 72 false (some 21),
    Home.mk "$lhs9" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 80 false (some 22),
    Home.mk "$rhs10" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 88 false (some 23),
    Home.mk "$shortCircuitLeft11" (Validator.Showcase.FragmentV1.Ty.bool) 96 false (some 24),
    Home.mk "$shortCircuitResult12" (Validator.Showcase.FragmentV1.Ty.bool) 104 false (some 25),
    Home.mk "$lhs13" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 112 false (some 26),
    Home.mk "$rhs14" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 120 false (some 27),
    Home.mk "$shortCircuitLeft15" (Validator.Showcase.FragmentV1.Ty.bool) 128 false (some 28),
    Home.mk "$shortCircuitResult16" (Validator.Showcase.FragmentV1.Ty.bool) 136 false none,
    Home.mk "$lhs17" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 144 false none,
    Home.mk "$rhs18" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 152 false none,
    Home.mk "$shortCircuitLeft19" (Validator.Showcase.FragmentV1.Ty.bool) 160 false none,
    Home.mk "$shortCircuitResult20" (Validator.Showcase.FragmentV1.Ty.bool) 168 false none,
    Home.mk "$lhs21" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 176 false none,
    Home.mk "$rhs22" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 184 false none
  ],
  descriptors := [
  ],
  results := [192],
  temporaries := [200, 208, 216, 224, 232, 240, 248, 256, 264, 272, 280, 288, 296, 304, 312, 320, 328, 336, 344, 352, 360, 368, 376, 384,
 392, 400, 408, 416, 424, 432, 440, 448, 456, 464, 472, 480, 488, 496, 504, 512, 520, 528, 536, 544, 552, 560, 568, 576,
 584, 592, 600, 608, 616, 624, 632, 640, 648, 656, 664, 672, 680, 688, 696, 704],
  savedLink := 712 }

set_option maxRecDepth 100000
set_option maxHeartbeats 0

theorem lexerFrame14_plan : planFrame LaserFragment.fn_941 16560 = lexerFrame14 := by decide +kernel

theorem lexerFrame14_valid : FrameCheck lexerS3 lexerFrame14 := by decide +kernel

#print axioms lexerFrame14_plan
#print axioms lexerFrame14_valid

end Validator.Lower.FragmentV1Alloc
