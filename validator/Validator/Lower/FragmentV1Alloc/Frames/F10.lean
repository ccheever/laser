import Validator.Lower.FragmentV1Alloc.Allocation

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — kernel-check this function frame independently.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def lexerFrame10 : FunctionFrame := {
  function := "threshold_digit", offset := 12320, bytes := 544,
  homes := [
    Home.mk "i@265" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 0 false (some 9),
    Home.mk "$thresholdNumericDigit0" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 8 false (some 10)
  ],
  descriptors := [
  ],
  results := [16],
  temporaries := [24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224,
 232, 240, 248, 256, 264, 272, 280, 288, 296, 304, 312, 320, 328, 336, 344, 352, 360, 368, 376, 384, 392, 400, 408, 416,
 424, 432, 440, 448, 456, 464, 472, 480, 488, 496, 504, 512, 520, 528],
  savedLink := 536 }

set_option maxRecDepth 100000
set_option maxHeartbeats 0

theorem lexerFrame10_plan : planFrame LaserFragment.fn_937 12320 = lexerFrame10 := by decide +kernel

theorem lexerFrame10_valid : FrameCheck lexerS3 lexerFrame10 := by decide +kernel

#print axioms lexerFrame10_plan
#print axioms lexerFrame10_valid

end Validator.Lower.FragmentV1Alloc
