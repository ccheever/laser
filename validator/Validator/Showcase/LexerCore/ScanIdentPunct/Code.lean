import Validator.Showcase.LexerCore.ScanIdentPunct.Local
import Validator.Showcase.LexerCore.CaptureBegin
import Validator.Showcase.LexerCore.ColumnChecked
import Validator.Showcase.LexerCore.CommentBranch
import Validator.Showcase.LexerCore.ScanEndpointSites
import Validator.Showcase.LexerCore.ScanPunctSite

/-!
[observed] Named checkpoints and declaration equalities select the frozen route.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact scalar-routing constructor certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384

-- The next scalar subtree after the already-proved source load.
def frontRight : Stmt := .seq (.seq whitespaceBranchCode afterWhite) captureBegin

theorem front_right_shape : front = .seq readPrefixCode frontRight := rfl

def Has (env : Env) (xs : Env) : Prop := ∀ nv ∈ xs, Symbolic.read env nv.1 = .ok nv.2

@[simp] theorem decl_0 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "s@1319.depth")) =
    some ⟨"s@1319.depth",(.int .w64 .unsigned .size),"s@1319"⟩ := rfl
@[simp] theorem decl_1 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "bad_col@1360")) =
    some ⟨"bad_col@1360",(.int .w32 .unsigned .machine),"bad_col@1360"⟩ := rfl
@[simp] theorem decl_2 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$initializer0")) =
    some ⟨"$initializer0",(.int .w64 .unsigned .size),"$initializer0"⟩ := rfl
@[simp] theorem decl_3 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "i@1393")) =
    some ⟨"i@1393",(.int .w64 .unsigned .size),"i@1393"⟩ := rfl
@[simp] theorem decl_4 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs1")) =
    some ⟨"$lhs1",(.int .w64 .unsigned .size),"$lhs1"⟩ := rfl
@[simp] theorem decl_5 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs2")) =
    some ⟨"$rhs2",(.int .w64 .unsigned .size),"$rhs2"⟩ := rfl
@[simp] theorem decl_6 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$index3")) =
    some ⟨"$index3",(.int .w64 .unsigned .size),"$index3"⟩ := rfl
@[simp] theorem decl_7 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$loadField4")) =
    some ⟨"$loadField4",(.int .w8 .unsigned .machine),"$loadField4"⟩ := rfl
@[simp] theorem decl_8 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$initializer5")) =
    some ⟨"$initializer5",(.int .w8 .unsigned .machine),"$initializer5"⟩ := rfl
@[simp] theorem decl_9 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$eagerPredicateArgument6")) =
    some ⟨"$eagerPredicateArgument6",(.int .w8 .unsigned .machine),"$eagerPredicateArgument6"⟩ := rfl
@[simp] theorem decl_10 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft7")) =
    some ⟨"$equalityLeft7",(.int .w8 .unsigned .machine),"$equalityLeft7"⟩ := rfl
@[simp] theorem decl_11 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight8")) =
    some ⟨"$equalityRight8",(.int .w8 .unsigned .machine),"$equalityRight8"⟩ := rfl
@[simp] theorem decl_12 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft9")) =
    some ⟨"$shortCircuitLeft9",.bool,"$shortCircuitLeft9"⟩ := rfl
@[simp] theorem decl_13 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult10")) =
    some ⟨"$shortCircuitResult10",.bool,"$shortCircuitResult10"⟩ := rfl
@[simp] theorem decl_14 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft11")) =
    some ⟨"$equalityLeft11",(.int .w8 .unsigned .machine),"$equalityLeft11"⟩ := rfl
@[simp] theorem decl_15 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight12")) =
    some ⟨"$equalityRight12",(.int .w8 .unsigned .machine),"$equalityRight12"⟩ := rfl
@[simp] theorem decl_16 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$compoundPlace13")) =
    some ⟨"$compoundPlace13",(.int .w64 .unsigned .size),"$compoundPlace13"⟩ := rfl
@[simp] theorem decl_17 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs14")) =
    some ⟨"$assignmentRhs14",(.int .w64 .unsigned .size),"$assignmentRhs14"⟩ := rfl
@[simp] theorem decl_18 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft15")) =
    some ⟨"$equalityLeft15",(.int .w8 .unsigned .machine),"$equalityLeft15"⟩ := rfl
@[simp] theorem decl_19 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight16")) =
    some ⟨"$equalityRight16",(.int .w8 .unsigned .machine),"$equalityRight16"⟩ := rfl
@[simp] theorem decl_20 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft17")) =
    some ⟨"$shortCircuitLeft17",.bool,"$shortCircuitLeft17"⟩ := rfl
@[simp] theorem decl_21 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult18")) =
    some ⟨"$shortCircuitResult18",.bool,"$shortCircuitResult18"⟩ := rfl
@[simp] theorem decl_22 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs19")) =
    some ⟨"$lhs19",(.int .w64 .unsigned .size),"$lhs19"⟩ := rfl
@[simp] theorem decl_23 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs20")) =
    some ⟨"$rhs20",(.int .w64 .unsigned .size),"$rhs20"⟩ := rfl
@[simp] theorem decl_24 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument21")) =
    some ⟨"$callArgument21",(.int .w64 .unsigned .size),"$callArgument21"⟩ := rfl
@[simp] theorem decl_25 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callResult22")) =
    some ⟨"$callResult22",(.int .w8 .unsigned .machine),"$callResult22"⟩ := rfl
@[simp] theorem decl_26 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft23")) =
    some ⟨"$equalityLeft23",(.int .w8 .unsigned .machine),"$equalityLeft23"⟩ := rfl
@[simp] theorem decl_27 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight24")) =
    some ⟨"$equalityRight24",(.int .w8 .unsigned .machine),"$equalityRight24"⟩ := rfl
@[simp] theorem decl_28 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$initializer25")) =
    some ⟨"$initializer25",(.int .w64 .unsigned .size),"$initializer25"⟩ := rfl
@[simp] theorem decl_29 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "begin@1610")) =
    some ⟨"begin@1610",(.int .w64 .unsigned .size),"begin@1610"⟩ := rfl
@[simp] theorem decl_30 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs26")) =
    some ⟨"$lhs26",(.int .w64 .unsigned .size),"$lhs26"⟩ := rfl
@[simp] theorem decl_31 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs27")) =
    some ⟨"$rhs27",(.int .w64 .unsigned .size),"$rhs27"⟩ := rfl
@[simp] theorem decl_32 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs28")) =
    some ⟨"$lhs28",(.int .w64 .unsigned .size),"$lhs28"⟩ := rfl
@[simp] theorem decl_33 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs29")) =
    some ⟨"$rhs29",(.int .w64 .unsigned .size),"$rhs29"⟩ := rfl
@[simp] theorem decl_34 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$conversionArg30")) =
    some ⟨"$conversionArg30",(.int .w64 .unsigned .size),"$conversionArg30"⟩ := rfl
@[simp] theorem decl_35 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$optionPayload31")) =
    some ⟨"$optionPayload31",(.int .w32 .unsigned .machine),"$optionPayload31"⟩ := rfl
@[simp] theorem decl_36 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$receiver32")) =
    some ⟨"$receiver32",.bool,"$receiver32"⟩ := rfl
@[simp] theorem decl_37 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$receiver33")) =
    some ⟨"$receiver33",(.int .w32 .unsigned .machine),"$receiver33"⟩ := rfl
@[simp] theorem decl_38 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs34")) =
    some ⟨"$assignmentRhs34",(.int .w32 .unsigned .machine),"$assignmentRhs34"⟩ := rfl
@[simp] theorem decl_39 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$ifResult35")) =
    some ⟨"$ifResult35",(.int .w64 .unsigned .size),"$ifResult35"⟩ := rfl
@[simp] theorem decl_40 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft36")) =
    some ⟨"$equalityLeft36",(.int .w8 .unsigned .machine),"$equalityLeft36"⟩ := rfl
@[simp] theorem decl_41 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight37")) =
    some ⟨"$equalityRight37",(.int .w8 .unsigned .machine),"$equalityRight37"⟩ := rfl
@[simp] theorem decl_42 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument38")) =
    some ⟨"$callArgument38",(.int .w64 .unsigned .size),"$callArgument38"⟩ := rfl
@[simp] theorem decl_43 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument39")) =
    some ⟨"$callArgument39",(.int .w64 .unsigned .size),"$callArgument39"⟩ := rfl
@[simp] theorem decl_44 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callResult40")) =
    some ⟨"$callResult40",(.int .w64 .unsigned .size),"$callResult40"⟩ := rfl
@[simp] theorem decl_45 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$initializer41")) =
    some ⟨"$initializer41",(.int .w64 .unsigned .size),"$initializer41"⟩ := rfl
@[simp] theorem decl_46 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "vendor@1684")) =
    some ⟨"vendor@1684",(.int .w64 .unsigned .size),"vendor@1684"⟩ := rfl
@[simp] theorem decl_47 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$initializer42")) =
    some ⟨"$initializer42",(.int .w32 .unsigned .machine),"$initializer42"⟩ := rfl
@[simp] theorem decl_48 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "kind@1773")) =
    some ⟨"kind@1773",(.int .w32 .unsigned .machine),"kind@1773"⟩ := rfl
@[simp] theorem decl_49 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$eagerPredicateArgument43")) =
    some ⟨"$eagerPredicateArgument43",(.int .w8 .unsigned .machine),"$eagerPredicateArgument43"⟩ := rfl
@[simp] theorem decl_50 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs44")) =
    some ⟨"$lhs44",(.int .w8 .unsigned .machine),"$lhs44"⟩ := rfl
@[simp] theorem decl_51 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs45")) =
    some ⟨"$rhs45",(.int .w8 .unsigned .machine),"$rhs45"⟩ := rfl
@[simp] theorem decl_52 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft46")) =
    some ⟨"$shortCircuitLeft46",.bool,"$shortCircuitLeft46"⟩ := rfl
@[simp] theorem decl_53 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult47")) =
    some ⟨"$shortCircuitResult47",.bool,"$shortCircuitResult47"⟩ := rfl
@[simp] theorem decl_54 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs48")) =
    some ⟨"$lhs48",(.int .w8 .unsigned .machine),"$lhs48"⟩ := rfl
@[simp] theorem decl_55 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs49")) =
    some ⟨"$rhs49",(.int .w8 .unsigned .machine),"$rhs49"⟩ := rfl
@[simp] theorem decl_56 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft50")) =
    some ⟨"$shortCircuitLeft50",.bool,"$shortCircuitLeft50"⟩ := rfl
@[simp] theorem decl_57 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult51")) =
    some ⟨"$shortCircuitResult51",.bool,"$shortCircuitResult51"⟩ := rfl
@[simp] theorem decl_58 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs52")) =
    some ⟨"$lhs52",(.int .w8 .unsigned .machine),"$lhs52"⟩ := rfl
@[simp] theorem decl_59 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs53")) =
    some ⟨"$rhs53",(.int .w8 .unsigned .machine),"$rhs53"⟩ := rfl
@[simp] theorem decl_60 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft54")) =
    some ⟨"$shortCircuitLeft54",.bool,"$shortCircuitLeft54"⟩ := rfl
@[simp] theorem decl_61 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult55")) =
    some ⟨"$shortCircuitResult55",.bool,"$shortCircuitResult55"⟩ := rfl
@[simp] theorem decl_62 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs56")) =
    some ⟨"$lhs56",(.int .w8 .unsigned .machine),"$lhs56"⟩ := rfl
@[simp] theorem decl_63 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs57")) =
    some ⟨"$rhs57",(.int .w8 .unsigned .machine),"$rhs57"⟩ := rfl
@[simp] theorem decl_64 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft58")) =
    some ⟨"$shortCircuitLeft58",.bool,"$shortCircuitLeft58"⟩ := rfl
@[simp] theorem decl_65 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult59")) =
    some ⟨"$shortCircuitResult59",.bool,"$shortCircuitResult59"⟩ := rfl
@[simp] theorem decl_66 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft60")) =
    some ⟨"$equalityLeft60",(.int .w8 .unsigned .machine),"$equalityLeft60"⟩ := rfl
@[simp] theorem decl_67 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight61")) =
    some ⟨"$equalityRight61",(.int .w8 .unsigned .machine),"$equalityRight61"⟩ := rfl
@[simp] theorem decl_68 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft62")) =
    some ⟨"$shortCircuitLeft62",.bool,"$shortCircuitLeft62"⟩ := rfl
@[simp] theorem decl_69 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult63")) =
    some ⟨"$shortCircuitResult63",.bool,"$shortCircuitResult63"⟩ := rfl
@[simp] theorem decl_70 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs64")) =
    some ⟨"$lhs64",(.int .w64 .unsigned .size),"$lhs64"⟩ := rfl
@[simp] theorem decl_71 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs65")) =
    some ⟨"$rhs65",(.int .w64 .unsigned .size),"$rhs65"⟩ := rfl
@[simp] theorem decl_72 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$ifResult66")) =
    some ⟨"$ifResult66",(.int .w64 .unsigned .size),"$ifResult66"⟩ := rfl
@[simp] theorem decl_73 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs67")) =
    some ⟨"$lhs67",(.int .w64 .unsigned .size),"$lhs67"⟩ := rfl
@[simp] theorem decl_74 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs68")) =
    some ⟨"$rhs68",(.int .w64 .unsigned .size),"$rhs68"⟩ := rfl
@[simp] theorem decl_75 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument69")) =
    some ⟨"$callArgument69",(.int .w64 .unsigned .size),"$callArgument69"⟩ := rfl
@[simp] theorem decl_76 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument70")) =
    some ⟨"$callArgument70",(.int .w64 .unsigned .size),"$callArgument70"⟩ := rfl
@[simp] theorem decl_77 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callResult71")) =
    some ⟨"$callResult71",(.int .w64 .unsigned .size),"$callResult71"⟩ := rfl
@[simp] theorem decl_78 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs72")) =
    some ⟨"$assignmentRhs72",(.int .w64 .unsigned .size),"$assignmentRhs72"⟩ := rfl
@[simp] theorem decl_79 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs73")) =
    some ⟨"$assignmentRhs73",(.int .w32 .unsigned .machine),"$assignmentRhs73"⟩ := rfl
@[simp] theorem decl_80 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$eagerPredicateArgument74")) =
    some ⟨"$eagerPredicateArgument74",(.int .w8 .unsigned .machine),"$eagerPredicateArgument74"⟩ := rfl
@[simp] theorem decl_81 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs75")) =
    some ⟨"$lhs75",(.int .w8 .unsigned .machine),"$lhs75"⟩ := rfl
@[simp] theorem decl_82 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs76")) =
    some ⟨"$rhs76",(.int .w8 .unsigned .machine),"$rhs76"⟩ := rfl
@[simp] theorem decl_83 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft77")) =
    some ⟨"$shortCircuitLeft77",.bool,"$shortCircuitLeft77"⟩ := rfl
@[simp] theorem decl_84 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult78")) =
    some ⟨"$shortCircuitResult78",.bool,"$shortCircuitResult78"⟩ := rfl
@[simp] theorem decl_85 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs79")) =
    some ⟨"$lhs79",(.int .w8 .unsigned .machine),"$lhs79"⟩ := rfl
@[simp] theorem decl_86 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs80")) =
    some ⟨"$rhs80",(.int .w8 .unsigned .machine),"$rhs80"⟩ := rfl
@[simp] theorem decl_87 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft208")) =
    some ⟨"$equalityLeft208",(.int .w8 .unsigned .machine),"$equalityLeft208"⟩ := rfl
@[simp] theorem decl_88 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight209")) =
    some ⟨"$equalityRight209",(.int .w8 .unsigned .machine),"$equalityRight209"⟩ := rfl
@[simp] theorem decl_89 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft255")) =
    some ⟨"$equalityLeft255",(.int .w8 .unsigned .machine),"$equalityLeft255"⟩ := rfl
@[simp] theorem decl_90 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight256")) =
    some ⟨"$equalityRight256",(.int .w8 .unsigned .machine),"$equalityRight256"⟩ := rfl
@[simp] theorem decl_91 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft271")) =
    some ⟨"$equalityLeft271",(.int .w8 .unsigned .machine),"$equalityLeft271"⟩ := rfl
@[simp] theorem decl_92 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight272")) =
    some ⟨"$equalityRight272",(.int .w8 .unsigned .machine),"$equalityRight272"⟩ := rfl
@[simp] theorem decl_93 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument366")) =
    some ⟨"$callArgument366",(.int .w8 .unsigned .machine),"$callArgument366"⟩ := rfl
@[simp] theorem decl_94 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$ifResult367")) =
    some ⟨"$ifResult367",(.int .w8 .unsigned .machine),"$ifResult367"⟩ := rfl
@[simp] theorem decl_95 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs368")) =
    some ⟨"$lhs368",(.int .w64 .unsigned .size),"$lhs368"⟩ := rfl
@[simp] theorem decl_96 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs369")) =
    some ⟨"$rhs369",(.int .w64 .unsigned .size),"$rhs369"⟩ := rfl
@[simp] theorem decl_97 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs370")) =
    some ⟨"$lhs370",(.int .w64 .unsigned .size),"$lhs370"⟩ := rfl
@[simp] theorem decl_98 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs371")) =
    some ⟨"$rhs371",(.int .w64 .unsigned .size),"$rhs371"⟩ := rfl
@[simp] theorem decl_99 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs372")) =
    some ⟨"$lhs372",(.int .w64 .unsigned .size),"$lhs372"⟩ := rfl
@[simp] theorem decl_100 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs373")) =
    some ⟨"$rhs373",(.int .w64 .unsigned .size),"$rhs373"⟩ := rfl
@[simp] theorem decl_101 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$index374")) =
    some ⟨"$index374",(.int .w64 .unsigned .size),"$index374"⟩ := rfl
@[simp] theorem decl_102 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$loadField375")) =
    some ⟨"$loadField375",(.int .w8 .unsigned .machine),"$loadField375"⟩ := rfl
@[simp] theorem decl_103 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument376")) =
    some ⟨"$callArgument376",(.int .w8 .unsigned .machine),"$callArgument376"⟩ := rfl
@[simp] theorem decl_104 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callResult377")) =
    some ⟨"$callResult377",(.int .w32 .unsigned .machine),"$callResult377"⟩ := rfl
@[simp] theorem decl_105 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs378")) =
    some ⟨"$assignmentRhs378",(.int .w32 .unsigned .machine),"$assignmentRhs378"⟩ := rfl
@[simp] theorem decl_106 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft379")) =
    some ⟨"$equalityLeft379",(.int .w32 .unsigned .machine),"$equalityLeft379"⟩ := rfl
@[simp] theorem decl_107 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight380")) =
    some ⟨"$equalityRight380",(.int .w32 .unsigned .machine),"$equalityRight380"⟩ := rfl
@[simp] theorem decl_108 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$compoundPlace381")) =
    some ⟨"$compoundPlace381",(.int .w64 .unsigned .size),"$compoundPlace381"⟩ := rfl
@[simp] theorem decl_109 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$ifResult382")) =
    some ⟨"$ifResult382",(.int .w64 .unsigned .size),"$ifResult382"⟩ := rfl
@[simp] theorem decl_110 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs383")) =
    some ⟨"$lhs383",(.int .w32 .unsigned .machine),"$lhs383"⟩ := rfl
@[simp] theorem decl_111 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs384")) =
    some ⟨"$rhs384",(.int .w32 .unsigned .machine),"$rhs384"⟩ := rfl
@[simp] theorem decl_112 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs385")) =
    some ⟨"$assignmentRhs385",(.int .w64 .unsigned .size),"$assignmentRhs385"⟩ := rfl
@[simp] theorem decl_113 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft386")) =
    some ⟨"$equalityLeft386",(.int .w8 .unsigned .machine),"$equalityLeft386"⟩ := rfl
@[simp] theorem decl_114 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight387")) =
    some ⟨"$equalityRight387",(.int .w8 .unsigned .machine),"$equalityRight387"⟩ := rfl
@[simp] theorem decl_115 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft388")) =
    some ⟨"$shortCircuitLeft388",.bool,"$shortCircuitLeft388"⟩ := rfl
@[simp] theorem decl_116 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult389")) =
    some ⟨"$shortCircuitResult389",.bool,"$shortCircuitResult389"⟩ := rfl
@[simp] theorem decl_117 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft390")) =
    some ⟨"$equalityLeft390",(.int .w8 .unsigned .machine),"$equalityLeft390"⟩ := rfl
@[simp] theorem decl_118 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight391")) =
    some ⟨"$equalityRight391",(.int .w8 .unsigned .machine),"$equalityRight391"⟩ := rfl
@[simp] theorem decl_119 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft392")) =
    some ⟨"$shortCircuitLeft392",.bool,"$shortCircuitLeft392"⟩ := rfl
@[simp] theorem decl_120 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult393")) =
    some ⟨"$shortCircuitResult393",.bool,"$shortCircuitResult393"⟩ := rfl
@[simp] theorem decl_121 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft394")) =
    some ⟨"$equalityLeft394",(.int .w8 .unsigned .machine),"$equalityLeft394"⟩ := rfl
@[simp] theorem decl_122 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight395")) =
    some ⟨"$equalityRight395",(.int .w8 .unsigned .machine),"$equalityRight395"⟩ := rfl
@[simp] theorem decl_123 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$compoundPlace396")) =
    some ⟨"$compoundPlace396",(.int .w64 .unsigned .size),"$compoundPlace396"⟩ := rfl
@[simp] theorem decl_124 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs397")) =
    some ⟨"$assignmentRhs397",(.int .w64 .unsigned .size),"$assignmentRhs397"⟩ := rfl
@[simp] theorem decl_125 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft398")) =
    some ⟨"$equalityLeft398",(.int .w8 .unsigned .machine),"$equalityLeft398"⟩ := rfl
@[simp] theorem decl_126 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight399")) =
    some ⟨"$equalityRight399",(.int .w8 .unsigned .machine),"$equalityRight399"⟩ := rfl
@[simp] theorem decl_127 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft400")) =
    some ⟨"$shortCircuitLeft400",.bool,"$shortCircuitLeft400"⟩ := rfl
@[simp] theorem decl_128 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult401")) =
    some ⟨"$shortCircuitResult401",.bool,"$shortCircuitResult401"⟩ := rfl
@[simp] theorem decl_129 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft402")) =
    some ⟨"$equalityLeft402",(.int .w8 .unsigned .machine),"$equalityLeft402"⟩ := rfl
@[simp] theorem decl_130 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight403")) =
    some ⟨"$equalityRight403",(.int .w8 .unsigned .machine),"$equalityRight403"⟩ := rfl
@[simp] theorem decl_131 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft404")) =
    some ⟨"$shortCircuitLeft404",.bool,"$shortCircuitLeft404"⟩ := rfl
@[simp] theorem decl_132 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult405")) =
    some ⟨"$shortCircuitResult405",.bool,"$shortCircuitResult405"⟩ := rfl
@[simp] theorem decl_133 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft406")) =
    some ⟨"$equalityLeft406",(.int .w8 .unsigned .machine),"$equalityLeft406"⟩ := rfl
@[simp] theorem decl_134 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight407")) =
    some ⟨"$equalityRight407",(.int .w8 .unsigned .machine),"$equalityRight407"⟩ := rfl
@[simp] theorem decl_135 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft408")) =
    some ⟨"$shortCircuitLeft408",.bool,"$shortCircuitLeft408"⟩ := rfl
@[simp] theorem decl_136 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult409")) =
    some ⟨"$shortCircuitResult409",.bool,"$shortCircuitResult409"⟩ := rfl
@[simp] theorem decl_137 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs410")) =
    some ⟨"$lhs410",(.int .w64 .unsigned .size),"$lhs410"⟩ := rfl
@[simp] theorem decl_138 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs411")) =
    some ⟨"$rhs411",(.int .w64 .unsigned .size),"$rhs411"⟩ := rfl
@[simp] theorem decl_139 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$compoundPlace412")) =
    some ⟨"$compoundPlace412",(.int .w64 .unsigned .size),"$compoundPlace412"⟩ := rfl
@[simp] theorem decl_140 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs413")) =
    some ⟨"$assignmentRhs413",(.int .w64 .unsigned .size),"$assignmentRhs413"⟩ := rfl
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
