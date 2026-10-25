import Validator.Showcase.LexerCore.ScanIdentPunct.RouteCode

/-!
[observed] Closed projections of the frozen punctuation arm.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact punctuation subtrees and guards.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Scan
set_option maxRecDepth 16384
def punctSyntax : Stmt := punctuationBody
def punctFirst : Stmt := pickFirst punctSyntax
def punctLast : Stmt := pickSecond punctSyntax
def punctArguments : Stmt := pickFirst punctFirst
def punctCallAndCheck : Stmt := pickSecond punctFirst
def punctLeft : Stmt := pickFirst punctArguments
def punctLookPair : Stmt := pickSecond punctArguments
def punctLook : Stmt := pickFirst punctLookPair
def punctRight : Stmt := pickSecond punctLookPair
def lookPrep : Stmt := pickPrep punctLook
def lookYes : Stmt := pickYes punctLook
def lookNo : Stmt := pickNo punctLook
def lookArithmetic : Stmt := pickFirst lookYes
def lookTail : Stmt := pickSecond lookYes
def lookIndexGuard : Stmt := pickFirst lookTail
def lookLoadCopy : Stmt := pickSecond lookTail
def lookIndex : Stmt := pickFirst lookIndexGuard
def lookGuard : Stmt := pickSecond lookIndexGuard
def lookLoad : Stmt := pickFirst lookLoadCopy
def lookCopy : Stmt := pickSecond lookLoadCopy
def punctCallPair : Stmt := pickFirst punctCallAndCheck
def punctCheckPair : Stmt := pickSecond punctCallAndCheck
def punctCall : Stmt := pickFirst punctCallPair
def punctResult : Stmt := pickSecond punctCallPair
def punctKind : Stmt := pickFirst punctCheckPair
def punctCheck : Stmt := pickSecond punctCheckPair
def punctCheckPrep : Stmt := pickPrep punctCheck
def punctRefuse : Stmt := pickYes punctCheck
def punctOk : Stmt := pickNo punctCheck
def punctAdvancePrep : Stmt := pickFirst punctLast
def punctAdvanceTail : Stmt := pickSecond punctLast
def punctAdd : Stmt := pickFirst punctAdvanceTail
def punctDepth : Stmt := pickSecond punctAdvanceTail
def punctOpen : Stmt := pickFirst punctDepth
def punctClose : Stmt := pickSecond punctDepth
def punctOpenPrep : Stmt := pickPrep punctOpen
def punctOpenYes : Stmt := pickYes punctOpen
def punctOpenNo : Stmt := pickNo punctOpen
def punctClosePrep : Stmt := pickPrep punctClose
def punctCloseYes : Stmt := pickYes punctClose
def punctCloseNo : Stmt := pickNo punctClose

theorem punctSyntax_shape : punctSyntax = .seq punctFirst punctLast := rfl

theorem punctFirst_shape : punctFirst = .seq punctArguments punctCallAndCheck := rfl

theorem punctLast_shape : punctLast = .seq punctAdvancePrep punctAdvanceTail := rfl

theorem punctArguments_shape : punctArguments = .seq punctLeft punctLookPair := rfl

theorem punctCallAndCheck_shape : punctCallAndCheck = .seq punctCallPair punctCheckPair := rfl

theorem punctLeft_shape : punctLeft = .assign "$callArgument366" (.local "c@1484") := rfl

theorem punctLookPair_shape : punctLookPair = .seq punctLook punctRight := rfl

theorem punctLook_shape : punctLook = .ite lookPrep (.binary .lt .unsigned (.local "$lhs370") (.local "$rhs371")) lookYes lookNo := rfl

theorem punctRight_shape : punctRight = .assign "$callArgument376" (.local "$ifResult367") := rfl

theorem lookPrep_shape : lookPrep = .seq (.seq (.assign "$lhs368" (.local "i@1393"))
 (.assign "$rhs369" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$lhs368") (.local "$rhs369") (0) (9007199254740991)) ⟨"lexer.lsr", 158, 26, []⟩ "E_OVERFLOW")
 (.seq (.assign "$lhs370" (.binary .add .unsigned (.local "$lhs368") (.local "$rhs369")))
 (.assign "$rhs371" (.local "end@1289")))) := rfl

theorem lookYes_shape : lookYes = .seq lookArithmetic lookTail := rfl

theorem lookNo_shape : lookNo = .assign "$ifResult367" (.lit (.bits .w8 0)) := rfl

theorem lookArithmetic_shape : lookArithmetic = .seq (.assign "$lhs372" (.local "i@1393")) (.seq (.assign "$rhs373" (.lit (.bits .w64 1)))
 (.guard (.safe .add .unsigned (.local "$lhs372") (.local "$rhs373") (0) (9007199254740991)) ⟨"lexer.lsr", 159, 11, []⟩ "E_OVERFLOW")) := rfl

theorem lookTail_shape : lookTail = .seq lookIndexGuard lookLoadCopy := rfl

theorem lookIndexGuard_shape : lookIndexGuard = .seq lookIndex lookGuard := rfl

theorem lookLoadCopy_shape : lookLoadCopy = .seq lookLoad lookCopy := rfl

theorem lookIndex_shape : lookIndex = .assign "$index374" (.binary .add .unsigned (.local "$lhs372") (.local "$rhs373")) := rfl

theorem lookGuard_shape : lookGuard = .guard (.binary .lt .unsigned (.local "$index374") (.len "b")) ⟨"lexer.lsr", 159, 9, []⟩ "E_INDEX_OUT_OF_RANGE" := rfl

theorem lookLoad_shape : lookLoad = .load "$loadField375" "b" (.local "$index374") "value" (.guard ⟨"lexer.lsr", 159, 9, []⟩ "E_INDEX_OUT_OF_RANGE") := rfl

theorem lookCopy_shape : lookCopy = .assign "$ifResult367" (.local "$loadField375") := rfl

theorem punctCallPair_shape : punctCallPair = .seq punctCall punctResult := rfl

theorem punctCheckPair_shape : punctCheckPair = .seq punctKind punctCheck := rfl

theorem punctCall_shape : punctCall = .call ["$callResult377"] "punct" [(.value (.local "$callArgument366")), (.value (.local "$callArgument376"))] ⟨"lexer.lsr", 158, 14, []⟩ := rfl

theorem punctResult_shape : punctResult = .assign "$assignmentRhs378" (.local "$callResult377") := rfl

theorem punctKind_shape : punctKind = .assign "kind@1773" (.local "$assignmentRhs378") := rfl

theorem punctCheck_shape : punctCheck = .ite punctCheckPrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft379") (.local "$equalityRight380"))) punctRefuse punctOk := rfl

theorem punctCheckPrep_shape : punctCheckPrep = .seq (.assign "$equalityLeft379" (.local "kind@1773")) (.assign "$equalityRight380" (.lit (.bits .w32 0))) := rfl

theorem punctRefuse_shape : punctRefuse = .ret [(.lit (.bits .w32 7))] := rfl

theorem punctOk_shape : punctOk = .skip  := rfl

theorem punctAdvancePrep_shape : punctAdvancePrep = .seq (.assign "$compoundPlace381" (.local "i@1393")) (.seq (.ite (.seq (.assign "$lhs383" (.local "kind@1773"))
 (.assign "$rhs384" (.lit (.bits .w32 22)))) (.binary .le .unsigned (.local "$lhs383") (.local "$rhs384")) (.assign "$ifResult382" (.lit (.bits .w64 2))) (.assign "$ifResult382" (.lit (.bits .w64 1))))
 (.assign "$assignmentRhs385" (.local "$ifResult382"))) := rfl

theorem punctAdvanceTail_shape : punctAdvanceTail = .seq punctAdd punctDepth := rfl

theorem punctAdd_shape : punctAdd = .seq (.guard (.safe .add .unsigned (.local "$compoundPlace381") (.local "$assignmentRhs385") (0) (9007199254740991)) ⟨"lexer.lsr", 166, 7, []⟩ "E_OVERFLOW") (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace381") (.local "$assignmentRhs385"))) := rfl

theorem punctDepth_shape : punctDepth = .seq punctOpen punctClose := rfl

theorem punctOpen_shape : punctOpen = .ite punctOpenPrep (.local "$shortCircuitResult393") punctOpenYes punctOk := rfl

theorem punctClose_shape : punctClose = .ite punctClosePrep (.local "$shortCircuitResult409") punctCloseYes punctOk := rfl

theorem punctOpenPrep_shape : punctOpenPrep = .seq (.seq (.seq (.assign "$equalityLeft386" (.local "c@1484"))
 (.assign "$equalityRight387" (.lit (.bits .w8 40))))
 (.seq (.assign "$shortCircuitLeft388" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft386") (.local "$equalityRight387"))))
 (.assign "$shortCircuitResult389" (.local "$shortCircuitLeft388")))) (.seq (.seq (.ite .skip (.local "$shortCircuitLeft388") .skip (.seq (.assign "$equalityLeft390" (.local "c@1484"))
 (.seq (.assign "$equalityRight391" (.lit (.bits .w8 91)))
 (.assign "$shortCircuitResult389" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft390") (.local "$equalityRight391")))))))
 (.assign "$shortCircuitLeft392" (.local "$shortCircuitResult389")))
 (.seq (.assign "$shortCircuitResult393" (.local "$shortCircuitLeft392"))
 (.ite .skip (.local "$shortCircuitLeft392") .skip (.seq (.assign "$equalityLeft394" (.local "c@1484"))
 (.seq (.assign "$equalityRight395" (.lit (.bits .w8 123)))
 (.assign "$shortCircuitResult393" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft394") (.local "$equalityRight395"))))))))) := rfl

theorem punctOpenYes_shape : punctOpenYes = .seq (.seq (.assign "$compoundPlace396" (.local "s@1319.depth"))
 (.assign "$assignmentRhs397" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace396") (.local "$assignmentRhs397") (0) (9007199254740991)) ⟨"lexer.lsr", 172, 9, []⟩ "E_OVERFLOW")
 (.assign "s@1319.depth" (.binary .add .unsigned (.local "$compoundPlace396") (.local "$assignmentRhs397")))) := rfl

theorem punctOpenNo_shape : punctOpenNo = .skip  := rfl

theorem punctClosePrep_shape : punctClosePrep = .seq (.seq (.seq (.assign "$equalityLeft398" (.local "c@1484"))
 (.assign "$equalityRight399" (.lit (.bits .w8 41))))
 (.seq (.assign "$shortCircuitLeft400" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft398") (.local "$equalityRight399"))))
 (.seq (.assign "$shortCircuitResult401" (.local "$shortCircuitLeft400"))
 (.ite .skip (.local "$shortCircuitLeft400") .skip (.seq (.assign "$equalityLeft402" (.local "c@1484"))
 (.seq (.assign "$equalityRight403" (.lit (.bits .w8 93)))
 (.assign "$shortCircuitResult401" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft402") (.local "$equalityRight403")))))))))) (.seq (.seq (.assign "$shortCircuitLeft404" (.local "$shortCircuitResult401"))
 (.seq (.assign "$shortCircuitResult405" (.local "$shortCircuitLeft404"))
 (.ite .skip (.local "$shortCircuitLeft404") .skip (.seq (.assign "$equalityLeft406" (.local "c@1484"))
 (.seq (.assign "$equalityRight407" (.lit (.bits .w8 125)))
 (.assign "$shortCircuitResult405" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft406") (.local "$equalityRight407")))))))))
 (.seq (.assign "$shortCircuitLeft408" (.local "$shortCircuitResult405"))
 (.seq (.assign "$shortCircuitResult409" (.local "$shortCircuitLeft408"))
 (.ite .skip (.local "$shortCircuitLeft408") (.seq (.assign "$lhs410" (.local "s@1319.depth"))
 (.seq (.assign "$rhs411" (.lit (.bits .w64 0)))
 (.assign "$shortCircuitResult409" (.binary .gt .unsigned (.local "$lhs410") (.local "$rhs411"))))) .skip)))) := rfl

theorem punctCloseYes_shape : punctCloseYes = .seq (.seq (.assign "$compoundPlace412" (.local "s@1319.depth"))
 (.assign "$assignmentRhs413" (.lit (.bits .w64 1)))) (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace412") (.local "$assignmentRhs413") (0) (9007199254740991)) ⟨"lexer.lsr", 175, 9, []⟩ "E_OVERFLOW")
 (.assign "s@1319.depth" (.binary .sub .unsigned (.local "$compoundPlace412") (.local "$assignmentRhs413")))) := rfl

theorem punctCloseNo_shape : punctCloseNo = .skip  := rfl

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
