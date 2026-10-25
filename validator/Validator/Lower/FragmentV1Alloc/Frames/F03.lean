import Validator.Lower.FragmentV1Alloc.Allocation

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — kernel-check this function frame independently.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def lexerFrame03 : FunctionFrame := {
  function := "letter", offset := 2816, bytes := 656,
  homes := [
    Home.mk "c@264" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 0 false (some 9),
    Home.mk "$lhs0" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 8 false (some 10),
    Home.mk "$rhs1" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 16 false (some 11),
    Home.mk "$shortCircuitLeft2" (Validator.Showcase.FragmentV1.Ty.bool) 24 false (some 12),
    Home.mk "$shortCircuitResult3" (Validator.Showcase.FragmentV1.Ty.bool) 32 false (some 13),
    Home.mk "$lhs4" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 40 false (some 14),
    Home.mk "$rhs5" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 48 false (some 15),
    Home.mk "$shortCircuitLeft6" (Validator.Showcase.FragmentV1.Ty.bool) 56 false (some 19),
    Home.mk "$shortCircuitResult7" (Validator.Showcase.FragmentV1.Ty.bool) 64 false (some 20),
    Home.mk "$lhs8" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 72 false (some 21),
    Home.mk "$rhs9" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 80 false (some 22),
    Home.mk "$shortCircuitLeft10" (Validator.Showcase.FragmentV1.Ty.bool) 88 false (some 23),
    Home.mk "$shortCircuitResult11" (Validator.Showcase.FragmentV1.Ty.bool) 96 false (some 24),
    Home.mk "$lhs12" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 104 false (some 25),
    Home.mk "$rhs13" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 112 false (some 26)
  ],
  descriptors := [
  ],
  results := [120],
  temporaries := [128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248, 256, 264, 272, 280, 288, 296, 304, 312,
 320, 328, 336, 344, 352, 360, 368, 376, 384, 392, 400, 408, 416, 424, 432, 440, 448, 456, 464, 472, 480, 488, 496, 504,
 512, 520, 528, 536, 544, 552, 560, 568, 576, 584, 592, 600, 608, 616, 624, 632],
  savedLink := 640 }

set_option maxRecDepth 100000
set_option maxHeartbeats 0

theorem lexerFrame03_plan : planFrame LaserFragment.fn_939 2816 = lexerFrame03 := by decide +kernel

theorem lexerFrame03_valid : FrameCheck lexerS3 lexerFrame03 := by decide +kernel

#print axioms lexerFrame03_plan
#print axioms lexerFrame03_valid

end Validator.Lower.FragmentV1Alloc
