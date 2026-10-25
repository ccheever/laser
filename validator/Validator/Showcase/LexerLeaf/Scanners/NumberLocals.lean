import Validator.Showcase.LexerLeaf.Scanners.NumberParts

/-!
[observed] Frozen numeric local lookups, checked individually to bound normalization.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — typed numeric assignments.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384

@[simp] theorem number_decl_000 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "begin@4894") =
      some ⟨"begin@4894", (.int .w64 .unsigned .size), "begin@4894"⟩ := rfl

@[simp] theorem number_decl_001 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "end@4907") =
      some ⟨"end@4907", (.int .w64 .unsigned .size), "end@4907"⟩ := rfl

@[simp] theorem number_decl_002 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer0") =
      some ⟨"$initializer0", (.int .w64 .signed .machine), "$initializer0"⟩ := rfl

@[simp] theorem number_decl_003 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "integer_digits@4947") =
      some ⟨"integer_digits@4947", (.int .w64 .signed .machine), "integer_digits@4947"⟩ := rfl

@[simp] theorem number_decl_004 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer1") =
      some ⟨"$initializer1", (.int .w64 .signed .machine), "$initializer1"⟩ := rfl

@[simp] theorem number_decl_005 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "zeros@4981") =
      some ⟨"zeros@4981", (.int .w64 .signed .machine), "zeros@4981"⟩ := rfl

@[simp] theorem number_decl_006 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer2") =
      some ⟨"$initializer2", (.int .w64 .unsigned .size), "$initializer2"⟩ := rfl

@[simp] theorem number_decl_007 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "significant@5006") =
      some ⟨"significant@5006", (.int .w64 .unsigned .size), "significant@5006"⟩ := rfl

@[simp] theorem number_decl_008 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer3") =
      some ⟨"$initializer3", .bool, "$initializer3"⟩ := rfl

@[simp] theorem number_decl_009 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "fraction@5038") =
      some ⟨"fraction@5038", .bool, "fraction@5038"⟩ := rfl

@[simp] theorem number_decl_010 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer4") =
      some ⟨"$initializer4", (.int .w64 .signed .machine), "$initializer4"⟩ := rfl

@[simp] theorem number_decl_011 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "comparison@5065") =
      some ⟨"comparison@5065", (.int .w64 .signed .machine), "comparison@5065"⟩ := rfl

@[simp] theorem number_decl_012 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer5") =
      some ⟨"$initializer5", (.int .w64 .unsigned .size), "$initializer5"⟩ := rfl

@[simp] theorem number_decl_013 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "pos@5095") =
      some ⟨"pos@5095", (.int .w64 .unsigned .size), "pos@5095"⟩ := rfl

@[simp] theorem number_decl_014 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs6") =
      some ⟨"$lhs6", (.int .w64 .unsigned .size), "$lhs6"⟩ := rfl

@[simp] theorem number_decl_015 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs7") =
      some ⟨"$rhs7", (.int .w64 .unsigned .size), "$rhs7"⟩ := rfl

@[simp] theorem number_decl_016 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitLeft8") =
      some ⟨"$shortCircuitLeft8", .bool, "$shortCircuitLeft8"⟩ := rfl

@[simp] theorem number_decl_017 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitResult9") =
      some ⟨"$shortCircuitResult9", .bool, "$shortCircuitResult9"⟩ := rfl

@[simp] theorem number_decl_018 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$index10") =
      some ⟨"$index10", (.int .w64 .unsigned .size), "$index10"⟩ := rfl

@[simp] theorem number_decl_019 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$loadField11") =
      some ⟨"$loadField11", (.int .w8 .unsigned .machine), "$loadField11"⟩ := rfl

@[simp] theorem number_decl_020 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft12") =
      some ⟨"$equalityLeft12", (.int .w8 .unsigned .machine), "$equalityLeft12"⟩ := rfl

@[simp] theorem number_decl_021 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight13") =
      some ⟨"$equalityRight13", (.int .w8 .unsigned .machine), "$equalityRight13"⟩ := rfl

@[simp] theorem number_decl_022 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitLeft14") =
      some ⟨"$shortCircuitLeft14", .bool, "$shortCircuitLeft14"⟩ := rfl

@[simp] theorem number_decl_023 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitResult15") =
      some ⟨"$shortCircuitResult15", .bool, "$shortCircuitResult15"⟩ := rfl

@[simp] theorem number_decl_024 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$index16") =
      some ⟨"$index16", (.int .w64 .unsigned .size), "$index16"⟩ := rfl

@[simp] theorem number_decl_025 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$loadField17") =
      some ⟨"$loadField17", (.int .w8 .unsigned .machine), "$loadField17"⟩ := rfl

@[simp] theorem number_decl_026 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft18") =
      some ⟨"$equalityLeft18", (.int .w8 .unsigned .machine), "$equalityLeft18"⟩ := rfl

@[simp] theorem number_decl_027 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight19") =
      some ⟨"$equalityRight19", (.int .w8 .unsigned .machine), "$equalityRight19"⟩ := rfl

@[simp] theorem number_decl_028 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$index20") =
      some ⟨"$index20", (.int .w64 .unsigned .size), "$index20"⟩ := rfl

@[simp] theorem number_decl_029 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$loadField21") =
      some ⟨"$loadField21", (.int .w8 .unsigned .machine), "$loadField21"⟩ := rfl

@[simp] theorem number_decl_030 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer22") =
      some ⟨"$initializer22", (.int .w8 .unsigned .machine), "$initializer22"⟩ := rfl

@[simp] theorem number_decl_031 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "d@5227") =
      some ⟨"d@5227", (.int .w8 .unsigned .machine), "d@5227"⟩ := rfl

@[simp] theorem number_decl_032 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$compoundPlace23") =
      some ⟨"$compoundPlace23", (.int .w64 .unsigned .size), "$compoundPlace23"⟩ := rfl

@[simp] theorem number_decl_033 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs24") =
      some ⟨"$assignmentRhs24", (.int .w64 .unsigned .size), "$assignmentRhs24"⟩ := rfl

@[simp] theorem number_decl_034 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft25") =
      some ⟨"$equalityLeft25", (.int .w8 .unsigned .machine), "$equalityLeft25"⟩ := rfl

@[simp] theorem number_decl_035 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight26") =
      some ⟨"$equalityRight26", (.int .w8 .unsigned .machine), "$equalityRight26"⟩ := rfl

@[simp] theorem number_decl_036 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs27") =
      some ⟨"$assignmentRhs27", .bool, "$assignmentRhs27"⟩ := rfl

@[simp] theorem number_decl_037 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$compoundPlace28") =
      some ⟨"$compoundPlace28", (.int .w64 .signed .machine), "$compoundPlace28"⟩ := rfl

@[simp] theorem number_decl_038 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs29") =
      some ⟨"$assignmentRhs29", (.int .w64 .signed .machine), "$assignmentRhs29"⟩ := rfl

@[simp] theorem number_decl_039 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft30") =
      some ⟨"$equalityLeft30", (.int .w64 .unsigned .size), "$equalityLeft30"⟩ := rfl

@[simp] theorem number_decl_040 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight31") =
      some ⟨"$equalityRight31", (.int .w64 .unsigned .size), "$equalityRight31"⟩ := rfl

@[simp] theorem number_decl_041 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitLeft32") =
      some ⟨"$shortCircuitLeft32", .bool, "$shortCircuitLeft32"⟩ := rfl

@[simp] theorem number_decl_042 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitResult33") =
      some ⟨"$shortCircuitResult33", .bool, "$shortCircuitResult33"⟩ := rfl

@[simp] theorem number_decl_043 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft34") =
      some ⟨"$equalityLeft34", (.int .w8 .unsigned .machine), "$equalityLeft34"⟩ := rfl

@[simp] theorem number_decl_044 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight35") =
      some ⟨"$equalityRight35", (.int .w8 .unsigned .machine), "$equalityRight35"⟩ := rfl

@[simp] theorem number_decl_045 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$compoundPlace36") =
      some ⟨"$compoundPlace36", (.int .w64 .signed .machine), "$compoundPlace36"⟩ := rfl

@[simp] theorem number_decl_046 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs37") =
      some ⟨"$assignmentRhs37", (.int .w64 .signed .machine), "$assignmentRhs37"⟩ := rfl

@[simp] theorem number_decl_047 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft38") =
      some ⟨"$equalityLeft38", (.int .w64 .signed .machine), "$equalityLeft38"⟩ := rfl

@[simp] theorem number_decl_048 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight39") =
      some ⟨"$equalityRight39", (.int .w64 .signed .machine), "$equalityRight39"⟩ := rfl

@[simp] theorem number_decl_049 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$callArgument40") =
      some ⟨"$callArgument40", (.int .w64 .unsigned .size), "$callArgument40"⟩ := rfl

@[simp] theorem number_decl_050 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$callResult41") =
      some ⟨"$callResult41", (.int .w8 .unsigned .machine), "$callResult41"⟩ := rfl

@[simp] theorem number_decl_051 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer42") =
      some ⟨"$initializer42", (.int .w8 .unsigned .machine), "$initializer42"⟩ := rfl

@[simp] theorem number_decl_052 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "t@5472") =
      some ⟨"t@5472", (.int .w8 .unsigned .machine), "t@5472"⟩ := rfl

@[simp] theorem number_decl_053 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs43") =
      some ⟨"$lhs43", (.int .w8 .unsigned .machine), "$lhs43"⟩ := rfl

@[simp] theorem number_decl_054 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs44") =
      some ⟨"$rhs44", (.int .w8 .unsigned .machine), "$rhs44"⟩ := rfl

@[simp] theorem number_decl_055 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs45") =
      some ⟨"$assignmentRhs45", (.int .w64 .signed .machine), "$assignmentRhs45"⟩ := rfl

@[simp] theorem number_decl_056 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs46") =
      some ⟨"$lhs46", (.int .w8 .unsigned .machine), "$lhs46"⟩ := rfl

@[simp] theorem number_decl_057 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs47") =
      some ⟨"$rhs47", (.int .w8 .unsigned .machine), "$rhs47"⟩ := rfl

@[simp] theorem number_decl_058 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs48") =
      some ⟨"$assignmentRhs48", (.int .w64 .signed .machine), "$assignmentRhs48"⟩ := rfl

@[simp] theorem number_decl_059 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$compoundPlace49") =
      some ⟨"$compoundPlace49", (.int .w64 .unsigned .size), "$compoundPlace49"⟩ := rfl

@[simp] theorem number_decl_060 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs50") =
      some ⟨"$assignmentRhs50", (.int .w64 .unsigned .size), "$assignmentRhs50"⟩ := rfl

@[simp] theorem number_decl_061 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft51") =
      some ⟨"$equalityLeft51", (.int .w64 .unsigned .size), "$equalityLeft51"⟩ := rfl

@[simp] theorem number_decl_062 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight52") =
      some ⟨"$equalityRight52", (.int .w64 .unsigned .size), "$equalityRight52"⟩ := rfl

@[simp] theorem number_decl_063 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer53") =
      some ⟨"$initializer53", (.int .w64 .signed .machine), "$initializer53"⟩ := rfl

@[simp] theorem number_decl_064 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "exponent@5850") =
      some ⟨"exponent@5850", (.int .w64 .signed .machine), "exponent@5850"⟩ := rfl

@[simp] theorem number_decl_065 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs54") =
      some ⟨"$lhs54", (.int .w64 .unsigned .size), "$lhs54"⟩ := rfl

@[simp] theorem number_decl_066 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs55") =
      some ⟨"$rhs55", (.int .w64 .unsigned .size), "$rhs55"⟩ := rfl

@[simp] theorem number_decl_067 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$compoundPlace56") =
      some ⟨"$compoundPlace56", (.int .w64 .unsigned .size), "$compoundPlace56"⟩ := rfl

@[simp] theorem number_decl_068 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs57") =
      some ⟨"$assignmentRhs57", (.int .w64 .unsigned .size), "$assignmentRhs57"⟩ := rfl

@[simp] theorem number_decl_069 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$index58") =
      some ⟨"$index58", (.int .w64 .unsigned .size), "$index58"⟩ := rfl

@[simp] theorem number_decl_070 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$loadField59") =
      some ⟨"$loadField59", (.int .w8 .unsigned .machine), "$loadField59"⟩ := rfl

@[simp] theorem number_decl_071 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft60") =
      some ⟨"$equalityLeft60", (.int .w8 .unsigned .machine), "$equalityLeft60"⟩ := rfl

@[simp] theorem number_decl_072 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight61") =
      some ⟨"$equalityRight61", (.int .w8 .unsigned .machine), "$equalityRight61"⟩ := rfl

@[simp] theorem number_decl_073 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer62") =
      some ⟨"$initializer62", .bool, "$initializer62"⟩ := rfl

@[simp] theorem number_decl_074 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "negative@5906") =
      some ⟨"negative@5906", .bool, "negative@5906"⟩ := rfl

@[simp] theorem number_decl_075 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$index63") =
      some ⟨"$index63", (.int .w64 .unsigned .size), "$index63"⟩ := rfl

@[simp] theorem number_decl_076 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$loadField64") =
      some ⟨"$loadField64", (.int .w8 .unsigned .machine), "$loadField64"⟩ := rfl

@[simp] theorem number_decl_077 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft65") =
      some ⟨"$equalityLeft65", (.int .w8 .unsigned .machine), "$equalityLeft65"⟩ := rfl

@[simp] theorem number_decl_078 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight66") =
      some ⟨"$equalityRight66", (.int .w8 .unsigned .machine), "$equalityRight66"⟩ := rfl

@[simp] theorem number_decl_079 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitLeft67") =
      some ⟨"$shortCircuitLeft67", .bool, "$shortCircuitLeft67"⟩ := rfl

@[simp] theorem number_decl_080 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitResult68") =
      some ⟨"$shortCircuitResult68", .bool, "$shortCircuitResult68"⟩ := rfl

@[simp] theorem number_decl_081 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$index69") =
      some ⟨"$index69", (.int .w64 .unsigned .size), "$index69"⟩ := rfl

@[simp] theorem number_decl_082 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$loadField70") =
      some ⟨"$loadField70", (.int .w8 .unsigned .machine), "$loadField70"⟩ := rfl

@[simp] theorem number_decl_083 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft71") =
      some ⟨"$equalityLeft71", (.int .w8 .unsigned .machine), "$equalityLeft71"⟩ := rfl

@[simp] theorem number_decl_084 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight72") =
      some ⟨"$equalityRight72", (.int .w8 .unsigned .machine), "$equalityRight72"⟩ := rfl

@[simp] theorem number_decl_085 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$compoundPlace73") =
      some ⟨"$compoundPlace73", (.int .w64 .unsigned .size), "$compoundPlace73"⟩ := rfl

@[simp] theorem number_decl_086 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs74") =
      some ⟨"$assignmentRhs74", (.int .w64 .unsigned .size), "$assignmentRhs74"⟩ := rfl

@[simp] theorem number_decl_087 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs75") =
      some ⟨"$lhs75", (.int .w64 .unsigned .size), "$lhs75"⟩ := rfl

@[simp] theorem number_decl_088 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs76") =
      some ⟨"$rhs76", (.int .w64 .unsigned .size), "$rhs76"⟩ := rfl

@[simp] theorem number_decl_089 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs77") =
      some ⟨"$lhs77", (.int .w64 .signed .machine), "$lhs77"⟩ := rfl

@[simp] theorem number_decl_090 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs78") =
      some ⟨"$rhs78", (.int .w64 .signed .machine), "$rhs78"⟩ := rfl

@[simp] theorem number_decl_091 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs79") =
      some ⟨"$lhs79", (.int .w64 .signed .machine), "$lhs79"⟩ := rfl

@[simp] theorem number_decl_092 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs80") =
      some ⟨"$rhs80", (.int .w64 .signed .machine), "$rhs80"⟩ := rfl

@[simp] theorem number_decl_093 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs81") =
      some ⟨"$lhs81", (.int .w64 .signed .machine), "$lhs81"⟩ := rfl

@[simp] theorem number_decl_094 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$index82") =
      some ⟨"$index82", (.int .w64 .unsigned .size), "$index82"⟩ := rfl

@[simp] theorem number_decl_095 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$loadField83") =
      some ⟨"$loadField83", (.int .w8 .unsigned .machine), "$loadField83"⟩ := rfl

@[simp] theorem number_decl_096 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs84") =
      some ⟨"$lhs84", (.int .w8 .unsigned .machine), "$lhs84"⟩ := rfl

@[simp] theorem number_decl_097 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs85") =
      some ⟨"$rhs85", (.int .w8 .unsigned .machine), "$rhs85"⟩ := rfl

@[simp] theorem number_decl_098 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$castArg86") =
      some ⟨"$castArg86", (.int .w8 .unsigned .machine), "$castArg86"⟩ := rfl

@[simp] theorem number_decl_099 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs87") =
      some ⟨"$rhs87", (.int .w64 .signed .machine), "$rhs87"⟩ := rfl

@[simp] theorem number_decl_100 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs88") =
      some ⟨"$assignmentRhs88", (.int .w64 .signed .machine), "$assignmentRhs88"⟩ := rfl

@[simp] theorem number_decl_101 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$compoundPlace89") =
      some ⟨"$compoundPlace89", (.int .w64 .unsigned .size), "$compoundPlace89"⟩ := rfl

@[simp] theorem number_decl_102 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs90") =
      some ⟨"$assignmentRhs90", (.int .w64 .unsigned .size), "$assignmentRhs90"⟩ := rfl

@[simp] theorem number_decl_103 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$negArg91") =
      some ⟨"$negArg91", (.int .w64 .signed .machine), "$negArg91"⟩ := rfl

@[simp] theorem number_decl_104 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs92") =
      some ⟨"$assignmentRhs92", (.int .w64 .signed .machine), "$assignmentRhs92"⟩ := rfl

@[simp] theorem number_decl_105 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs93") =
      some ⟨"$lhs93", (.int .w64 .signed .machine), "$lhs93"⟩ := rfl

@[simp] theorem number_decl_106 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs94") =
      some ⟨"$rhs94", (.int .w64 .signed .machine), "$rhs94"⟩ := rfl

@[simp] theorem number_decl_107 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs95") =
      some ⟨"$lhs95", (.int .w64 .signed .machine), "$lhs95"⟩ := rfl

@[simp] theorem number_decl_108 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs96") =
      some ⟨"$rhs96", (.int .w64 .signed .machine), "$rhs96"⟩ := rfl

@[simp] theorem number_decl_109 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$initializer97") =
      some ⟨"$initializer97", (.int .w64 .signed .machine), "$initializer97"⟩ := rfl

@[simp] theorem number_decl_110 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "order@6244") =
      some ⟨"order@6244", (.int .w64 .signed .machine), "order@6244"⟩ := rfl

@[simp] theorem number_decl_111 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft98") =
      some ⟨"$equalityLeft98", (.int .w64 .signed .machine), "$equalityLeft98"⟩ := rfl

@[simp] theorem number_decl_112 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight99") =
      some ⟨"$equalityRight99", (.int .w64 .signed .machine), "$equalityRight99"⟩ := rfl

@[simp] theorem number_decl_113 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs100") =
      some ⟨"$lhs100", (.int .w64 .signed .machine), "$lhs100"⟩ := rfl

@[simp] theorem number_decl_114 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs101") =
      some ⟨"$rhs101", (.int .w64 .signed .machine), "$rhs101"⟩ := rfl

@[simp] theorem number_decl_115 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft102") =
      some ⟨"$equalityLeft102", (.int .w64 .signed .machine), "$equalityLeft102"⟩ := rfl

@[simp] theorem number_decl_116 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight103") =
      some ⟨"$equalityRight103", (.int .w64 .signed .machine), "$equalityRight103"⟩ := rfl

@[simp] theorem number_decl_117 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitLeft104") =
      some ⟨"$shortCircuitLeft104", .bool, "$shortCircuitLeft104"⟩ := rfl

@[simp] theorem number_decl_118 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$shortCircuitResult105") =
      some ⟨"$shortCircuitResult105", .bool, "$shortCircuitResult105"⟩ := rfl

@[simp] theorem number_decl_119 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs106") =
      some ⟨"$lhs106", (.int .w64 .unsigned .size), "$lhs106"⟩ := rfl

@[simp] theorem number_decl_120 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs107") =
      some ⟨"$rhs107", (.int .w64 .unsigned .size), "$rhs107"⟩ := rfl

@[simp] theorem number_decl_121 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs108") =
      some ⟨"$lhs108", (.int .w64 .unsigned .size), "$lhs108"⟩ := rfl

@[simp] theorem number_decl_122 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs109") =
      some ⟨"$rhs109", (.int .w64 .unsigned .size), "$rhs109"⟩ := rfl

@[simp] theorem number_decl_123 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$callArgument110") =
      some ⟨"$callArgument110", (.int .w64 .unsigned .size), "$callArgument110"⟩ := rfl

@[simp] theorem number_decl_124 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$callResult111") =
      some ⟨"$callResult111", (.int .w8 .unsigned .machine), "$callResult111"⟩ := rfl

@[simp] theorem number_decl_125 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityLeft112") =
      some ⟨"$equalityLeft112", (.int .w8 .unsigned .machine), "$equalityLeft112"⟩ := rfl

@[simp] theorem number_decl_126 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$equalityRight113") =
      some ⟨"$equalityRight113", (.int .w8 .unsigned .machine), "$equalityRight113"⟩ := rfl

@[simp] theorem number_decl_127 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$compoundPlace114") =
      some ⟨"$compoundPlace114", (.int .w64 .unsigned .size), "$compoundPlace114"⟩ := rfl

@[simp] theorem number_decl_128 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$assignmentRhs115") =
      some ⟨"$assignmentRhs115", (.int .w64 .unsigned .size), "$assignmentRhs115"⟩ := rfl

@[simp] theorem number_decl_129 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$lhs116") =
      some ⟨"$lhs116", (.int .w64 .signed .machine), "$lhs116"⟩ := rfl

@[simp] theorem number_decl_130 :
    LaserFragment.fn_938.locals.find? (fun d => d.name == "$rhs117") =
      some ⟨"$rhs117", (.int .w64 .signed .machine), "$rhs117"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.Scanners
