import Validator.Lower.FragmentV1Alloc.Allocation

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — kernel-check this function frame independently.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def lexerFrame04 : FunctionFrame := {
  function := "digit", offset := 3472, bytes := 592,
  homes := [
    Home.mk "c@359" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 0 false (some 9),
    Home.mk "$lhs0" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 8 false (some 10),
    Home.mk "$rhs1" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 16 false (some 11),
    Home.mk "$shortCircuitLeft2" (Validator.Showcase.FragmentV1.Ty.bool) 24 false (some 12),
    Home.mk "$shortCircuitResult3" (Validator.Showcase.FragmentV1.Ty.bool) 32 false (some 13),
    Home.mk "$lhs4" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 40 false (some 14),
    Home.mk "$rhs5" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 48 false (some 15)
  ],
  descriptors := [
  ],
  results := [56],
  temporaries := [64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248, 256,
 264, 272, 280, 288, 296, 304, 312, 320, 328, 336, 344, 352, 360, 368, 376, 384, 392, 400, 408, 416, 424, 432, 440, 448,
 456, 464, 472, 480, 488, 496, 504, 512, 520, 528, 536, 544, 552, 560, 568],
  savedLink := 576 }

set_option maxRecDepth 100000
set_option maxHeartbeats 0

theorem lexerFrame04_plan : planFrame LaserFragment.fn_940 3472 = lexerFrame04 := by decide +kernel

theorem lexerFrame04_valid : FrameCheck lexerS3 lexerFrame04 := by decide +kernel

#print axioms lexerFrame04_plan
#print axioms lexerFrame04_valid

end Validator.Lower.FragmentV1Alloc
