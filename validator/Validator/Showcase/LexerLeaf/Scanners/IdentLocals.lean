import Validator.Showcase.LexerLeaf.Scanners.IdentParts

/-!
[observed] Kernel-checked lookup certificates for the frozen identifier locals.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — share constructor reduction across checked steps.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners

@[simp] theorem ident_decl_000 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "start@811") =
      some ⟨"start@811", (.int .w64 .unsigned .size), "start@811"⟩ := rfl

@[simp] theorem ident_decl_001 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "limit@824") =
      some ⟨"limit@824", (.int .w64 .unsigned .size), "limit@824"⟩ := rfl

@[simp] theorem ident_decl_002 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$initializer0") =
      some ⟨"$initializer0", (.int .w64 .unsigned .size), "$initializer0"⟩ := rfl

@[simp] theorem ident_decl_003 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "i@857") =
      some ⟨"i@857", (.int .w64 .unsigned .size), "i@857"⟩ := rfl

@[simp] theorem ident_decl_004 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs1") =
      some ⟨"$lhs1", (.int .w64 .unsigned .size), "$lhs1"⟩ := rfl

@[simp] theorem ident_decl_005 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs2") =
      some ⟨"$rhs2", (.int .w64 .unsigned .size), "$rhs2"⟩ := rfl

@[simp] theorem ident_decl_006 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft3") =
      some ⟨"$shortCircuitLeft3", .bool, "$shortCircuitLeft3"⟩ := rfl

@[simp] theorem ident_decl_007 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult4") =
      some ⟨"$shortCircuitResult4", .bool, "$shortCircuitResult4"⟩ := rfl

@[simp] theorem ident_decl_008 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$index5") =
      some ⟨"$index5", (.int .w64 .unsigned .size), "$index5"⟩ := rfl

@[simp] theorem ident_decl_009 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$loadField6") =
      some ⟨"$loadField6", (.int .w8 .unsigned .machine), "$loadField6"⟩ := rfl

@[simp] theorem ident_decl_010 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$eagerPredicateArgument7") =
      some ⟨"$eagerPredicateArgument7", (.int .w8 .unsigned .machine), "$eagerPredicateArgument7"⟩ := rfl

@[simp] theorem ident_decl_011 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$eagerPredicateArgument8") =
      some ⟨"$eagerPredicateArgument8", (.int .w8 .unsigned .machine), "$eagerPredicateArgument8"⟩ := rfl

@[simp] theorem ident_decl_012 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs9") =
      some ⟨"$lhs9", (.int .w8 .unsigned .machine), "$lhs9"⟩ := rfl

@[simp] theorem ident_decl_013 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs10") =
      some ⟨"$rhs10", (.int .w8 .unsigned .machine), "$rhs10"⟩ := rfl

@[simp] theorem ident_decl_014 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft11") =
      some ⟨"$shortCircuitLeft11", .bool, "$shortCircuitLeft11"⟩ := rfl

@[simp] theorem ident_decl_015 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult12") =
      some ⟨"$shortCircuitResult12", .bool, "$shortCircuitResult12"⟩ := rfl

@[simp] theorem ident_decl_016 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs13") =
      some ⟨"$lhs13", (.int .w8 .unsigned .machine), "$lhs13"⟩ := rfl

@[simp] theorem ident_decl_017 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs14") =
      some ⟨"$rhs14", (.int .w8 .unsigned .machine), "$rhs14"⟩ := rfl

@[simp] theorem ident_decl_018 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft15") =
      some ⟨"$shortCircuitLeft15", .bool, "$shortCircuitLeft15"⟩ := rfl

@[simp] theorem ident_decl_019 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult16") =
      some ⟨"$shortCircuitResult16", .bool, "$shortCircuitResult16"⟩ := rfl

@[simp] theorem ident_decl_020 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs17") =
      some ⟨"$lhs17", (.int .w8 .unsigned .machine), "$lhs17"⟩ := rfl

@[simp] theorem ident_decl_021 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs18") =
      some ⟨"$rhs18", (.int .w8 .unsigned .machine), "$rhs18"⟩ := rfl

@[simp] theorem ident_decl_022 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft19") =
      some ⟨"$shortCircuitLeft19", .bool, "$shortCircuitLeft19"⟩ := rfl

@[simp] theorem ident_decl_023 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult20") =
      some ⟨"$shortCircuitResult20", .bool, "$shortCircuitResult20"⟩ := rfl

@[simp] theorem ident_decl_024 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs21") =
      some ⟨"$lhs21", (.int .w8 .unsigned .machine), "$lhs21"⟩ := rfl

@[simp] theorem ident_decl_025 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs22") =
      some ⟨"$rhs22", (.int .w8 .unsigned .machine), "$rhs22"⟩ := rfl

@[simp] theorem ident_decl_026 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft23") =
      some ⟨"$shortCircuitLeft23", .bool, "$shortCircuitLeft23"⟩ := rfl

@[simp] theorem ident_decl_027 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult24") =
      some ⟨"$shortCircuitResult24", .bool, "$shortCircuitResult24"⟩ := rfl

@[simp] theorem ident_decl_028 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$eagerPredicateArgument25") =
      some ⟨"$eagerPredicateArgument25", (.int .w8 .unsigned .machine), "$eagerPredicateArgument25"⟩ := rfl

@[simp] theorem ident_decl_029 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs26") =
      some ⟨"$lhs26", (.int .w8 .unsigned .machine), "$lhs26"⟩ := rfl

@[simp] theorem ident_decl_030 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs27") =
      some ⟨"$rhs27", (.int .w8 .unsigned .machine), "$rhs27"⟩ := rfl

@[simp] theorem ident_decl_031 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft28") =
      some ⟨"$shortCircuitLeft28", .bool, "$shortCircuitLeft28"⟩ := rfl

@[simp] theorem ident_decl_032 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult29") =
      some ⟨"$shortCircuitResult29", .bool, "$shortCircuitResult29"⟩ := rfl

@[simp] theorem ident_decl_033 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs30") =
      some ⟨"$lhs30", (.int .w8 .unsigned .machine), "$lhs30"⟩ := rfl

@[simp] theorem ident_decl_034 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs31") =
      some ⟨"$rhs31", (.int .w8 .unsigned .machine), "$rhs31"⟩ := rfl

@[simp] theorem ident_decl_035 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft32") =
      some ⟨"$shortCircuitLeft32", .bool, "$shortCircuitLeft32"⟩ := rfl

@[simp] theorem ident_decl_036 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult33") =
      some ⟨"$shortCircuitResult33", .bool, "$shortCircuitResult33"⟩ := rfl

@[simp] theorem ident_decl_037 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$equalityLeft34") =
      some ⟨"$equalityLeft34", (.int .w8 .unsigned .machine), "$equalityLeft34"⟩ := rfl

@[simp] theorem ident_decl_038 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$equalityRight35") =
      some ⟨"$equalityRight35", (.int .w8 .unsigned .machine), "$equalityRight35"⟩ := rfl

@[simp] theorem ident_decl_039 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft36") =
      some ⟨"$shortCircuitLeft36", .bool, "$shortCircuitLeft36"⟩ := rfl

@[simp] theorem ident_decl_040 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult37") =
      some ⟨"$shortCircuitResult37", .bool, "$shortCircuitResult37"⟩ := rfl

@[simp] theorem ident_decl_041 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$index38") =
      some ⟨"$index38", (.int .w64 .unsigned .size), "$index38"⟩ := rfl

@[simp] theorem ident_decl_042 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$loadField39") =
      some ⟨"$loadField39", (.int .w8 .unsigned .machine), "$loadField39"⟩ := rfl

@[simp] theorem ident_decl_043 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$equalityLeft40") =
      some ⟨"$equalityLeft40", (.int .w8 .unsigned .machine), "$equalityLeft40"⟩ := rfl

@[simp] theorem ident_decl_044 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$equalityRight41") =
      some ⟨"$equalityRight41", (.int .w8 .unsigned .machine), "$equalityRight41"⟩ := rfl

@[simp] theorem ident_decl_045 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft42") =
      some ⟨"$shortCircuitLeft42", .bool, "$shortCircuitLeft42"⟩ := rfl

@[simp] theorem ident_decl_046 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult43") =
      some ⟨"$shortCircuitResult43", .bool, "$shortCircuitResult43"⟩ := rfl

@[simp] theorem ident_decl_047 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs44") =
      some ⟨"$lhs44", (.int .w64 .unsigned .size), "$lhs44"⟩ := rfl

@[simp] theorem ident_decl_048 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs45") =
      some ⟨"$rhs45", (.int .w64 .unsigned .size), "$rhs45"⟩ := rfl

@[simp] theorem ident_decl_049 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$callArgument46") =
      some ⟨"$callArgument46", (.int .w64 .unsigned .size), "$callArgument46"⟩ := rfl

@[simp] theorem ident_decl_050 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$callResult47") =
      some ⟨"$callResult47", (.int .w8 .unsigned .machine), "$callResult47"⟩ := rfl

@[simp] theorem ident_decl_051 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$eagerPredicateArgument48") =
      some ⟨"$eagerPredicateArgument48", (.int .w8 .unsigned .machine), "$eagerPredicateArgument48"⟩ := rfl

@[simp] theorem ident_decl_052 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs49") =
      some ⟨"$lhs49", (.int .w8 .unsigned .machine), "$lhs49"⟩ := rfl

@[simp] theorem ident_decl_053 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs50") =
      some ⟨"$rhs50", (.int .w8 .unsigned .machine), "$rhs50"⟩ := rfl

@[simp] theorem ident_decl_054 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft51") =
      some ⟨"$shortCircuitLeft51", .bool, "$shortCircuitLeft51"⟩ := rfl

@[simp] theorem ident_decl_055 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult52") =
      some ⟨"$shortCircuitResult52", .bool, "$shortCircuitResult52"⟩ := rfl

@[simp] theorem ident_decl_056 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs53") =
      some ⟨"$lhs53", (.int .w8 .unsigned .machine), "$lhs53"⟩ := rfl

@[simp] theorem ident_decl_057 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs54") =
      some ⟨"$rhs54", (.int .w8 .unsigned .machine), "$rhs54"⟩ := rfl

@[simp] theorem ident_decl_058 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft55") =
      some ⟨"$shortCircuitLeft55", .bool, "$shortCircuitLeft55"⟩ := rfl

@[simp] theorem ident_decl_059 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult56") =
      some ⟨"$shortCircuitResult56", .bool, "$shortCircuitResult56"⟩ := rfl

@[simp] theorem ident_decl_060 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs57") =
      some ⟨"$lhs57", (.int .w8 .unsigned .machine), "$lhs57"⟩ := rfl

@[simp] theorem ident_decl_061 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs58") =
      some ⟨"$rhs58", (.int .w8 .unsigned .machine), "$rhs58"⟩ := rfl

@[simp] theorem ident_decl_062 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitLeft59") =
      some ⟨"$shortCircuitLeft59", .bool, "$shortCircuitLeft59"⟩ := rfl

@[simp] theorem ident_decl_063 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$shortCircuitResult60") =
      some ⟨"$shortCircuitResult60", .bool, "$shortCircuitResult60"⟩ := rfl

@[simp] theorem ident_decl_064 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$lhs61") =
      some ⟨"$lhs61", (.int .w8 .unsigned .machine), "$lhs61"⟩ := rfl

@[simp] theorem ident_decl_065 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$rhs62") =
      some ⟨"$rhs62", (.int .w8 .unsigned .machine), "$rhs62"⟩ := rfl

@[simp] theorem ident_decl_066 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$compoundPlace63") =
      some ⟨"$compoundPlace63", (.int .w64 .unsigned .size), "$compoundPlace63"⟩ := rfl

@[simp] theorem ident_decl_067 :
    LaserFragment.fn_945.locals.find? (fun d => d.name == "$assignmentRhs64") =
      some ⟨"$assignmentRhs64", (.int .w64 .unsigned .size), "$assignmentRhs64"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.Scanners
