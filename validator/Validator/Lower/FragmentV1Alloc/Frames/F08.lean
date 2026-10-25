import Validator.Lower.FragmentV1Alloc.Allocation

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — kernel-check this function frame independently.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def lexerFrame08 : FunctionFrame := {
  function := "ident_end", offset := 8608, bytes := 1088,
  homes := [
    Home.mk "start@811" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 0 false (some 9),
    Home.mk "limit@824" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 8 false (some 10),
    Home.mk "$initializer0" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 16 false (some 12),
    Home.mk "i@857" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 24 false (some 11),
    Home.mk "$lhs1" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 32 false (some 13),
    Home.mk "$rhs2" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 40 false (some 14),
    Home.mk "$shortCircuitLeft3" (Validator.Showcase.FragmentV1.Ty.bool) 48 false (some 15),
    Home.mk "$shortCircuitResult4" (Validator.Showcase.FragmentV1.Ty.bool) 56 false (some 19),
    Home.mk "$index5" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 64 false (some 20),
    Home.mk "$loadField6" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 72 false (some 21),
    Home.mk "$eagerPredicateArgument7" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 80 false (some 22),
    Home.mk "$eagerPredicateArgument8" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 88 false (some 23),
    Home.mk "$lhs9" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 96 false (some 24),
    Home.mk "$rhs10" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 104 false (some 25),
    Home.mk "$shortCircuitLeft11" (Validator.Showcase.FragmentV1.Ty.bool) 112 false (some 26),
    Home.mk "$shortCircuitResult12" (Validator.Showcase.FragmentV1.Ty.bool) 120 false (some 27),
    Home.mk "$lhs13" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 128 false (some 28),
    Home.mk "$rhs14" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 136 false none,
    Home.mk "$shortCircuitLeft15" (Validator.Showcase.FragmentV1.Ty.bool) 144 false none,
    Home.mk "$shortCircuitResult16" (Validator.Showcase.FragmentV1.Ty.bool) 152 false none,
    Home.mk "$lhs17" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 160 false none,
    Home.mk "$rhs18" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 168 false none,
    Home.mk "$shortCircuitLeft19" (Validator.Showcase.FragmentV1.Ty.bool) 176 false none,
    Home.mk "$shortCircuitResult20" (Validator.Showcase.FragmentV1.Ty.bool) 184 false none,
    Home.mk "$lhs21" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 192 false none,
    Home.mk "$rhs22" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 200 false none,
    Home.mk "$shortCircuitLeft23" (Validator.Showcase.FragmentV1.Ty.bool) 208 false none,
    Home.mk "$shortCircuitResult24" (Validator.Showcase.FragmentV1.Ty.bool) 216 false none,
    Home.mk "$eagerPredicateArgument25" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 224 false none,
    Home.mk "$lhs26" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 232 false none,
    Home.mk "$rhs27" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 240 false none,
    Home.mk "$shortCircuitLeft28" (Validator.Showcase.FragmentV1.Ty.bool) 248 false none,
    Home.mk "$shortCircuitResult29" (Validator.Showcase.FragmentV1.Ty.bool) 256 false none,
    Home.mk "$lhs30" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 264 false none,
    Home.mk "$rhs31" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 272 false none,
    Home.mk "$shortCircuitLeft32" (Validator.Showcase.FragmentV1.Ty.bool) 280 false none,
    Home.mk "$shortCircuitResult33" (Validator.Showcase.FragmentV1.Ty.bool) 288 false none,
    Home.mk "$equalityLeft34" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 296 false none,
    Home.mk "$equalityRight35" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 304 false none,
    Home.mk "$shortCircuitLeft36" (Validator.Showcase.FragmentV1.Ty.bool) 312 false none,
    Home.mk "$shortCircuitResult37" (Validator.Showcase.FragmentV1.Ty.bool) 320 false none,
    Home.mk "$index38" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 328 false none,
    Home.mk "$loadField39" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 336 false none,
    Home.mk "$equalityLeft40" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 344 false none,
    Home.mk "$equalityRight41" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 352 false none,
    Home.mk "$shortCircuitLeft42" (Validator.Showcase.FragmentV1.Ty.bool) 360 false none,
    Home.mk "$shortCircuitResult43" (Validator.Showcase.FragmentV1.Ty.bool) 368 false none,
    Home.mk "$lhs44" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 376 false none,
    Home.mk "$rhs45" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 384 false none,
    Home.mk "$callArgument46" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 392 false none,
    Home.mk "$callResult47" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 400 false none,
    Home.mk "$eagerPredicateArgument48" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 408 false none,
    Home.mk "$lhs49" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 416 false none,
    Home.mk "$rhs50" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 424 false none,
    Home.mk "$shortCircuitLeft51" (Validator.Showcase.FragmentV1.Ty.bool) 432 false none,
    Home.mk "$shortCircuitResult52" (Validator.Showcase.FragmentV1.Ty.bool) 440 false none,
    Home.mk "$lhs53" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 448 false none,
    Home.mk "$rhs54" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 456 false none,
    Home.mk "$shortCircuitLeft55" (Validator.Showcase.FragmentV1.Ty.bool) 464 false none,
    Home.mk "$shortCircuitResult56" (Validator.Showcase.FragmentV1.Ty.bool) 472 false none,
    Home.mk "$lhs57" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 480 false none,
    Home.mk "$rhs58" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 488 false none,
    Home.mk "$shortCircuitLeft59" (Validator.Showcase.FragmentV1.Ty.bool) 496 false none,
    Home.mk "$shortCircuitResult60" (Validator.Showcase.FragmentV1.Ty.bool) 504 false none,
    Home.mk "$lhs61" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 512 false none,
    Home.mk "$rhs62" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w8) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.machine)) 520 false none,
    Home.mk "$compoundPlace63" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 528 false none,
    Home.mk "$assignmentRhs64" (Validator.Showcase.FragmentV1.Ty.int (Validator.Showcase.FragmentV1.Width.w64) (Validator.Showcase.FragmentV1.Signedness.unsigned) (Validator.Showcase.FragmentV1.SourceKind.size)) 536 false none
  ],
  descriptors := [
    DescriptorHome.mk "b" 544 552
  ],
  results := [560],
  temporaries := [568, 576, 584, 592, 600, 608, 616, 624, 632, 640, 648, 656, 664, 672, 680, 688, 696, 704, 712, 720, 728, 736, 744, 752,
 760, 768, 776, 784, 792, 800, 808, 816, 824, 832, 840, 848, 856, 864, 872, 880, 888, 896, 904, 912, 920, 928, 936, 944,
 952, 960, 968, 976, 984, 992, 1000, 1008, 1016, 1024, 1032, 1040, 1048, 1056, 1064, 1072],
  savedLink := 1080 }

set_option maxRecDepth 100000
set_option maxHeartbeats 0

theorem lexerFrame08_plan : planFrame LaserFragment.fn_945 8608 = lexerFrame08 := by decide +kernel

theorem lexerFrame08_valid : FrameCheck lexerS3 lexerFrame08 := by decide +kernel

#print axioms lexerFrame08_plan
#print axioms lexerFrame08_valid

end Validator.Lower.FragmentV1Alloc
