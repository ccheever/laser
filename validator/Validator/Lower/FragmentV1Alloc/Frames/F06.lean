import Validator.Lower.FragmentV1Alloc.Allocation

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — kernel-check this function frame independently.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def lexerFrame06 : FunctionFrame := {
  function := "emit", offset := 6976, bytes := 864,
  homes := [
    Home.mk "kind@937" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 0 false (some 9),
    Home.mk "begin@948" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 8 false (some 10),
    Home.mk "end@961" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 16 false (some 11),
    Home.mk "col@972" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 24 false (some 12),
    Home.mk "s@989.ntok" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 32 true none,
    Home.mk "s@989.nref" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 40 true none,
    Home.mk "s@989.depth" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 48 true none,
    Home.mk "s@989.line" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 56 true none,
    Home.mk "s@989.base" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 64 true none,
    Home.mk "s@989.seen" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 72 true none,
    Home.mk "s@989.first" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 80 true none,
    Home.mk "s@989.second" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 88 true none,
    Home.mk "$equalityLeft0" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 96 false (some 13),
    Home.mk "$equalityRight1" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 104 false (some 14),
    Home.mk "$index2" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 112 false (some 15),
    Home.mk "$conversionArg3" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 120 false (some 19),
    Home.mk "$optionPayload4" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 128 false (some 20),
    Home.mk "$receiver5" (Validator.Showcase.FragmentV1.Ty.bool) 136 false (some 21),
    Home.mk "$receiver6" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 144 false (some 22),
    Home.mk "$assignmentRhs7" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 152 false (some 23),
    Home.mk "$index8" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 160 false (some 24),
    Home.mk "$conversionArg9" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 168 false (some 25),
    Home.mk "$optionPayload10" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 176 false (some 26),
    Home.mk "$receiver11" (Validator.Showcase.FragmentV1.Ty.bool) 184 false (some 27),
    Home.mk "$receiver12" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 192 false (some 28),
    Home.mk "$assignmentRhs13" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 200 false none,
    Home.mk "$index14" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 208 false none,
    Home.mk "$assignmentRhs15" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 216 false none,
    Home.mk "$index16" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 224 false none,
    Home.mk "$conversionArg17" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 232 false none,
    Home.mk "$optionPayload18" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 240 false none,
    Home.mk "$receiver19" (Validator.Showcase.FragmentV1.Ty.bool) 248 false none,
    Home.mk "$receiver20" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 256 false none,
    Home.mk "$lhs21" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 264 false none,
    Home.mk "$rhs22" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.signed) (Validator.Showcase.FragmentV1.SourceKind.i53)) 272 false none,
    Home.mk "$lhs23" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 280 false none,
    Home.mk "$rhs24" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 288 false none,
    Home.mk "$assignmentRhs25" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w32) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 296 false none,
    Home.mk "$compoundPlace26" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 304 false none,
    Home.mk "$assignmentRhs27" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 312 false none
  ],
  descriptors := [
    DescriptorHome.mk "toks" 320 328
  ],
  results := [],
  temporaries := [336, 344, 352, 360, 368, 376, 384, 392, 400, 408, 416, 424, 432, 440, 448, 456, 464, 472, 480, 488, 496, 504, 512, 520,
 528, 536, 544, 552, 560, 568, 576, 584, 592, 600, 608, 616, 624, 632, 640, 648, 656, 664, 672, 680, 688, 696, 704, 712,
 720, 728, 736, 744, 752, 760, 768, 776, 784, 792, 800, 808, 816, 824, 832, 840],
  savedLink := 848 }

set_option maxRecDepth 100000
set_option maxHeartbeats 0

theorem lexerFrame06_plan : planFrame LaserFragment.fn_933 6976 = lexerFrame06 := by decide +kernel

theorem lexerFrame06_valid : FrameCheck lexerS3 lexerFrame06 := by decide +kernel

#print axioms lexerFrame06_plan
#print axioms lexerFrame06_valid

end Validator.Lower.FragmentV1Alloc
