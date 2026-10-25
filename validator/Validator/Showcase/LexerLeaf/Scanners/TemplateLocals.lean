import Validator.Showcase.LexerLeaf.Scanners.TemplateParts

/-!
[observed] Checked lookups of the frozen template locals.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — shared scalar lookup certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

@[simp] theorem template_decl_000 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "start@1450") =
      some ⟨"start@1450", (.int .w64 .unsigned .size), "start@1450"⟩ := rfl

@[simp] theorem template_decl_001 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "limit@1463") =
      some ⟨"limit@1463", (.int .w64 .unsigned .size), "limit@1463"⟩ := rfl

@[simp] theorem template_decl_002 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "scratch@1476") =
      some ⟨"scratch@1476", (.int .w64 .unsigned .size), "scratch@1476"⟩ := rfl

@[simp] theorem template_decl_003 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$initializer0") =
      some ⟨"$initializer0", (.int .w64 .unsigned .size), "$initializer0"⟩ := rfl

@[simp] theorem template_decl_004 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "frames@1544") =
      some ⟨"frames@1544", (.int .w64 .unsigned .size), "frames@1544"⟩ := rfl

@[simp] theorem template_decl_005 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$callArgument1") =
      some ⟨"$callArgument1", (.int .w64 .unsigned .size), "$callArgument1"⟩ := rfl

@[simp] theorem template_decl_006 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$callArgument2") =
      some ⟨"$callArgument2", (.int .w32 .unsigned .machine), "$callArgument2"⟩ := rfl

@[simp] theorem template_decl_007 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs3") =
      some ⟨"$lhs3", (.int .w64 .unsigned .size), "$lhs3"⟩ := rfl

@[simp] theorem template_decl_008 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs4") =
      some ⟨"$rhs4", (.int .w64 .unsigned .size), "$rhs4"⟩ := rfl

@[simp] theorem template_decl_009 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$initializer5") =
      some ⟨"$initializer5", (.int .w64 .unsigned .size), "$initializer5"⟩ := rfl

@[simp] theorem template_decl_010 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "i@1597") =
      some ⟨"i@1597", (.int .w64 .unsigned .size), "i@1597"⟩ := rfl

@[simp] theorem template_decl_011 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs6") =
      some ⟨"$lhs6", (.int .w64 .unsigned .size), "$lhs6"⟩ := rfl

@[simp] theorem template_decl_012 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs7") =
      some ⟨"$rhs7", (.int .w64 .unsigned .size), "$rhs7"⟩ := rfl

@[simp] theorem template_decl_013 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$index8") =
      some ⟨"$index8", (.int .w64 .unsigned .size), "$index8"⟩ := rfl

@[simp] theorem template_decl_014 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$loadField9") =
      some ⟨"$loadField9", (.int .w8 .unsigned .machine), "$loadField9"⟩ := rfl

@[simp] theorem template_decl_015 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$initializer10") =
      some ⟨"$initializer10", (.int .w8 .unsigned .machine), "$initializer10"⟩ := rfl

@[simp] theorem template_decl_016 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "c@1761") =
      some ⟨"c@1761", (.int .w8 .unsigned .machine), "c@1761"⟩ := rfl

@[simp] theorem template_decl_017 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft11") =
      some ⟨"$equalityLeft11", (.int .w8 .unsigned .machine), "$equalityLeft11"⟩ := rfl

@[simp] theorem template_decl_018 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight12") =
      some ⟨"$equalityRight12", (.int .w8 .unsigned .machine), "$equalityRight12"⟩ := rfl

@[simp] theorem template_decl_019 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$compoundPlace13") =
      some ⟨"$compoundPlace13", (.int .w64 .unsigned .size), "$compoundPlace13"⟩ := rfl

@[simp] theorem template_decl_020 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs14") =
      some ⟨"$assignmentRhs14", (.int .w64 .unsigned .size), "$assignmentRhs14"⟩ := rfl

@[simp] theorem template_decl_021 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs15") =
      some ⟨"$lhs15", (.int .w64 .unsigned .size), "$lhs15"⟩ := rfl

@[simp] theorem template_decl_022 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs16") =
      some ⟨"$rhs16", (.int .w64 .unsigned .size), "$rhs16"⟩ := rfl

@[simp] theorem template_decl_023 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs17") =
      some ⟨"$lhs17", (.int .w64 .unsigned .size), "$lhs17"⟩ := rfl

@[simp] theorem template_decl_024 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs18") =
      some ⟨"$rhs18", (.int .w64 .unsigned .size), "$rhs18"⟩ := rfl

@[simp] theorem template_decl_025 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$index19") =
      some ⟨"$index19", (.int .w64 .unsigned .size), "$index19"⟩ := rfl

@[simp] theorem template_decl_026 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$loadField20") =
      some ⟨"$loadField20", (.int .w32 .unsigned .machine), "$loadField20"⟩ := rfl

@[simp] theorem template_decl_027 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$initializer21") =
      some ⟨"$initializer21", (.int .w32 .unsigned .machine), "$initializer21"⟩ := rfl

@[simp] theorem template_decl_028 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "depth@1829") =
      some ⟨"depth@1829", (.int .w32 .unsigned .machine), "depth@1829"⟩ := rfl

@[simp] theorem template_decl_029 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft22") =
      some ⟨"$equalityLeft22", (.int .w32 .unsigned .machine), "$equalityLeft22"⟩ := rfl

@[simp] theorem template_decl_030 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight23") =
      some ⟨"$equalityRight23", (.int .w32 .unsigned .machine), "$equalityRight23"⟩ := rfl

@[simp] theorem template_decl_031 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft24") =
      some ⟨"$equalityLeft24", (.int .w8 .unsigned .machine), "$equalityLeft24"⟩ := rfl

@[simp] theorem template_decl_032 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight25") =
      some ⟨"$equalityRight25", (.int .w8 .unsigned .machine), "$equalityRight25"⟩ := rfl

@[simp] theorem template_decl_033 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$compoundPlace26") =
      some ⟨"$compoundPlace26", (.int .w64 .unsigned .size), "$compoundPlace26"⟩ := rfl

@[simp] theorem template_decl_034 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs27") =
      some ⟨"$assignmentRhs27", (.int .w64 .unsigned .size), "$assignmentRhs27"⟩ := rfl

@[simp] theorem template_decl_035 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft28") =
      some ⟨"$equalityLeft28", (.int .w64 .unsigned .size), "$equalityLeft28"⟩ := rfl

@[simp] theorem template_decl_036 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight29") =
      some ⟨"$equalityRight29", (.int .w64 .unsigned .size), "$equalityRight29"⟩ := rfl

@[simp] theorem template_decl_037 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs30") =
      some ⟨"$lhs30", (.int .w64 .unsigned .size), "$lhs30"⟩ := rfl

@[simp] theorem template_decl_038 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs31") =
      some ⟨"$rhs31", (.int .w64 .unsigned .size), "$rhs31"⟩ := rfl

@[simp] theorem template_decl_039 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft32") =
      some ⟨"$equalityLeft32", (.int .w8 .unsigned .machine), "$equalityLeft32"⟩ := rfl

@[simp] theorem template_decl_040 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight33") =
      some ⟨"$equalityRight33", (.int .w8 .unsigned .machine), "$equalityRight33"⟩ := rfl

@[simp] theorem template_decl_041 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$shortCircuitLeft34") =
      some ⟨"$shortCircuitLeft34", .bool, "$shortCircuitLeft34"⟩ := rfl

@[simp] theorem template_decl_042 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$shortCircuitResult35") =
      some ⟨"$shortCircuitResult35", .bool, "$shortCircuitResult35"⟩ := rfl

@[simp] theorem template_decl_043 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs36") =
      some ⟨"$lhs36", (.int .w64 .unsigned .size), "$lhs36"⟩ := rfl

@[simp] theorem template_decl_044 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs37") =
      some ⟨"$rhs37", (.int .w64 .unsigned .size), "$rhs37"⟩ := rfl

@[simp] theorem template_decl_045 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$callArgument38") =
      some ⟨"$callArgument38", (.int .w64 .unsigned .size), "$callArgument38"⟩ := rfl

@[simp] theorem template_decl_046 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$callResult39") =
      some ⟨"$callResult39", (.int .w8 .unsigned .machine), "$callResult39"⟩ := rfl

@[simp] theorem template_decl_047 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft40") =
      some ⟨"$equalityLeft40", (.int .w8 .unsigned .machine), "$equalityLeft40"⟩ := rfl

@[simp] theorem template_decl_048 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight41") =
      some ⟨"$equalityRight41", (.int .w8 .unsigned .machine), "$equalityRight41"⟩ := rfl

@[simp] theorem template_decl_049 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs42") =
      some ⟨"$lhs42", (.int .w64 .unsigned .size), "$lhs42"⟩ := rfl

@[simp] theorem template_decl_050 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs43") =
      some ⟨"$rhs43", (.int .w64 .unsigned .size), "$rhs43"⟩ := rfl

@[simp] theorem template_decl_051 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$callArgument44") =
      some ⟨"$callArgument44", (.int .w64 .unsigned .size), "$callArgument44"⟩ := rfl

@[simp] theorem template_decl_052 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$callArgument45") =
      some ⟨"$callArgument45", (.int .w32 .unsigned .machine), "$callArgument45"⟩ := rfl

@[simp] theorem template_decl_053 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$compoundPlace46") =
      some ⟨"$compoundPlace46", (.int .w64 .unsigned .size), "$compoundPlace46"⟩ := rfl

@[simp] theorem template_decl_054 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs47") =
      some ⟨"$assignmentRhs47", (.int .w64 .unsigned .size), "$assignmentRhs47"⟩ := rfl

@[simp] theorem template_decl_055 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$compoundPlace48") =
      some ⟨"$compoundPlace48", (.int .w64 .unsigned .size), "$compoundPlace48"⟩ := rfl

@[simp] theorem template_decl_056 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs49") =
      some ⟨"$assignmentRhs49", (.int .w64 .unsigned .size), "$assignmentRhs49"⟩ := rfl

@[simp] theorem template_decl_057 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft50") =
      some ⟨"$equalityLeft50", (.int .w8 .unsigned .machine), "$equalityLeft50"⟩ := rfl

@[simp] theorem template_decl_058 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight51") =
      some ⟨"$equalityRight51", (.int .w8 .unsigned .machine), "$equalityRight51"⟩ := rfl

@[simp] theorem template_decl_059 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs52") =
      some ⟨"$lhs52", (.int .w64 .unsigned .size), "$lhs52"⟩ := rfl

@[simp] theorem template_decl_060 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs53") =
      some ⟨"$rhs53", (.int .w64 .unsigned .size), "$rhs53"⟩ := rfl

@[simp] theorem template_decl_061 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs54") =
      some ⟨"$lhs54", (.int .w64 .unsigned .size), "$lhs54"⟩ := rfl

@[simp] theorem template_decl_062 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs55") =
      some ⟨"$rhs55", (.int .w64 .unsigned .size), "$rhs55"⟩ := rfl

@[simp] theorem template_decl_063 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$index56") =
      some ⟨"$index56", (.int .w64 .unsigned .size), "$index56"⟩ := rfl

@[simp] theorem template_decl_064 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs57") =
      some ⟨"$lhs57", (.int .w32 .unsigned .machine), "$lhs57"⟩ := rfl

@[simp] theorem template_decl_065 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs58") =
      some ⟨"$rhs58", (.int .w32 .unsigned .machine), "$rhs58"⟩ := rfl

@[simp] theorem template_decl_066 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs59") =
      some ⟨"$assignmentRhs59", (.int .w32 .unsigned .machine), "$assignmentRhs59"⟩ := rfl

@[simp] theorem template_decl_067 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft60") =
      some ⟨"$equalityLeft60", (.int .w8 .unsigned .machine), "$equalityLeft60"⟩ := rfl

@[simp] theorem template_decl_068 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight61") =
      some ⟨"$equalityRight61", (.int .w8 .unsigned .machine), "$equalityRight61"⟩ := rfl

@[simp] theorem template_decl_069 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft62") =
      some ⟨"$equalityLeft62", (.int .w32 .unsigned .machine), "$equalityLeft62"⟩ := rfl

@[simp] theorem template_decl_070 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight63") =
      some ⟨"$equalityRight63", (.int .w32 .unsigned .machine), "$equalityRight63"⟩ := rfl

@[simp] theorem template_decl_071 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$compoundPlace64") =
      some ⟨"$compoundPlace64", (.int .w64 .unsigned .size), "$compoundPlace64"⟩ := rfl

@[simp] theorem template_decl_072 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs65") =
      some ⟨"$assignmentRhs65", (.int .w64 .unsigned .size), "$assignmentRhs65"⟩ := rfl

@[simp] theorem template_decl_073 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs66") =
      some ⟨"$lhs66", (.int .w64 .unsigned .size), "$lhs66"⟩ := rfl

@[simp] theorem template_decl_074 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs67") =
      some ⟨"$rhs67", (.int .w64 .unsigned .size), "$rhs67"⟩ := rfl

@[simp] theorem template_decl_075 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs68") =
      some ⟨"$lhs68", (.int .w64 .unsigned .size), "$lhs68"⟩ := rfl

@[simp] theorem template_decl_076 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs69") =
      some ⟨"$rhs69", (.int .w64 .unsigned .size), "$rhs69"⟩ := rfl

@[simp] theorem template_decl_077 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$index70") =
      some ⟨"$index70", (.int .w64 .unsigned .size), "$index70"⟩ := rfl

@[simp] theorem template_decl_078 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs71") =
      some ⟨"$lhs71", (.int .w32 .unsigned .machine), "$lhs71"⟩ := rfl

@[simp] theorem template_decl_079 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs72") =
      some ⟨"$rhs72", (.int .w32 .unsigned .machine), "$rhs72"⟩ := rfl

@[simp] theorem template_decl_080 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs73") =
      some ⟨"$assignmentRhs73", (.int .w32 .unsigned .machine), "$assignmentRhs73"⟩ := rfl

@[simp] theorem template_decl_081 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft74") =
      some ⟨"$equalityLeft74", (.int .w8 .unsigned .machine), "$equalityLeft74"⟩ := rfl

@[simp] theorem template_decl_082 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight75") =
      some ⟨"$equalityRight75", (.int .w8 .unsigned .machine), "$equalityRight75"⟩ := rfl

@[simp] theorem template_decl_083 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs76") =
      some ⟨"$lhs76", (.int .w64 .unsigned .size), "$lhs76"⟩ := rfl

@[simp] theorem template_decl_084 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs77") =
      some ⟨"$rhs77", (.int .w64 .unsigned .size), "$rhs77"⟩ := rfl

@[simp] theorem template_decl_085 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$callArgument78") =
      some ⟨"$callArgument78", (.int .w64 .unsigned .size), "$callArgument78"⟩ := rfl

@[simp] theorem template_decl_086 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$callArgument79") =
      some ⟨"$callArgument79", (.int .w32 .unsigned .machine), "$callArgument79"⟩ := rfl

@[simp] theorem template_decl_087 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$compoundPlace80") =
      some ⟨"$compoundPlace80", (.int .w64 .unsigned .size), "$compoundPlace80"⟩ := rfl

@[simp] theorem template_decl_088 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs81") =
      some ⟨"$assignmentRhs81", (.int .w64 .unsigned .size), "$assignmentRhs81"⟩ := rfl

@[simp] theorem template_decl_089 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft82") =
      some ⟨"$equalityLeft82", (.int .w8 .unsigned .machine), "$equalityLeft82"⟩ := rfl

@[simp] theorem template_decl_090 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight83") =
      some ⟨"$equalityRight83", (.int .w8 .unsigned .machine), "$equalityRight83"⟩ := rfl

@[simp] theorem template_decl_091 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$compoundPlace84") =
      some ⟨"$compoundPlace84", (.int .w64 .unsigned .size), "$compoundPlace84"⟩ := rfl

@[simp] theorem template_decl_092 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs85") =
      some ⟨"$assignmentRhs85", (.int .w64 .unsigned .size), "$assignmentRhs85"⟩ := rfl

@[simp] theorem template_decl_093 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs86") =
      some ⟨"$lhs86", (.int .w64 .unsigned .size), "$lhs86"⟩ := rfl

@[simp] theorem template_decl_094 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs87") =
      some ⟨"$rhs87", (.int .w64 .unsigned .size), "$rhs87"⟩ := rfl

@[simp] theorem template_decl_095 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$shortCircuitLeft88") =
      some ⟨"$shortCircuitLeft88", .bool, "$shortCircuitLeft88"⟩ := rfl

@[simp] theorem template_decl_096 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$shortCircuitResult89") =
      some ⟨"$shortCircuitResult89", .bool, "$shortCircuitResult89"⟩ := rfl

@[simp] theorem template_decl_097 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$index90") =
      some ⟨"$index90", (.int .w64 .unsigned .size), "$index90"⟩ := rfl

@[simp] theorem template_decl_098 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$loadField91") =
      some ⟨"$loadField91", (.int .w8 .unsigned .machine), "$loadField91"⟩ := rfl

@[simp] theorem template_decl_099 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft92") =
      some ⟨"$equalityLeft92", (.int .w8 .unsigned .machine), "$equalityLeft92"⟩ := rfl

@[simp] theorem template_decl_100 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight93") =
      some ⟨"$equalityRight93", (.int .w8 .unsigned .machine), "$equalityRight93"⟩ := rfl

@[simp] theorem template_decl_101 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$compoundPlace94") =
      some ⟨"$compoundPlace94", (.int .w64 .unsigned .size), "$compoundPlace94"⟩ := rfl

@[simp] theorem template_decl_102 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$ifResult95") =
      some ⟨"$ifResult95", (.int .w64 .unsigned .size), "$ifResult95"⟩ := rfl

@[simp] theorem template_decl_103 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$index96") =
      some ⟨"$index96", (.int .w64 .unsigned .size), "$index96"⟩ := rfl

@[simp] theorem template_decl_104 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$loadField97") =
      some ⟨"$loadField97", (.int .w8 .unsigned .machine), "$loadField97"⟩ := rfl

@[simp] theorem template_decl_105 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityLeft98") =
      some ⟨"$equalityLeft98", (.int .w8 .unsigned .machine), "$equalityLeft98"⟩ := rfl

@[simp] theorem template_decl_106 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$equalityRight99") =
      some ⟨"$equalityRight99", (.int .w8 .unsigned .machine), "$equalityRight99"⟩ := rfl

@[simp] theorem template_decl_107 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs100") =
      some ⟨"$assignmentRhs100", (.int .w64 .unsigned .size), "$assignmentRhs100"⟩ := rfl

@[simp] theorem template_decl_108 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$lhs101") =
      some ⟨"$lhs101", (.int .w64 .unsigned .size), "$lhs101"⟩ := rfl

@[simp] theorem template_decl_109 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$rhs102") =
      some ⟨"$rhs102", (.int .w64 .unsigned .size), "$rhs102"⟩ := rfl

@[simp] theorem template_decl_110 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$compoundPlace103") =
      some ⟨"$compoundPlace103", (.int .w64 .unsigned .size), "$compoundPlace103"⟩ := rfl

@[simp] theorem template_decl_111 :
    LaserFragment.fn_947.locals.find? (fun d => d.name == "$assignmentRhs104") =
      some ⟨"$assignmentRhs104", (.int .w64 .unsigned .size), "$assignmentRhs104"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.Scanners
