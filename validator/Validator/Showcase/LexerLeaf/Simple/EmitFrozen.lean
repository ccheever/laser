import Validator.Showcase.LexerLeaf.Simple.TokenStores

/-!
[observed] Constructor certificate for frozen F0006.lean.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — fixed emit helper.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def emitCode : Stmt := (.seq (.ite (.seq (.assign "$equalityLeft0" (.local "s@989.nref"))
 (.assign "$equalityRight1" (.lit (.bits .w64 0)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft0") (.local "$equalityRight1"))) (.seq (.seq (.seq (.seq (.seq (.assign "$index2" (.local "s@989.ntok"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index2") (.len "toks")) ⟨"lexer.lsr", 51, 5, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.checkAccess "toks" (.local "$index2") ["start"] true (.guard ⟨"lexer.lsr", 51, 5, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.assign "$conversionArg3" (.local "begin@948"))
 (.seq (.assign "$optionPayload4" (.lit (.bits .w32 0)))
 (.ite .skip (.inRange .unsigned (.local "$conversionArg3") (0) (4294967295)) (.assign "$optionPayload4" (.cast .w32 .unsigned (.local "$conversionArg3"))) .skip))))
 (.seq (.seq (.assign "$receiver5" (.inRange .unsigned (.local "$conversionArg3") (0) (4294967295)))
 (.seq (.assign "$receiver6" (.local "$optionPayload4"))
 (.guard (.local "$receiver5") ⟨"lexer.lsr", 51, 26, []⟩ "E_UNWRAP_NONE")))
 (.seq (.assign "$assignmentRhs7" (.local "$receiver6"))
 (.seq (.store "toks" (.local "$index2") "start" (.local "$assignmentRhs7") (.guard ⟨"lexer.lsr", 51, 5, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$index8" (.local "s@989.ntok"))))))
 (.seq (.seq (.seq (.guard (.binary .lt .unsigned (.local "$index8") (.len "toks")) ⟨"lexer.lsr", 52, 5, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.seq (.checkAccess "toks" (.local "$index8") ["end"] true (.guard ⟨"lexer.lsr", 52, 5, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$conversionArg9" (.local "end@961"))))
 (.seq (.assign "$optionPayload10" (.lit (.bits .w32 0)))
 (.seq (.ite .skip (.inRange .unsigned (.local "$conversionArg9") (0) (4294967295)) (.assign "$optionPayload10" (.cast .w32 .unsigned (.local "$conversionArg9"))) .skip)
 (.assign "$receiver11" (.inRange .unsigned (.local "$conversionArg9") (0) (4294967295))))))
 (.seq (.seq (.assign "$receiver12" (.local "$optionPayload10"))
 (.seq (.guard (.local "$receiver11") ⟨"lexer.lsr", 52, 24, []⟩ "E_UNWRAP_NONE")
 (.assign "$assignmentRhs13" (.local "$receiver12"))))
 (.seq (.store "toks" (.local "$index8") "end" (.local "$assignmentRhs13") (.guard ⟨"lexer.lsr", 52, 5, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.assign "$index14" (.local "s@989.ntok"))
 (.guard (.binary .lt .unsigned (.local "$index14") (.len "toks")) ⟨"lexer.lsr", 53, 5, []⟩ "E_INDEX_OUT_OF_RANGE"))))))
 (.seq (.seq (.seq (.seq (.checkAccess "toks" (.local "$index14") ["line"] true (.guard ⟨"lexer.lsr", 53, 5, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.assign "$assignmentRhs15" (.local "s@989.line"))
 (.store "toks" (.local "$index14") "line" (.local "$assignmentRhs15") (.guard ⟨"lexer.lsr", 53, 5, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.assign "$index16" (.local "s@989.ntok"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index16") (.len "toks")) ⟨"lexer.lsr", 54, 5, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.checkAccess "toks" (.local "$index16") ["col_kind"] true (.guard ⟨"lexer.lsr", 54, 5, []⟩ "E_INDEX_OUT_OF_RANGE")))))
 (.seq (.seq (.assign "$conversionArg17" (.local "col@972"))
 (.seq (.assign "$optionPayload18" (.lit (.bits .w32 0)))
 (.ite .skip (.inRange .unsigned (.local "$conversionArg17") (0) (4294967295)) (.assign "$optionPayload18" (.cast .w32 .unsigned (.local "$conversionArg17"))) .skip)))
 (.seq (.assign "$receiver19" (.inRange .unsigned (.local "$conversionArg17") (0) (4294967295)))
 (.seq (.assign "$receiver20" (.local "$optionPayload18"))
 (.guard (.local "$receiver19") ⟨"lexer.lsr", 54, 29, []⟩ "E_UNWRAP_NONE")))))
 (.seq (.seq (.seq (.assign "$lhs21" (.local "$receiver20"))
 (.seq (.assign "$rhs22" (.lit (.bits .w64 8)))
 (.guard (.inRange .signed (.local "$rhs22") 0 31) ⟨"lexer.lsr", 54, 29, []⟩ "E_OVERFLOW")))
 (.seq (.guard (.safe .shl .unsigned (.local "$lhs21") (.local "$rhs22") (0) (4294967295)) ⟨"lexer.lsr", 54, 29, []⟩ "E_OVERFLOW")
 (.seq (.assign "$lhs23" (.binary .shl .unsigned (.local "$lhs21") (.local "$rhs22")))
 (.assign "$rhs24" (.local "kind@937")))))
 (.seq (.seq (.guard (.inRange .unsigned (.binary .or .unsigned (.local "$lhs23") (.local "$rhs24")) (0) (4294967295)) ⟨"lexer.lsr", 54, 29, []⟩ "E_OVERFLOW")
 (.seq (.assign "$assignmentRhs25" (.binary .or .unsigned (.local "$lhs23") (.local "$rhs24")))
 (.store "toks" (.local "$index16") "col_kind" (.local "$assignmentRhs25") (.guard ⟨"lexer.lsr", 54, 5, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.seq (.assign "$compoundPlace26" (.local "s@989.ntok"))
 (.assign "$assignmentRhs27" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace26") (.local "$assignmentRhs27") (0) (9007199254740991)) ⟨"lexer.lsr", 55, 5, []⟩ "E_OVERFLOW")
 (.assign "s@989.ntok" (.binary .add .unsigned (.local "$compoundPlace26") (.local "$assignmentRhs27"))))))))) .skip)
 (.ret []))

theorem emit_code : LaserFragment.fn_933.body = emitCode := rfl

@[simp] theorem emit_decl_0 : LaserFragment.fn_933.locals.find? (fun d => d.name == "kind@937") = some ⟨"kind@937", (.int .w32 .unsigned .machine), "kind@937"⟩ := rfl
@[simp] theorem emit_decl_1 : LaserFragment.fn_933.locals.find? (fun d => d.name == "begin@948") = some ⟨"begin@948", (.int .w64 .unsigned .size), "begin@948"⟩ := rfl
@[simp] theorem emit_decl_2 : LaserFragment.fn_933.locals.find? (fun d => d.name == "end@961") = some ⟨"end@961", (.int .w64 .unsigned .size), "end@961"⟩ := rfl
@[simp] theorem emit_decl_3 : LaserFragment.fn_933.locals.find? (fun d => d.name == "col@972") = some ⟨"col@972", (.int .w64 .unsigned .size), "col@972"⟩ := rfl
@[simp] theorem emit_decl_4 : LaserFragment.fn_933.locals.find? (fun d => d.name == "s@989.ntok") = some ⟨"s@989.ntok", (.int .w64 .unsigned .size), "s@989"⟩ := rfl
@[simp] theorem emit_decl_5 : LaserFragment.fn_933.locals.find? (fun d => d.name == "s@989.nref") = some ⟨"s@989.nref", (.int .w64 .unsigned .size), "s@989"⟩ := rfl
@[simp] theorem emit_decl_6 : LaserFragment.fn_933.locals.find? (fun d => d.name == "s@989.depth") = some ⟨"s@989.depth", (.int .w64 .unsigned .size), "s@989"⟩ := rfl
@[simp] theorem emit_decl_7 : LaserFragment.fn_933.locals.find? (fun d => d.name == "s@989.line") = some ⟨"s@989.line", (.int .w32 .unsigned .machine), "s@989"⟩ := rfl
@[simp] theorem emit_decl_8 : LaserFragment.fn_933.locals.find? (fun d => d.name == "s@989.base") = some ⟨"s@989.base", (.int .w64 .unsigned .size), "s@989"⟩ := rfl
@[simp] theorem emit_decl_9 : LaserFragment.fn_933.locals.find? (fun d => d.name == "s@989.seen") = some ⟨"s@989.seen", (.int .w64 .unsigned .size), "s@989"⟩ := rfl
@[simp] theorem emit_decl_10 : LaserFragment.fn_933.locals.find? (fun d => d.name == "s@989.first") = some ⟨"s@989.first", (.int .w32 .unsigned .machine), "s@989"⟩ := rfl
@[simp] theorem emit_decl_11 : LaserFragment.fn_933.locals.find? (fun d => d.name == "s@989.second") = some ⟨"s@989.second", (.int .w32 .unsigned .machine), "s@989"⟩ := rfl
@[simp] theorem emit_decl_12 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$equalityLeft0") = some ⟨"$equalityLeft0", (.int .w64 .unsigned .size), "$equalityLeft0"⟩ := rfl
@[simp] theorem emit_decl_13 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$equalityRight1") = some ⟨"$equalityRight1", (.int .w64 .unsigned .size), "$equalityRight1"⟩ := rfl
@[simp] theorem emit_decl_14 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$index2") = some ⟨"$index2", (.int .w64 .unsigned .size), "$index2"⟩ := rfl
@[simp] theorem emit_decl_15 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$conversionArg3") = some ⟨"$conversionArg3", (.int .w64 .unsigned .size), "$conversionArg3"⟩ := rfl
@[simp] theorem emit_decl_16 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$optionPayload4") = some ⟨"$optionPayload4", (.int .w32 .unsigned .machine), "$optionPayload4"⟩ := rfl
@[simp] theorem emit_decl_17 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$receiver5") = some ⟨"$receiver5", .bool, "$receiver5"⟩ := rfl
@[simp] theorem emit_decl_18 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$receiver6") = some ⟨"$receiver6", (.int .w32 .unsigned .machine), "$receiver6"⟩ := rfl
@[simp] theorem emit_decl_19 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$assignmentRhs7") = some ⟨"$assignmentRhs7", (.int .w32 .unsigned .machine), "$assignmentRhs7"⟩ := rfl
@[simp] theorem emit_decl_20 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$index8") = some ⟨"$index8", (.int .w64 .unsigned .size), "$index8"⟩ := rfl
@[simp] theorem emit_decl_21 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$conversionArg9") = some ⟨"$conversionArg9", (.int .w64 .unsigned .size), "$conversionArg9"⟩ := rfl
@[simp] theorem emit_decl_22 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$optionPayload10") = some ⟨"$optionPayload10", (.int .w32 .unsigned .machine), "$optionPayload10"⟩ := rfl
@[simp] theorem emit_decl_23 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$receiver11") = some ⟨"$receiver11", .bool, "$receiver11"⟩ := rfl
@[simp] theorem emit_decl_24 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$receiver12") = some ⟨"$receiver12", (.int .w32 .unsigned .machine), "$receiver12"⟩ := rfl
@[simp] theorem emit_decl_25 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$assignmentRhs13") = some ⟨"$assignmentRhs13", (.int .w32 .unsigned .machine), "$assignmentRhs13"⟩ := rfl
@[simp] theorem emit_decl_26 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$index14") = some ⟨"$index14", (.int .w64 .unsigned .size), "$index14"⟩ := rfl
@[simp] theorem emit_decl_27 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$assignmentRhs15") = some ⟨"$assignmentRhs15", (.int .w32 .unsigned .machine), "$assignmentRhs15"⟩ := rfl
@[simp] theorem emit_decl_28 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$index16") = some ⟨"$index16", (.int .w64 .unsigned .size), "$index16"⟩ := rfl
@[simp] theorem emit_decl_29 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$conversionArg17") = some ⟨"$conversionArg17", (.int .w64 .unsigned .size), "$conversionArg17"⟩ := rfl
@[simp] theorem emit_decl_30 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$optionPayload18") = some ⟨"$optionPayload18", (.int .w32 .unsigned .machine), "$optionPayload18"⟩ := rfl
@[simp] theorem emit_decl_31 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$receiver19") = some ⟨"$receiver19", .bool, "$receiver19"⟩ := rfl
@[simp] theorem emit_decl_32 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$receiver20") = some ⟨"$receiver20", (.int .w32 .unsigned .machine), "$receiver20"⟩ := rfl
@[simp] theorem emit_decl_33 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$lhs21") = some ⟨"$lhs21", (.int .w32 .unsigned .machine), "$lhs21"⟩ := rfl
@[simp] theorem emit_decl_34 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$rhs22") = some ⟨"$rhs22", (.int .w64 .signed .i53), "$rhs22"⟩ := rfl
@[simp] theorem emit_decl_35 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$lhs23") = some ⟨"$lhs23", (.int .w32 .unsigned .machine), "$lhs23"⟩ := rfl
@[simp] theorem emit_decl_36 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$rhs24") = some ⟨"$rhs24", (.int .w32 .unsigned .machine), "$rhs24"⟩ := rfl
@[simp] theorem emit_decl_37 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$assignmentRhs25") = some ⟨"$assignmentRhs25", (.int .w32 .unsigned .machine), "$assignmentRhs25"⟩ := rfl
@[simp] theorem emit_decl_38 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$compoundPlace26") = some ⟨"$compoundPlace26", (.int .w64 .unsigned .size), "$compoundPlace26"⟩ := rfl
@[simp] theorem emit_decl_39 : LaserFragment.fn_933.locals.find? (fun d => d.name == "$assignmentRhs27") = some ⟨"$assignmentRhs27", (.int .w64 .unsigned .size), "$assignmentRhs27"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.Simple
