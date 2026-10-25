import Validator.Lower.FragmentV1Alloc.Allocation

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — kernel-check this function frame independently.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def lexerFrame12 : FunctionFrame := {
  function := "frame", offset := 14464, bytes := 624,
  homes := [
    Home.mk "at@1288" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 0 false (some 9),
    Home.mk "depth@1298" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 8 false (some 10),
    Home.mk "$index0" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 16 false (some 11),
    Home.mk "$assignmentRhs1" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 24 false (some 12),
    Home.mk "$index2" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 32 false (some 13),
    Home.mk "$assignmentRhs3" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 40 false (some 14),
    Home.mk "$index4" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 48 false (some 15),
    Home.mk "$assignmentRhs5" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 56 false (some 19),
    Home.mk "$index6" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 64 false (some 20),
    Home.mk "$assignmentRhs7" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 72 false (some 21)
  ],
  descriptors := [
    DescriptorHome.mk "toks" 80 88
  ],
  results := [],
  temporaries := [96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248, 256, 264, 272, 280,
 288, 296, 304, 312, 320, 328, 336, 344, 352, 360, 368, 376, 384, 392, 400, 408, 416, 424, 432, 440, 448, 456, 464, 472,
 480, 488, 496, 504, 512, 520, 528, 536, 544, 552, 560, 568, 576, 584, 592, 600],
  savedLink := 608 }

set_option maxRecDepth 100000
set_option maxHeartbeats 0

theorem lexerFrame12_plan : planFrame LaserFragment.fn_946 14464 = lexerFrame12 := by decide +kernel

theorem lexerFrame12_valid : FrameCheck lexerS3 lexerFrame12 := by decide +kernel

#print axioms lexerFrame12_plan
#print axioms lexerFrame12_valid

end Validator.Lower.FragmentV1Alloc
