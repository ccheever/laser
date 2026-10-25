import Validator.Showcase.LexerLeaf.Scanners.VendorParts

/-!
[observed] Kernel-checked lookups for the frozen vendor locals.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — share local lookup reduction.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

@[simp] theorem vendor_decl_000 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "start@3890") =
      some ⟨"start@3890", (.int .w64 .unsigned .size), "start@3890"⟩ := rfl

@[simp] theorem vendor_decl_001 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "limit@3903") =
      some ⟨"limit@3903", (.int .w64 .unsigned .size), "limit@3903"⟩ := rfl

@[simp] theorem vendor_decl_002 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$initializer0") =
      some ⟨"$initializer0", (.int .w64 .unsigned .size), "$initializer0"⟩ := rfl

@[simp] theorem vendor_decl_003 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "prefix@3936") =
      some ⟨"prefix@3936", (.int .w64 .unsigned .size), "prefix@3936"⟩ := rfl

@[simp] theorem vendor_decl_004 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs1") =
      some ⟨"$lhs1", (.int .w64 .unsigned .size), "$lhs1"⟩ := rfl

@[simp] theorem vendor_decl_005 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs2") =
      some ⟨"$rhs2", (.int .w64 .unsigned .size), "$rhs2"⟩ := rfl

@[simp] theorem vendor_decl_006 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs3") =
      some ⟨"$lhs3", (.int .w64 .unsigned .size), "$lhs3"⟩ := rfl

@[simp] theorem vendor_decl_007 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs4") =
      some ⟨"$rhs4", (.int .w64 .unsigned .size), "$rhs4"⟩ := rfl

@[simp] theorem vendor_decl_008 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft5") =
      some ⟨"$shortCircuitLeft5", .bool, "$shortCircuitLeft5"⟩ := rfl

@[simp] theorem vendor_decl_009 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult6") =
      some ⟨"$shortCircuitResult6", .bool, "$shortCircuitResult6"⟩ := rfl

@[simp] theorem vendor_decl_010 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs7") =
      some ⟨"$lhs7", (.int .w64 .unsigned .size), "$lhs7"⟩ := rfl

@[simp] theorem vendor_decl_011 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs8") =
      some ⟨"$rhs8", (.int .w64 .unsigned .size), "$rhs8"⟩ := rfl

@[simp] theorem vendor_decl_012 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index9") =
      some ⟨"$index9", (.int .w64 .unsigned .size), "$index9"⟩ := rfl

@[simp] theorem vendor_decl_013 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField10") =
      some ⟨"$loadField10", (.int .w8 .unsigned .machine), "$loadField10"⟩ := rfl

@[simp] theorem vendor_decl_014 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft11") =
      some ⟨"$equalityLeft11", (.int .w8 .unsigned .machine), "$equalityLeft11"⟩ := rfl

@[simp] theorem vendor_decl_015 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight12") =
      some ⟨"$equalityRight12", (.int .w8 .unsigned .machine), "$equalityRight12"⟩ := rfl

@[simp] theorem vendor_decl_016 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft13") =
      some ⟨"$shortCircuitLeft13", .bool, "$shortCircuitLeft13"⟩ := rfl

@[simp] theorem vendor_decl_017 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult14") =
      some ⟨"$shortCircuitResult14", .bool, "$shortCircuitResult14"⟩ := rfl

@[simp] theorem vendor_decl_018 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs15") =
      some ⟨"$lhs15", (.int .w64 .unsigned .size), "$lhs15"⟩ := rfl

@[simp] theorem vendor_decl_019 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs16") =
      some ⟨"$rhs16", (.int .w64 .unsigned .size), "$rhs16"⟩ := rfl

@[simp] theorem vendor_decl_020 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index17") =
      some ⟨"$index17", (.int .w64 .unsigned .size), "$index17"⟩ := rfl

@[simp] theorem vendor_decl_021 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField18") =
      some ⟨"$loadField18", (.int .w8 .unsigned .machine), "$loadField18"⟩ := rfl

@[simp] theorem vendor_decl_022 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft19") =
      some ⟨"$equalityLeft19", (.int .w8 .unsigned .machine), "$equalityLeft19"⟩ := rfl

@[simp] theorem vendor_decl_023 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight20") =
      some ⟨"$equalityRight20", (.int .w8 .unsigned .machine), "$equalityRight20"⟩ := rfl

@[simp] theorem vendor_decl_024 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft21") =
      some ⟨"$shortCircuitLeft21", .bool, "$shortCircuitLeft21"⟩ := rfl

@[simp] theorem vendor_decl_025 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult22") =
      some ⟨"$shortCircuitResult22", .bool, "$shortCircuitResult22"⟩ := rfl

@[simp] theorem vendor_decl_026 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs23") =
      some ⟨"$lhs23", (.int .w64 .unsigned .size), "$lhs23"⟩ := rfl

@[simp] theorem vendor_decl_027 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs24") =
      some ⟨"$rhs24", (.int .w64 .unsigned .size), "$rhs24"⟩ := rfl

@[simp] theorem vendor_decl_028 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index25") =
      some ⟨"$index25", (.int .w64 .unsigned .size), "$index25"⟩ := rfl

@[simp] theorem vendor_decl_029 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField26") =
      some ⟨"$loadField26", (.int .w8 .unsigned .machine), "$loadField26"⟩ := rfl

@[simp] theorem vendor_decl_030 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft27") =
      some ⟨"$equalityLeft27", (.int .w8 .unsigned .machine), "$equalityLeft27"⟩ := rfl

@[simp] theorem vendor_decl_031 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight28") =
      some ⟨"$equalityRight28", (.int .w8 .unsigned .machine), "$equalityRight28"⟩ := rfl

@[simp] theorem vendor_decl_032 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft29") =
      some ⟨"$shortCircuitLeft29", .bool, "$shortCircuitLeft29"⟩ := rfl

@[simp] theorem vendor_decl_033 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult30") =
      some ⟨"$shortCircuitResult30", .bool, "$shortCircuitResult30"⟩ := rfl

@[simp] theorem vendor_decl_034 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs31") =
      some ⟨"$lhs31", (.int .w64 .unsigned .size), "$lhs31"⟩ := rfl

@[simp] theorem vendor_decl_035 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs32") =
      some ⟨"$rhs32", (.int .w64 .unsigned .size), "$rhs32"⟩ := rfl

@[simp] theorem vendor_decl_036 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index33") =
      some ⟨"$index33", (.int .w64 .unsigned .size), "$index33"⟩ := rfl

@[simp] theorem vendor_decl_037 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField34") =
      some ⟨"$loadField34", (.int .w8 .unsigned .machine), "$loadField34"⟩ := rfl

@[simp] theorem vendor_decl_038 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft35") =
      some ⟨"$equalityLeft35", (.int .w8 .unsigned .machine), "$equalityLeft35"⟩ := rfl

@[simp] theorem vendor_decl_039 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight36") =
      some ⟨"$equalityRight36", (.int .w8 .unsigned .machine), "$equalityRight36"⟩ := rfl

@[simp] theorem vendor_decl_040 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft37") =
      some ⟨"$shortCircuitLeft37", .bool, "$shortCircuitLeft37"⟩ := rfl

@[simp] theorem vendor_decl_041 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult38") =
      some ⟨"$shortCircuitResult38", .bool, "$shortCircuitResult38"⟩ := rfl

@[simp] theorem vendor_decl_042 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs39") =
      some ⟨"$lhs39", (.int .w64 .unsigned .size), "$lhs39"⟩ := rfl

@[simp] theorem vendor_decl_043 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs40") =
      some ⟨"$rhs40", (.int .w64 .unsigned .size), "$rhs40"⟩ := rfl

@[simp] theorem vendor_decl_044 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index41") =
      some ⟨"$index41", (.int .w64 .unsigned .size), "$index41"⟩ := rfl

@[simp] theorem vendor_decl_045 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField42") =
      some ⟨"$loadField42", (.int .w8 .unsigned .machine), "$loadField42"⟩ := rfl

@[simp] theorem vendor_decl_046 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft43") =
      some ⟨"$equalityLeft43", (.int .w8 .unsigned .machine), "$equalityLeft43"⟩ := rfl

@[simp] theorem vendor_decl_047 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight44") =
      some ⟨"$equalityRight44", (.int .w8 .unsigned .machine), "$equalityRight44"⟩ := rfl

@[simp] theorem vendor_decl_048 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft45") =
      some ⟨"$shortCircuitLeft45", .bool, "$shortCircuitLeft45"⟩ := rfl

@[simp] theorem vendor_decl_049 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult46") =
      some ⟨"$shortCircuitResult46", .bool, "$shortCircuitResult46"⟩ := rfl

@[simp] theorem vendor_decl_050 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs47") =
      some ⟨"$lhs47", (.int .w64 .unsigned .size), "$lhs47"⟩ := rfl

@[simp] theorem vendor_decl_051 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs48") =
      some ⟨"$rhs48", (.int .w64 .unsigned .size), "$rhs48"⟩ := rfl

@[simp] theorem vendor_decl_052 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index49") =
      some ⟨"$index49", (.int .w64 .unsigned .size), "$index49"⟩ := rfl

@[simp] theorem vendor_decl_053 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField50") =
      some ⟨"$loadField50", (.int .w8 .unsigned .machine), "$loadField50"⟩ := rfl

@[simp] theorem vendor_decl_054 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft51") =
      some ⟨"$equalityLeft51", (.int .w8 .unsigned .machine), "$equalityLeft51"⟩ := rfl

@[simp] theorem vendor_decl_055 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight52") =
      some ⟨"$equalityRight52", (.int .w8 .unsigned .machine), "$equalityRight52"⟩ := rfl

@[simp] theorem vendor_decl_056 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft53") =
      some ⟨"$shortCircuitLeft53", .bool, "$shortCircuitLeft53"⟩ := rfl

@[simp] theorem vendor_decl_057 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult54") =
      some ⟨"$shortCircuitResult54", .bool, "$shortCircuitResult54"⟩ := rfl

@[simp] theorem vendor_decl_058 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs55") =
      some ⟨"$lhs55", (.int .w64 .unsigned .size), "$lhs55"⟩ := rfl

@[simp] theorem vendor_decl_059 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs56") =
      some ⟨"$rhs56", (.int .w64 .unsigned .size), "$rhs56"⟩ := rfl

@[simp] theorem vendor_decl_060 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index57") =
      some ⟨"$index57", (.int .w64 .unsigned .size), "$index57"⟩ := rfl

@[simp] theorem vendor_decl_061 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField58") =
      some ⟨"$loadField58", (.int .w8 .unsigned .machine), "$loadField58"⟩ := rfl

@[simp] theorem vendor_decl_062 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft59") =
      some ⟨"$equalityLeft59", (.int .w8 .unsigned .machine), "$equalityLeft59"⟩ := rfl

@[simp] theorem vendor_decl_063 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight60") =
      some ⟨"$equalityRight60", (.int .w8 .unsigned .machine), "$equalityRight60"⟩ := rfl

@[simp] theorem vendor_decl_064 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft61") =
      some ⟨"$shortCircuitLeft61", .bool, "$shortCircuitLeft61"⟩ := rfl

@[simp] theorem vendor_decl_065 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult62") =
      some ⟨"$shortCircuitResult62", .bool, "$shortCircuitResult62"⟩ := rfl

@[simp] theorem vendor_decl_066 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs63") =
      some ⟨"$lhs63", (.int .w64 .unsigned .size), "$lhs63"⟩ := rfl

@[simp] theorem vendor_decl_067 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs64") =
      some ⟨"$rhs64", (.int .w64 .unsigned .size), "$rhs64"⟩ := rfl

@[simp] theorem vendor_decl_068 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index65") =
      some ⟨"$index65", (.int .w64 .unsigned .size), "$index65"⟩ := rfl

@[simp] theorem vendor_decl_069 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField66") =
      some ⟨"$loadField66", (.int .w8 .unsigned .machine), "$loadField66"⟩ := rfl

@[simp] theorem vendor_decl_070 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft67") =
      some ⟨"$equalityLeft67", (.int .w8 .unsigned .machine), "$equalityLeft67"⟩ := rfl

@[simp] theorem vendor_decl_071 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight68") =
      some ⟨"$equalityRight68", (.int .w8 .unsigned .machine), "$equalityRight68"⟩ := rfl

@[simp] theorem vendor_decl_072 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$assignmentRhs69") =
      some ⟨"$assignmentRhs69", (.int .w64 .unsigned .size), "$assignmentRhs69"⟩ := rfl

@[simp] theorem vendor_decl_073 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs70") =
      some ⟨"$lhs70", (.int .w64 .unsigned .size), "$lhs70"⟩ := rfl

@[simp] theorem vendor_decl_074 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs71") =
      some ⟨"$rhs71", (.int .w64 .unsigned .size), "$rhs71"⟩ := rfl

@[simp] theorem vendor_decl_075 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs72") =
      some ⟨"$lhs72", (.int .w64 .unsigned .size), "$lhs72"⟩ := rfl

@[simp] theorem vendor_decl_076 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs73") =
      some ⟨"$rhs73", (.int .w64 .unsigned .size), "$rhs73"⟩ := rfl

@[simp] theorem vendor_decl_077 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft74") =
      some ⟨"$shortCircuitLeft74", .bool, "$shortCircuitLeft74"⟩ := rfl

@[simp] theorem vendor_decl_078 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult75") =
      some ⟨"$shortCircuitResult75", .bool, "$shortCircuitResult75"⟩ := rfl

@[simp] theorem vendor_decl_079 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs76") =
      some ⟨"$lhs76", (.int .w64 .unsigned .size), "$lhs76"⟩ := rfl

@[simp] theorem vendor_decl_080 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs77") =
      some ⟨"$rhs77", (.int .w64 .unsigned .size), "$rhs77"⟩ := rfl

@[simp] theorem vendor_decl_081 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index78") =
      some ⟨"$index78", (.int .w64 .unsigned .size), "$index78"⟩ := rfl

@[simp] theorem vendor_decl_082 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField79") =
      some ⟨"$loadField79", (.int .w8 .unsigned .machine), "$loadField79"⟩ := rfl

@[simp] theorem vendor_decl_083 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft80") =
      some ⟨"$equalityLeft80", (.int .w8 .unsigned .machine), "$equalityLeft80"⟩ := rfl

@[simp] theorem vendor_decl_084 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight81") =
      some ⟨"$equalityRight81", (.int .w8 .unsigned .machine), "$equalityRight81"⟩ := rfl

@[simp] theorem vendor_decl_085 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft82") =
      some ⟨"$shortCircuitLeft82", .bool, "$shortCircuitLeft82"⟩ := rfl

@[simp] theorem vendor_decl_086 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult83") =
      some ⟨"$shortCircuitResult83", .bool, "$shortCircuitResult83"⟩ := rfl

@[simp] theorem vendor_decl_087 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs84") =
      some ⟨"$lhs84", (.int .w64 .unsigned .size), "$lhs84"⟩ := rfl

@[simp] theorem vendor_decl_088 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs85") =
      some ⟨"$rhs85", (.int .w64 .unsigned .size), "$rhs85"⟩ := rfl

@[simp] theorem vendor_decl_089 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index86") =
      some ⟨"$index86", (.int .w64 .unsigned .size), "$index86"⟩ := rfl

@[simp] theorem vendor_decl_090 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField87") =
      some ⟨"$loadField87", (.int .w8 .unsigned .machine), "$loadField87"⟩ := rfl

@[simp] theorem vendor_decl_091 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft88") =
      some ⟨"$equalityLeft88", (.int .w8 .unsigned .machine), "$equalityLeft88"⟩ := rfl

@[simp] theorem vendor_decl_092 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight89") =
      some ⟨"$equalityRight89", (.int .w8 .unsigned .machine), "$equalityRight89"⟩ := rfl

@[simp] theorem vendor_decl_093 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft90") =
      some ⟨"$shortCircuitLeft90", .bool, "$shortCircuitLeft90"⟩ := rfl

@[simp] theorem vendor_decl_094 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult91") =
      some ⟨"$shortCircuitResult91", .bool, "$shortCircuitResult91"⟩ := rfl

@[simp] theorem vendor_decl_095 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs92") =
      some ⟨"$lhs92", (.int .w64 .unsigned .size), "$lhs92"⟩ := rfl

@[simp] theorem vendor_decl_096 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs93") =
      some ⟨"$rhs93", (.int .w64 .unsigned .size), "$rhs93"⟩ := rfl

@[simp] theorem vendor_decl_097 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index94") =
      some ⟨"$index94", (.int .w64 .unsigned .size), "$index94"⟩ := rfl

@[simp] theorem vendor_decl_098 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField95") =
      some ⟨"$loadField95", (.int .w8 .unsigned .machine), "$loadField95"⟩ := rfl

@[simp] theorem vendor_decl_099 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft96") =
      some ⟨"$equalityLeft96", (.int .w8 .unsigned .machine), "$equalityLeft96"⟩ := rfl

@[simp] theorem vendor_decl_100 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight97") =
      some ⟨"$equalityRight97", (.int .w8 .unsigned .machine), "$equalityRight97"⟩ := rfl

@[simp] theorem vendor_decl_101 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft98") =
      some ⟨"$shortCircuitLeft98", .bool, "$shortCircuitLeft98"⟩ := rfl

@[simp] theorem vendor_decl_102 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult99") =
      some ⟨"$shortCircuitResult99", .bool, "$shortCircuitResult99"⟩ := rfl

@[simp] theorem vendor_decl_103 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs100") =
      some ⟨"$lhs100", (.int .w64 .unsigned .size), "$lhs100"⟩ := rfl

@[simp] theorem vendor_decl_104 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs101") =
      some ⟨"$rhs101", (.int .w64 .unsigned .size), "$rhs101"⟩ := rfl

@[simp] theorem vendor_decl_105 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index102") =
      some ⟨"$index102", (.int .w64 .unsigned .size), "$index102"⟩ := rfl

@[simp] theorem vendor_decl_106 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField103") =
      some ⟨"$loadField103", (.int .w8 .unsigned .machine), "$loadField103"⟩ := rfl

@[simp] theorem vendor_decl_107 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft104") =
      some ⟨"$equalityLeft104", (.int .w8 .unsigned .machine), "$equalityLeft104"⟩ := rfl

@[simp] theorem vendor_decl_108 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight105") =
      some ⟨"$equalityRight105", (.int .w8 .unsigned .machine), "$equalityRight105"⟩ := rfl

@[simp] theorem vendor_decl_109 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft106") =
      some ⟨"$shortCircuitLeft106", .bool, "$shortCircuitLeft106"⟩ := rfl

@[simp] theorem vendor_decl_110 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult107") =
      some ⟨"$shortCircuitResult107", .bool, "$shortCircuitResult107"⟩ := rfl

@[simp] theorem vendor_decl_111 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs108") =
      some ⟨"$lhs108", (.int .w64 .unsigned .size), "$lhs108"⟩ := rfl

@[simp] theorem vendor_decl_112 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs109") =
      some ⟨"$rhs109", (.int .w64 .unsigned .size), "$rhs109"⟩ := rfl

@[simp] theorem vendor_decl_113 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index110") =
      some ⟨"$index110", (.int .w64 .unsigned .size), "$index110"⟩ := rfl

@[simp] theorem vendor_decl_114 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField111") =
      some ⟨"$loadField111", (.int .w8 .unsigned .machine), "$loadField111"⟩ := rfl

@[simp] theorem vendor_decl_115 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft112") =
      some ⟨"$equalityLeft112", (.int .w8 .unsigned .machine), "$equalityLeft112"⟩ := rfl

@[simp] theorem vendor_decl_116 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight113") =
      some ⟨"$equalityRight113", (.int .w8 .unsigned .machine), "$equalityRight113"⟩ := rfl

@[simp] theorem vendor_decl_117 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft114") =
      some ⟨"$shortCircuitLeft114", .bool, "$shortCircuitLeft114"⟩ := rfl

@[simp] theorem vendor_decl_118 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult115") =
      some ⟨"$shortCircuitResult115", .bool, "$shortCircuitResult115"⟩ := rfl

@[simp] theorem vendor_decl_119 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs116") =
      some ⟨"$lhs116", (.int .w64 .unsigned .size), "$lhs116"⟩ := rfl

@[simp] theorem vendor_decl_120 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs117") =
      some ⟨"$rhs117", (.int .w64 .unsigned .size), "$rhs117"⟩ := rfl

@[simp] theorem vendor_decl_121 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index118") =
      some ⟨"$index118", (.int .w64 .unsigned .size), "$index118"⟩ := rfl

@[simp] theorem vendor_decl_122 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField119") =
      some ⟨"$loadField119", (.int .w8 .unsigned .machine), "$loadField119"⟩ := rfl

@[simp] theorem vendor_decl_123 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft120") =
      some ⟨"$equalityLeft120", (.int .w8 .unsigned .machine), "$equalityLeft120"⟩ := rfl

@[simp] theorem vendor_decl_124 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight121") =
      some ⟨"$equalityRight121", (.int .w8 .unsigned .machine), "$equalityRight121"⟩ := rfl

@[simp] theorem vendor_decl_125 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft122") =
      some ⟨"$shortCircuitLeft122", .bool, "$shortCircuitLeft122"⟩ := rfl

@[simp] theorem vendor_decl_126 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult123") =
      some ⟨"$shortCircuitResult123", .bool, "$shortCircuitResult123"⟩ := rfl

@[simp] theorem vendor_decl_127 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs124") =
      some ⟨"$lhs124", (.int .w64 .unsigned .size), "$lhs124"⟩ := rfl

@[simp] theorem vendor_decl_128 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs125") =
      some ⟨"$rhs125", (.int .w64 .unsigned .size), "$rhs125"⟩ := rfl

@[simp] theorem vendor_decl_129 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index126") =
      some ⟨"$index126", (.int .w64 .unsigned .size), "$index126"⟩ := rfl

@[simp] theorem vendor_decl_130 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField127") =
      some ⟨"$loadField127", (.int .w8 .unsigned .machine), "$loadField127"⟩ := rfl

@[simp] theorem vendor_decl_131 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft128") =
      some ⟨"$equalityLeft128", (.int .w8 .unsigned .machine), "$equalityLeft128"⟩ := rfl

@[simp] theorem vendor_decl_132 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight129") =
      some ⟨"$equalityRight129", (.int .w8 .unsigned .machine), "$equalityRight129"⟩ := rfl

@[simp] theorem vendor_decl_133 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$assignmentRhs130") =
      some ⟨"$assignmentRhs130", (.int .w64 .unsigned .size), "$assignmentRhs130"⟩ := rfl

@[simp] theorem vendor_decl_134 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs131") =
      some ⟨"$lhs131", (.int .w64 .unsigned .size), "$lhs131"⟩ := rfl

@[simp] theorem vendor_decl_135 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs132") =
      some ⟨"$rhs132", (.int .w64 .unsigned .size), "$rhs132"⟩ := rfl

@[simp] theorem vendor_decl_136 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs133") =
      some ⟨"$lhs133", (.int .w64 .unsigned .size), "$lhs133"⟩ := rfl

@[simp] theorem vendor_decl_137 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs134") =
      some ⟨"$rhs134", (.int .w64 .unsigned .size), "$rhs134"⟩ := rfl

@[simp] theorem vendor_decl_138 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft135") =
      some ⟨"$shortCircuitLeft135", .bool, "$shortCircuitLeft135"⟩ := rfl

@[simp] theorem vendor_decl_139 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult136") =
      some ⟨"$shortCircuitResult136", .bool, "$shortCircuitResult136"⟩ := rfl

@[simp] theorem vendor_decl_140 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs137") =
      some ⟨"$lhs137", (.int .w64 .unsigned .size), "$lhs137"⟩ := rfl

@[simp] theorem vendor_decl_141 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs138") =
      some ⟨"$rhs138", (.int .w64 .unsigned .size), "$rhs138"⟩ := rfl

@[simp] theorem vendor_decl_142 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index139") =
      some ⟨"$index139", (.int .w64 .unsigned .size), "$index139"⟩ := rfl

@[simp] theorem vendor_decl_143 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField140") =
      some ⟨"$loadField140", (.int .w8 .unsigned .machine), "$loadField140"⟩ := rfl

@[simp] theorem vendor_decl_144 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft141") =
      some ⟨"$equalityLeft141", (.int .w8 .unsigned .machine), "$equalityLeft141"⟩ := rfl

@[simp] theorem vendor_decl_145 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight142") =
      some ⟨"$equalityRight142", (.int .w8 .unsigned .machine), "$equalityRight142"⟩ := rfl

@[simp] theorem vendor_decl_146 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft143") =
      some ⟨"$shortCircuitLeft143", .bool, "$shortCircuitLeft143"⟩ := rfl

@[simp] theorem vendor_decl_147 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult144") =
      some ⟨"$shortCircuitResult144", .bool, "$shortCircuitResult144"⟩ := rfl

@[simp] theorem vendor_decl_148 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs145") =
      some ⟨"$lhs145", (.int .w64 .unsigned .size), "$lhs145"⟩ := rfl

@[simp] theorem vendor_decl_149 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs146") =
      some ⟨"$rhs146", (.int .w64 .unsigned .size), "$rhs146"⟩ := rfl

@[simp] theorem vendor_decl_150 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index147") =
      some ⟨"$index147", (.int .w64 .unsigned .size), "$index147"⟩ := rfl

@[simp] theorem vendor_decl_151 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField148") =
      some ⟨"$loadField148", (.int .w8 .unsigned .machine), "$loadField148"⟩ := rfl

@[simp] theorem vendor_decl_152 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft149") =
      some ⟨"$equalityLeft149", (.int .w8 .unsigned .machine), "$equalityLeft149"⟩ := rfl

@[simp] theorem vendor_decl_153 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight150") =
      some ⟨"$equalityRight150", (.int .w8 .unsigned .machine), "$equalityRight150"⟩ := rfl

@[simp] theorem vendor_decl_154 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft151") =
      some ⟨"$shortCircuitLeft151", .bool, "$shortCircuitLeft151"⟩ := rfl

@[simp] theorem vendor_decl_155 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult152") =
      some ⟨"$shortCircuitResult152", .bool, "$shortCircuitResult152"⟩ := rfl

@[simp] theorem vendor_decl_156 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs153") =
      some ⟨"$lhs153", (.int .w64 .unsigned .size), "$lhs153"⟩ := rfl

@[simp] theorem vendor_decl_157 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs154") =
      some ⟨"$rhs154", (.int .w64 .unsigned .size), "$rhs154"⟩ := rfl

@[simp] theorem vendor_decl_158 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index155") =
      some ⟨"$index155", (.int .w64 .unsigned .size), "$index155"⟩ := rfl

@[simp] theorem vendor_decl_159 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField156") =
      some ⟨"$loadField156", (.int .w8 .unsigned .machine), "$loadField156"⟩ := rfl

@[simp] theorem vendor_decl_160 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft157") =
      some ⟨"$equalityLeft157", (.int .w8 .unsigned .machine), "$equalityLeft157"⟩ := rfl

@[simp] theorem vendor_decl_161 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight158") =
      some ⟨"$equalityRight158", (.int .w8 .unsigned .machine), "$equalityRight158"⟩ := rfl

@[simp] theorem vendor_decl_162 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft159") =
      some ⟨"$shortCircuitLeft159", .bool, "$shortCircuitLeft159"⟩ := rfl

@[simp] theorem vendor_decl_163 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult160") =
      some ⟨"$shortCircuitResult160", .bool, "$shortCircuitResult160"⟩ := rfl

@[simp] theorem vendor_decl_164 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs161") =
      some ⟨"$lhs161", (.int .w64 .unsigned .size), "$lhs161"⟩ := rfl

@[simp] theorem vendor_decl_165 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs162") =
      some ⟨"$rhs162", (.int .w64 .unsigned .size), "$rhs162"⟩ := rfl

@[simp] theorem vendor_decl_166 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index163") =
      some ⟨"$index163", (.int .w64 .unsigned .size), "$index163"⟩ := rfl

@[simp] theorem vendor_decl_167 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField164") =
      some ⟨"$loadField164", (.int .w8 .unsigned .machine), "$loadField164"⟩ := rfl

@[simp] theorem vendor_decl_168 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft165") =
      some ⟨"$equalityLeft165", (.int .w8 .unsigned .machine), "$equalityLeft165"⟩ := rfl

@[simp] theorem vendor_decl_169 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight166") =
      some ⟨"$equalityRight166", (.int .w8 .unsigned .machine), "$equalityRight166"⟩ := rfl

@[simp] theorem vendor_decl_170 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft167") =
      some ⟨"$shortCircuitLeft167", .bool, "$shortCircuitLeft167"⟩ := rfl

@[simp] theorem vendor_decl_171 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult168") =
      some ⟨"$shortCircuitResult168", .bool, "$shortCircuitResult168"⟩ := rfl

@[simp] theorem vendor_decl_172 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs169") =
      some ⟨"$lhs169", (.int .w64 .unsigned .size), "$lhs169"⟩ := rfl

@[simp] theorem vendor_decl_173 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs170") =
      some ⟨"$rhs170", (.int .w64 .unsigned .size), "$rhs170"⟩ := rfl

@[simp] theorem vendor_decl_174 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index171") =
      some ⟨"$index171", (.int .w64 .unsigned .size), "$index171"⟩ := rfl

@[simp] theorem vendor_decl_175 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField172") =
      some ⟨"$loadField172", (.int .w8 .unsigned .machine), "$loadField172"⟩ := rfl

@[simp] theorem vendor_decl_176 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft173") =
      some ⟨"$equalityLeft173", (.int .w8 .unsigned .machine), "$equalityLeft173"⟩ := rfl

@[simp] theorem vendor_decl_177 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight174") =
      some ⟨"$equalityRight174", (.int .w8 .unsigned .machine), "$equalityRight174"⟩ := rfl

@[simp] theorem vendor_decl_178 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft175") =
      some ⟨"$shortCircuitLeft175", .bool, "$shortCircuitLeft175"⟩ := rfl

@[simp] theorem vendor_decl_179 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult176") =
      some ⟨"$shortCircuitResult176", .bool, "$shortCircuitResult176"⟩ := rfl

@[simp] theorem vendor_decl_180 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs177") =
      some ⟨"$lhs177", (.int .w64 .unsigned .size), "$lhs177"⟩ := rfl

@[simp] theorem vendor_decl_181 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs178") =
      some ⟨"$rhs178", (.int .w64 .unsigned .size), "$rhs178"⟩ := rfl

@[simp] theorem vendor_decl_182 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index179") =
      some ⟨"$index179", (.int .w64 .unsigned .size), "$index179"⟩ := rfl

@[simp] theorem vendor_decl_183 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField180") =
      some ⟨"$loadField180", (.int .w8 .unsigned .machine), "$loadField180"⟩ := rfl

@[simp] theorem vendor_decl_184 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft181") =
      some ⟨"$equalityLeft181", (.int .w8 .unsigned .machine), "$equalityLeft181"⟩ := rfl

@[simp] theorem vendor_decl_185 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight182") =
      some ⟨"$equalityRight182", (.int .w8 .unsigned .machine), "$equalityRight182"⟩ := rfl

@[simp] theorem vendor_decl_186 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft183") =
      some ⟨"$shortCircuitLeft183", .bool, "$shortCircuitLeft183"⟩ := rfl

@[simp] theorem vendor_decl_187 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult184") =
      some ⟨"$shortCircuitResult184", .bool, "$shortCircuitResult184"⟩ := rfl

@[simp] theorem vendor_decl_188 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs185") =
      some ⟨"$lhs185", (.int .w64 .unsigned .size), "$lhs185"⟩ := rfl

@[simp] theorem vendor_decl_189 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs186") =
      some ⟨"$rhs186", (.int .w64 .unsigned .size), "$rhs186"⟩ := rfl

@[simp] theorem vendor_decl_190 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index187") =
      some ⟨"$index187", (.int .w64 .unsigned .size), "$index187"⟩ := rfl

@[simp] theorem vendor_decl_191 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField188") =
      some ⟨"$loadField188", (.int .w8 .unsigned .machine), "$loadField188"⟩ := rfl

@[simp] theorem vendor_decl_192 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft189") =
      some ⟨"$equalityLeft189", (.int .w8 .unsigned .machine), "$equalityLeft189"⟩ := rfl

@[simp] theorem vendor_decl_193 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight190") =
      some ⟨"$equalityRight190", (.int .w8 .unsigned .machine), "$equalityRight190"⟩ := rfl

@[simp] theorem vendor_decl_194 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$assignmentRhs191") =
      some ⟨"$assignmentRhs191", (.int .w64 .unsigned .size), "$assignmentRhs191"⟩ := rfl

@[simp] theorem vendor_decl_195 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft192") =
      some ⟨"$equalityLeft192", (.int .w64 .unsigned .size), "$equalityLeft192"⟩ := rfl

@[simp] theorem vendor_decl_196 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight193") =
      some ⟨"$equalityRight193", (.int .w64 .unsigned .size), "$equalityRight193"⟩ := rfl

@[simp] theorem vendor_decl_197 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft194") =
      some ⟨"$shortCircuitLeft194", .bool, "$shortCircuitLeft194"⟩ := rfl

@[simp] theorem vendor_decl_198 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult195") =
      some ⟨"$shortCircuitResult195", .bool, "$shortCircuitResult195"⟩ := rfl

@[simp] theorem vendor_decl_199 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs196") =
      some ⟨"$lhs196", (.int .w64 .unsigned .size), "$lhs196"⟩ := rfl

@[simp] theorem vendor_decl_200 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs197") =
      some ⟨"$rhs197", (.int .w64 .unsigned .size), "$rhs197"⟩ := rfl

@[simp] theorem vendor_decl_201 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$callArgument198") =
      some ⟨"$callArgument198", (.int .w64 .unsigned .size), "$callArgument198"⟩ := rfl

@[simp] theorem vendor_decl_202 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$callResult199") =
      some ⟨"$callResult199", (.int .w8 .unsigned .machine), "$callResult199"⟩ := rfl

@[simp] theorem vendor_decl_203 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$eagerPredicateArgument200") =
      some ⟨"$eagerPredicateArgument200", (.int .w8 .unsigned .machine), "$eagerPredicateArgument200"⟩ := rfl

@[simp] theorem vendor_decl_204 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs201") =
      some ⟨"$lhs201", (.int .w8 .unsigned .machine), "$lhs201"⟩ := rfl

@[simp] theorem vendor_decl_205 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs202") =
      some ⟨"$rhs202", (.int .w8 .unsigned .machine), "$rhs202"⟩ := rfl

@[simp] theorem vendor_decl_206 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft203") =
      some ⟨"$shortCircuitLeft203", .bool, "$shortCircuitLeft203"⟩ := rfl

@[simp] theorem vendor_decl_207 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult204") =
      some ⟨"$shortCircuitResult204", .bool, "$shortCircuitResult204"⟩ := rfl

@[simp] theorem vendor_decl_208 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs205") =
      some ⟨"$lhs205", (.int .w8 .unsigned .machine), "$lhs205"⟩ := rfl

@[simp] theorem vendor_decl_209 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs206") =
      some ⟨"$rhs206", (.int .w8 .unsigned .machine), "$rhs206"⟩ := rfl

@[simp] theorem vendor_decl_210 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft207") =
      some ⟨"$shortCircuitLeft207", .bool, "$shortCircuitLeft207"⟩ := rfl

@[simp] theorem vendor_decl_211 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult208") =
      some ⟨"$shortCircuitResult208", .bool, "$shortCircuitResult208"⟩ := rfl

@[simp] theorem vendor_decl_212 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs209") =
      some ⟨"$lhs209", (.int .w8 .unsigned .machine), "$lhs209"⟩ := rfl

@[simp] theorem vendor_decl_213 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs210") =
      some ⟨"$rhs210", (.int .w8 .unsigned .machine), "$rhs210"⟩ := rfl

@[simp] theorem vendor_decl_214 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft211") =
      some ⟨"$shortCircuitLeft211", .bool, "$shortCircuitLeft211"⟩ := rfl

@[simp] theorem vendor_decl_215 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult212") =
      some ⟨"$shortCircuitResult212", .bool, "$shortCircuitResult212"⟩ := rfl

@[simp] theorem vendor_decl_216 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs213") =
      some ⟨"$lhs213", (.int .w8 .unsigned .machine), "$lhs213"⟩ := rfl

@[simp] theorem vendor_decl_217 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs214") =
      some ⟨"$rhs214", (.int .w8 .unsigned .machine), "$rhs214"⟩ := rfl

@[simp] theorem vendor_decl_218 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs215") =
      some ⟨"$lhs215", (.int .w64 .unsigned .size), "$lhs215"⟩ := rfl

@[simp] theorem vendor_decl_219 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs216") =
      some ⟨"$rhs216", (.int .w64 .unsigned .size), "$rhs216"⟩ := rfl

@[simp] theorem vendor_decl_220 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$callArgument217") =
      some ⟨"$callArgument217", (.int .w64 .unsigned .size), "$callArgument217"⟩ := rfl

@[simp] theorem vendor_decl_221 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$callArgument218") =
      some ⟨"$callArgument218", (.int .w64 .unsigned .size), "$callArgument218"⟩ := rfl

@[simp] theorem vendor_decl_222 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$callResult219") =
      some ⟨"$callResult219", (.int .w64 .unsigned .size), "$callResult219"⟩ := rfl

@[simp] theorem vendor_decl_223 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$initializer220") =
      some ⟨"$initializer220", (.int .w64 .unsigned .size), "$initializer220"⟩ := rfl

@[simp] theorem vendor_decl_224 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "end@4661") =
      some ⟨"end@4661", (.int .w64 .unsigned .size), "end@4661"⟩ := rfl

@[simp] theorem vendor_decl_225 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$initializer221") =
      some ⟨"$initializer221", (.int .w64 .unsigned .size), "$initializer221"⟩ := rfl

@[simp] theorem vendor_decl_226 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "j@4713") =
      some ⟨"j@4713", (.int .w64 .unsigned .size), "j@4713"⟩ := rfl

@[simp] theorem vendor_decl_227 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs222") =
      some ⟨"$lhs222", (.int .w64 .unsigned .size), "$lhs222"⟩ := rfl

@[simp] theorem vendor_decl_228 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs223") =
      some ⟨"$rhs223", (.int .w64 .unsigned .size), "$rhs223"⟩ := rfl

@[simp] theorem vendor_decl_229 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft224") =
      some ⟨"$shortCircuitLeft224", .bool, "$shortCircuitLeft224"⟩ := rfl

@[simp] theorem vendor_decl_230 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult225") =
      some ⟨"$shortCircuitResult225", .bool, "$shortCircuitResult225"⟩ := rfl

@[simp] theorem vendor_decl_231 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index226") =
      some ⟨"$index226", (.int .w64 .unsigned .size), "$index226"⟩ := rfl

@[simp] theorem vendor_decl_232 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField227") =
      some ⟨"$loadField227", (.int .w8 .unsigned .machine), "$loadField227"⟩ := rfl

@[simp] theorem vendor_decl_233 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$eagerPredicateArgument228") =
      some ⟨"$eagerPredicateArgument228", (.int .w8 .unsigned .machine), "$eagerPredicateArgument228"⟩ := rfl

@[simp] theorem vendor_decl_234 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft229") =
      some ⟨"$equalityLeft229", (.int .w8 .unsigned .machine), "$equalityLeft229"⟩ := rfl

@[simp] theorem vendor_decl_235 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight230") =
      some ⟨"$equalityRight230", (.int .w8 .unsigned .machine), "$equalityRight230"⟩ := rfl

@[simp] theorem vendor_decl_236 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft231") =
      some ⟨"$shortCircuitLeft231", .bool, "$shortCircuitLeft231"⟩ := rfl

@[simp] theorem vendor_decl_237 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult232") =
      some ⟨"$shortCircuitResult232", .bool, "$shortCircuitResult232"⟩ := rfl

@[simp] theorem vendor_decl_238 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft233") =
      some ⟨"$equalityLeft233", (.int .w8 .unsigned .machine), "$equalityLeft233"⟩ := rfl

@[simp] theorem vendor_decl_239 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight234") =
      some ⟨"$equalityRight234", (.int .w8 .unsigned .machine), "$equalityRight234"⟩ := rfl

@[simp] theorem vendor_decl_240 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$compoundPlace235") =
      some ⟨"$compoundPlace235", (.int .w64 .unsigned .size), "$compoundPlace235"⟩ := rfl

@[simp] theorem vendor_decl_241 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$assignmentRhs236") =
      some ⟨"$assignmentRhs236", (.int .w64 .unsigned .size), "$assignmentRhs236"⟩ := rfl

@[simp] theorem vendor_decl_242 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$ifResult237") =
      some ⟨"$ifResult237", (.int .w64 .unsigned .size), "$ifResult237"⟩ := rfl

@[simp] theorem vendor_decl_243 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs238") =
      some ⟨"$lhs238", (.int .w64 .unsigned .size), "$lhs238"⟩ := rfl

@[simp] theorem vendor_decl_244 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs239") =
      some ⟨"$rhs239", (.int .w64 .unsigned .size), "$rhs239"⟩ := rfl

@[simp] theorem vendor_decl_245 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft240") =
      some ⟨"$shortCircuitLeft240", .bool, "$shortCircuitLeft240"⟩ := rfl

@[simp] theorem vendor_decl_246 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult241") =
      some ⟨"$shortCircuitResult241", .bool, "$shortCircuitResult241"⟩ := rfl

@[simp] theorem vendor_decl_247 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$index242") =
      some ⟨"$index242", (.int .w64 .unsigned .size), "$index242"⟩ := rfl

@[simp] theorem vendor_decl_248 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$loadField243") =
      some ⟨"$loadField243", (.int .w8 .unsigned .machine), "$loadField243"⟩ := rfl

@[simp] theorem vendor_decl_249 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft244") =
      some ⟨"$equalityLeft244", (.int .w8 .unsigned .machine), "$equalityLeft244"⟩ := rfl

@[simp] theorem vendor_decl_250 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight245") =
      some ⟨"$equalityRight245", (.int .w8 .unsigned .machine), "$equalityRight245"⟩ := rfl

@[simp] theorem vendor_decl_251 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitLeft246") =
      some ⟨"$shortCircuitLeft246", .bool, "$shortCircuitLeft246"⟩ := rfl

@[simp] theorem vendor_decl_252 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$shortCircuitResult247") =
      some ⟨"$shortCircuitResult247", .bool, "$shortCircuitResult247"⟩ := rfl

@[simp] theorem vendor_decl_253 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$lhs248") =
      some ⟨"$lhs248", (.int .w64 .unsigned .size), "$lhs248"⟩ := rfl

@[simp] theorem vendor_decl_254 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$rhs249") =
      some ⟨"$rhs249", (.int .w64 .unsigned .size), "$rhs249"⟩ := rfl

@[simp] theorem vendor_decl_255 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$callArgument250") =
      some ⟨"$callArgument250", (.int .w64 .unsigned .size), "$callArgument250"⟩ := rfl

@[simp] theorem vendor_decl_256 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$callResult251") =
      some ⟨"$callResult251", (.int .w8 .unsigned .machine), "$callResult251"⟩ := rfl

@[simp] theorem vendor_decl_257 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityLeft252") =
      some ⟨"$equalityLeft252", (.int .w8 .unsigned .machine), "$equalityLeft252"⟩ := rfl

@[simp] theorem vendor_decl_258 :
    LaserFragment.fn_949.locals.find? (fun d => d.name == "$equalityRight253") =
      some ⟨"$equalityRight253", (.int .w8 .unsigned .machine), "$equalityRight253"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.Scanners
