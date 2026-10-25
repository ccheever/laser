import Validator.Showcase.LexerCore.RootRecovery.Code
import Validator.Showcase.FragmentV1Rules.Pure
import Validator.Showcase.FragmentV1Rules.SizeArithmetic
import Validator.Showcase.LexerCore.Rules.PureCertificates

/-!
[observed] These lookup equalities select only locals used by recovery from
the frozen function. They keep certificates from unfolding the whole function.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — frozen scalar declarations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

abbrev protectedNames := LaserFragment.fn_935.params.flatMap paramNames
@[simp] theorem protected_names : protectedNames = ["n@4773","tok_cap@4807"] := rfl
@[simp] theorem decl_s_5117_nref : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "s@5117.nref")) =
    some ⟨"s@5117.nref",(.int .w64 .unsigned .size),"s@5117"⟩ := rfl
@[simp] theorem decl_s_5117_depth : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "s@5117.depth")) =
    some ⟨"s@5117.depth",(.int .w64 .unsigned .size),"s@5117"⟩ := rfl
@[simp] theorem decl_s_5117_base : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "s@5117.base")) =
    some ⟨"s@5117.base",(.int .w64 .unsigned .size),"s@5117"⟩ := rfl
@[simp] theorem decl_count_5214 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "count@5214")) =
    some ⟨"count@5214",(.int .w64 .unsigned .size),"count@5214"⟩ := rfl
@[simp] theorem decl_consumed_5293 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "consumed@5293")) =
    some ⟨"consumed@5293",(.int .w64 .unsigned .size),"consumed@5293"⟩ := rfl
@[simp] theorem decl_equalityLeft269 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft269")) =
    some ⟨"$equalityLeft269",(.int .w32 .unsigned .machine),"$equalityLeft269"⟩ := rfl
@[simp] theorem decl_equalityRight270 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight270")) =
    some ⟨"$equalityRight270",(.int .w32 .unsigned .machine),"$equalityRight270"⟩ := rfl
@[simp] theorem decl_assignmentRhs271 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs271")) =
    some ⟨"$assignmentRhs271",(.int .w64 .unsigned .size),"$assignmentRhs271"⟩ := rfl
@[simp] theorem decl_rangeStart272 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rangeStart272")) =
    some ⟨"$rangeStart272",(.int .w64 .unsigned .size),"$rangeStart272"⟩ := rfl
@[simp] theorem decl_rangeEnd273 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rangeEnd273")) =
    some ⟨"$rangeEnd273",(.int .w64 .unsigned .size),"$rangeEnd273"⟩ := rfl
@[simp] theorem decl_j_8094 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "j@8094")) =
    some ⟨"j@8094",(.int .w64 .unsigned .size),"j@8094"⟩ := rfl
@[simp] theorem decl_rangeCursor274 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rangeCursor274")) =
    some ⟨"$rangeCursor274",(.int .w64 .unsigned .size),"$rangeCursor274"⟩ := rfl
@[simp] theorem decl_index275 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index275")) =
    some ⟨"$index275",(.int .w64 .unsigned .size),"$index275"⟩ := rfl
@[simp] theorem decl_index276 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index276")) =
    some ⟨"$index276",(.int .w64 .unsigned .size),"$index276"⟩ := rfl
@[simp] theorem decl_loadField277 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$loadField277")) =
    some ⟨"$loadField277",(.int .w64 .unsigned .size),"$loadField277"⟩ := rfl
@[simp] theorem decl_assignmentRhs278 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs278")) =
    some ⟨"$assignmentRhs278",(.int .w64 .unsigned .size),"$assignmentRhs278"⟩ := rfl
@[simp] theorem decl_index279 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index279")) =
    some ⟨"$index279",(.int .w64 .unsigned .size),"$index279"⟩ := rfl
@[simp] theorem decl_index280 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index280")) =
    some ⟨"$index280",(.int .w64 .unsigned .size),"$index280"⟩ := rfl
@[simp] theorem decl_loadField281 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$loadField281")) =
    some ⟨"$loadField281",.bool,"$loadField281"⟩ := rfl
@[simp] theorem decl_assignmentRhs282 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs282")) =
    some ⟨"$assignmentRhs282",.bool,"$assignmentRhs282"⟩ := rfl
@[simp] theorem decl_ifResult283 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$ifResult283")) =
    some ⟨"$ifResult283",(.int .w64 .unsigned .size),"$ifResult283"⟩ := rfl
@[simp] theorem decl_lhs284 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$lhs284")) =
    some ⟨"$lhs284",(.int .w64 .unsigned .size),"$lhs284"⟩ := rfl
@[simp] theorem decl_rhs285 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rhs285")) =
    some ⟨"$rhs285",(.int .w64 .unsigned .size),"$rhs285"⟩ := rfl
@[simp] theorem decl_assignmentRhs286 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs286")) =
    some ⟨"$assignmentRhs286",(.int .w64 .unsigned .size),"$assignmentRhs286"⟩ := rfl
@[simp] theorem decl_index287 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index287")) =
    some ⟨"$index287",(.int .w64 .unsigned .size),"$index287"⟩ := rfl
@[simp] theorem decl_assignmentRhs288 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs288")) =
    some ⟨"$assignmentRhs288",(.int .w32 .unsigned .machine),"$assignmentRhs288"⟩ := rfl
@[simp] theorem decl_index289 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index289")) =
    some ⟨"$index289",(.int .w64 .unsigned .size),"$index289"⟩ := rfl
@[simp] theorem decl_assignmentRhs290 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs290")) =
    some ⟨"$assignmentRhs290",(.int .w32 .unsigned .machine),"$assignmentRhs290"⟩ := rfl
@[simp] theorem decl_index291 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$index291")) =
    some ⟨"$index291",(.int .w64 .unsigned .size),"$index291"⟩ := rfl
@[simp] theorem decl_assignmentRhs292 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs292")) =
    some ⟨"$assignmentRhs292",(.int .w32 .unsigned .machine),"$assignmentRhs292"⟩ := rfl
@[simp] theorem decl_compoundPlace293 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$compoundPlace293")) =
    some ⟨"$compoundPlace293",(.int .w64 .unsigned .size),"$compoundPlace293"⟩ := rfl
@[simp] theorem decl_assignmentRhs294 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs294")) =
    some ⟨"$assignmentRhs294",(.int .w64 .unsigned .size),"$assignmentRhs294"⟩ := rfl
@[simp] theorem decl_equalityLeft295 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft295")) =
    some ⟨"$equalityLeft295",(.int .w64 .unsigned .size),"$equalityLeft295"⟩ := rfl
@[simp] theorem decl_equalityRight296 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight296")) =
    some ⟨"$equalityRight296",(.int .w64 .unsigned .size),"$equalityRight296"⟩ := rfl
@[simp] theorem decl_assignmentRhs297 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs297")) =
    some ⟨"$assignmentRhs297",(.int .w64 .unsigned .size),"$assignmentRhs297"⟩ := rfl
@[simp] theorem decl_assignmentRhs319 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs319")) =
    some ⟨"$assignmentRhs319",(.int .w64 .unsigned .size),"$assignmentRhs319"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
