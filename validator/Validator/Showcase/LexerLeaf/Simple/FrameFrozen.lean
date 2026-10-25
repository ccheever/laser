import Validator.Showcase.LexerLeaf.Simple.TokenStores

/-!
[observed] Constructor certificate for frozen F0012.lean.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — fixed frame helper.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def frameCode : Stmt := (.seq (.seq (.seq (.seq (.assign "$index0" (.local "at@1288"))
 (.guard (.binary .lt .unsigned (.local "$index0") (.len "toks")) ⟨"scan.lsr", 51, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.checkAccess "toks" (.local "$index0") ["start"] true (.guard ⟨"scan.lsr", 51, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.assign "$assignmentRhs1" (.local "depth@1298"))
 (.store "toks" (.local "$index0") "start" (.local "$assignmentRhs1") (.guard ⟨"scan.lsr", 51, 3, []⟩ "E_INDEX_OUT_OF_RANGE")))))
 (.seq (.seq (.assign "$index2" (.local "at@1288"))
 (.guard (.binary .lt .unsigned (.local "$index2") (.len "toks")) ⟨"scan.lsr", 52, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.checkAccess "toks" (.local "$index2") ["end"] true (.guard ⟨"scan.lsr", 52, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.assign "$assignmentRhs3" (.lit (.bits .w32 0)))
 (.store "toks" (.local "$index2") "end" (.local "$assignmentRhs3") (.guard ⟨"scan.lsr", 52, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))))))
 (.seq (.seq (.seq (.assign "$index4" (.local "at@1288"))
 (.guard (.binary .lt .unsigned (.local "$index4") (.len "toks")) ⟨"scan.lsr", 53, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.checkAccess "toks" (.local "$index4") ["line"] true (.guard ⟨"scan.lsr", 53, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.assign "$assignmentRhs5" (.lit (.bits .w32 0)))
 (.store "toks" (.local "$index4") "line" (.local "$assignmentRhs5") (.guard ⟨"scan.lsr", 53, 3, []⟩ "E_INDEX_OUT_OF_RANGE")))))
 (.seq (.seq (.assign "$index6" (.local "at@1288"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index6") (.len "toks")) ⟨"scan.lsr", 54, 3, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.checkAccess "toks" (.local "$index6") ["col_kind"] true (.guard ⟨"scan.lsr", 54, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.assign "$assignmentRhs7" (.lit (.bits .w32 0)))
 (.seq (.store "toks" (.local "$index6") "col_kind" (.local "$assignmentRhs7") (.guard ⟨"scan.lsr", 54, 3, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.ret []))))))

theorem frame_code : LaserFragment.fn_946.body = frameCode := rfl

@[simp] theorem frame_decl_0 : LaserFragment.fn_946.locals.find? (fun d => d.name == "at@1288") = some ⟨"at@1288", (.int .w64 .unsigned .size), "at@1288"⟩ := rfl
@[simp] theorem frame_decl_1 : LaserFragment.fn_946.locals.find? (fun d => d.name == "depth@1298") = some ⟨"depth@1298", (.int .w32 .unsigned .machine), "depth@1298"⟩ := rfl
@[simp] theorem frame_decl_2 : LaserFragment.fn_946.locals.find? (fun d => d.name == "$index0") = some ⟨"$index0", (.int .w64 .unsigned .size), "$index0"⟩ := rfl
@[simp] theorem frame_decl_3 : LaserFragment.fn_946.locals.find? (fun d => d.name == "$assignmentRhs1") = some ⟨"$assignmentRhs1", (.int .w32 .unsigned .machine), "$assignmentRhs1"⟩ := rfl
@[simp] theorem frame_decl_4 : LaserFragment.fn_946.locals.find? (fun d => d.name == "$index2") = some ⟨"$index2", (.int .w64 .unsigned .size), "$index2"⟩ := rfl
@[simp] theorem frame_decl_5 : LaserFragment.fn_946.locals.find? (fun d => d.name == "$assignmentRhs3") = some ⟨"$assignmentRhs3", (.int .w32 .unsigned .machine), "$assignmentRhs3"⟩ := rfl
@[simp] theorem frame_decl_6 : LaserFragment.fn_946.locals.find? (fun d => d.name == "$index4") = some ⟨"$index4", (.int .w64 .unsigned .size), "$index4"⟩ := rfl
@[simp] theorem frame_decl_7 : LaserFragment.fn_946.locals.find? (fun d => d.name == "$assignmentRhs5") = some ⟨"$assignmentRhs5", (.int .w32 .unsigned .machine), "$assignmentRhs5"⟩ := rfl
@[simp] theorem frame_decl_8 : LaserFragment.fn_946.locals.find? (fun d => d.name == "$index6") = some ⟨"$index6", (.int .w64 .unsigned .size), "$index6"⟩ := rfl
@[simp] theorem frame_decl_9 : LaserFragment.fn_946.locals.find? (fun d => d.name == "$assignmentRhs7") = some ⟨"$assignmentRhs7", (.int .w32 .unsigned .machine), "$assignmentRhs7"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.Simple
