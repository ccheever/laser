import Validator.Showcase.LexerCore.ScanIdentPunct.Scalar

/-!
[observed] Route projections and closed shape equations of the frozen IR.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact identifier and punctuation syntax.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Scan
set_option maxRecDepth 16384

def pickFirst : Stmt → Stmt | .seq x _ => x | _ => .skip
def pickSecond : Stmt → Stmt | .seq _ x => x | _ => .skip
def pickPrep : Stmt → Stmt | .ite x _ _ _ => x | _ => .skip
def pickYes : Stmt → Stmt | .ite _ _ x _ => x | _ => .skip
def pickNo : Stmt → Stmt | .ite _ _ _ x => x | _ => .skip

def vendorCode : Stmt := vendorSetup
def vendorPair : Stmt := pickFirst vendorCode
def vendorAssign : Stmt := pickSecond vendorCode
def vendorChoice : Stmt := pickFirst vendorPair
def vendorCopy : Stmt := pickSecond vendorPair
def vendorPrep : Stmt := pickPrep vendorChoice
def vendorYes : Stmt := pickYes vendorChoice
def vendorNo : Stmt := pickNo vendorChoice
def vendorArgs : Stmt := pickFirst vendorYes
def vendorCallTail : Stmt := pickSecond vendorYes
def vendorCall : Stmt := pickFirst vendorCallTail
def vendorResult : Stmt := pickSecond vendorCallTail
def routeCode : Stmt := route
def identifierPrep : Stmt := pickPrep routeCode
def identifierBody : Stmt := pickYes routeCode
def identifierPair : Stmt := pickFirst identifierBody
def identifierAssign : Stmt := pickSecond identifierBody
def identifierChoice : Stmt := pickFirst identifierPair
def identifierCopy : Stmt := pickSecond identifierPair
def identifierChoicePrep : Stmt := pickPrep identifierChoice
def identifierVendor : Stmt := pickYes identifierChoice
def identifierYes : Stmt := pickNo identifierChoice
def identifierArgs : Stmt := pickFirst identifierYes
def identifierCallTail : Stmt := pickSecond identifierYes
def identifierCall : Stmt := pickFirst identifierCallTail
def identifierResult : Stmt := pickSecond identifierCallTail
def nonIdentifier : Stmt := pickNo routeCode
def digitPrep : Stmt := pickPrep nonIdentifier
def afterDigit : Stmt := pickNo nonIdentifier
def quotePrep : Stmt := pickPrep afterDigit
def afterQuote : Stmt := pickNo afterDigit
def templatePrep : Stmt := pickPrep afterQuote
def afterTemplate : Stmt := pickNo afterQuote
def colorPrep : Stmt := pickPrep afterTemplate
def punctuationBody : Stmt := pickNo afterTemplate
def decimalIgnored : Stmt := pickYes nonIdentifier
def quotedIgnored : Stmt := pickYes afterDigit
def templateIgnored : Stmt := pickYes afterQuote
def colorIgnored : Stmt := pickYes afterTemplate
def punctuationFirst : Stmt := pickFirst punctuationBody
def punctuationLast : Stmt := pickSecond punctuationBody

theorem vendorCode_shape : vendorCode = .seq vendorPair vendorAssign := rfl

theorem vendorPair_shape : vendorPair = .seq vendorChoice vendorCopy := rfl

theorem vendorAssign_shape : vendorAssign = .seq (.assign "vendor@1684" (.local "$initializer41")) (.seq (.assign "$initializer42" (.lit (.bits .w32 0)))
 (.assign "kind@1773" (.local "$initializer42"))) := rfl

theorem vendorChoice_shape : vendorChoice = .ite vendorPrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft36") (.local "$equalityRight37"))) vendorYes vendorNo := rfl

theorem vendorCopy_shape : vendorCopy = .assign "$initializer41" (.local "$ifResult35") := rfl

theorem vendorPrep_shape : vendorPrep = .seq (.assign "$equalityLeft36" (.local "c@1484")) (.assign "$equalityRight37" (.lit (.bits .w8 45))) := rfl

theorem vendorYes_shape : vendorYes = .seq vendorArgs vendorCallTail := rfl

theorem vendorNo_shape : vendorNo = .assign "$ifResult35" (.local "i@1393") := rfl

theorem vendorArgs_shape : vendorArgs = .seq (.assign "$callArgument38" (.local "i@1393")) (.assign "$callArgument39" (.local "end@1289")) := rfl

theorem vendorCallTail_shape : vendorCallTail = .seq vendorCall vendorResult := rfl

theorem vendorCall_shape : vendorCall = .call ["$callResult40"] "vendor_end" [(.buffer "b"), (.value (.local "$callArgument38")), (.value (.local "$callArgument39"))] ⟨"lexer.lsr", 74, 7, []⟩ := rfl

theorem vendorResult_shape : vendorResult = .assign "$ifResult35" (.local "$callResult40") := rfl

theorem routeCode_shape : routeCode = .ite identifierPrep (.local "$shortCircuitResult63") identifierBody nonIdentifier := rfl

theorem identifierPrep_shape : identifierPrep = .seq (.seq (.seq (.seq (.assign "$eagerPredicateArgument43" (.local "c@1484"))
 (.fact ⟨"eager predicate expansion: a3fc2b4958a8", (.lit (.bool true)), .source, ⟨"scan.lsr", 5, 4, ["letter at ⟨\"lexer.lsr\", 79, 8, []⟩"]⟩⟩))
 (.seq (.assign "$lhs44" (.local "$eagerPredicateArgument43"))
 (.assign "$rhs45" (.lit (.bits .w8 65)))))
 (.seq (.seq (.assign "$shortCircuitLeft46" (.binary .ge .unsigned (.local "$lhs44") (.local "$rhs45")))
 (.assign "$shortCircuitResult47" (.local "$shortCircuitLeft46")))
 (.seq (.ite .skip (.local "$shortCircuitLeft46") (.seq (.assign "$lhs48" (.local "$eagerPredicateArgument43"))
 (.seq (.assign "$rhs49" (.lit (.bits .w8 90)))
 (.assign "$shortCircuitResult47" (.binary .le .unsigned (.local "$lhs48") (.local "$rhs49"))))) .skip)
 (.assign "$shortCircuitLeft50" (.local "$shortCircuitResult47"))))) (.seq (.seq (.seq (.assign "$shortCircuitResult51" (.local "$shortCircuitLeft50"))
 (.ite .skip (.local "$shortCircuitLeft50") .skip (.seq (.seq (.assign "$lhs52" (.local "$eagerPredicateArgument43"))
 (.seq (.assign "$rhs53" (.lit (.bits .w8 97)))
 (.assign "$shortCircuitLeft54" (.binary .ge .unsigned (.local "$lhs52") (.local "$rhs53")))))
 (.seq (.assign "$shortCircuitResult55" (.local "$shortCircuitLeft54"))
 (.seq (.ite .skip (.local "$shortCircuitLeft54") (.seq (.assign "$lhs56" (.local "$eagerPredicateArgument43"))
 (.seq (.assign "$rhs57" (.lit (.bits .w8 122)))
 (.assign "$shortCircuitResult55" (.binary .le .unsigned (.local "$lhs56") (.local "$rhs57"))))) .skip)
 (.assign "$shortCircuitResult51" (.local "$shortCircuitResult55")))))))
 (.seq (.assign "$shortCircuitLeft58" (.local "$shortCircuitResult51"))
 (.assign "$shortCircuitResult59" (.local "$shortCircuitLeft58"))))
 (.seq (.seq (.ite .skip (.local "$shortCircuitLeft58") .skip (.seq (.assign "$equalityLeft60" (.local "c@1484"))
 (.seq (.assign "$equalityRight61" (.lit (.bits .w8 95)))
 (.assign "$shortCircuitResult59" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft60") (.local "$equalityRight61")))))))
 (.assign "$shortCircuitLeft62" (.local "$shortCircuitResult59")))
 (.seq (.assign "$shortCircuitResult63" (.local "$shortCircuitLeft62"))
 (.ite .skip (.local "$shortCircuitLeft62") .skip (.seq (.assign "$lhs64" (.local "vendor@1684"))
 (.seq (.assign "$rhs65" (.local "i@1393"))
 (.assign "$shortCircuitResult63" (.binary .gt .unsigned (.local "$lhs64") (.local "$rhs65"))))))))) := rfl

theorem identifierBody_shape : identifierBody = .seq identifierPair identifierAssign := rfl

theorem identifierPair_shape : identifierPair = .seq identifierChoice identifierCopy := rfl

theorem identifierAssign_shape : identifierAssign = .seq (.assign "i@1393" (.local "$assignmentRhs72")) (.seq (.assign "$assignmentRhs73" (.lit (.bits .w32 1)))
 (.assign "kind@1773" (.local "$assignmentRhs73"))) := rfl

theorem identifierChoice_shape : identifierChoice = .ite identifierChoicePrep (.binary .gt .unsigned (.local "$lhs67") (.local "$rhs68")) identifierVendor identifierYes := rfl

theorem identifierCopy_shape : identifierCopy = .assign "$assignmentRhs72" (.local "$ifResult66") := rfl

theorem identifierChoicePrep_shape : identifierChoicePrep = .seq (.assign "$lhs67" (.local "vendor@1684")) (.assign "$rhs68" (.local "i@1393")) := rfl

theorem identifierVendor_shape : identifierVendor = .assign "$ifResult66" (.local "vendor@1684") := rfl

theorem identifierYes_shape : identifierYes = .seq identifierArgs identifierCallTail := rfl

theorem identifierArgs_shape : identifierArgs = .seq (.assign "$callArgument69" (.local "i@1393")) (.assign "$callArgument70" (.local "end@1289")) := rfl

theorem identifierCallTail_shape : identifierCallTail = .seq identifierCall identifierResult := rfl

theorem identifierCall_shape : identifierCall = .call ["$callResult71"] "ident_end" [(.buffer "b"), (.value (.local "$callArgument69")), (.value (.local "$callArgument70"))] ⟨"lexer.lsr", 83, 9, []⟩ := rfl

theorem identifierResult_shape : identifierResult = .assign "$ifResult66" (.local "$callResult71") := rfl

theorem nonIdentifier_shape : nonIdentifier = .ite digitPrep (.local "$shortCircuitResult78") decimalIgnored afterDigit := rfl

theorem digitPrep_shape : digitPrep = .seq (.seq (.assign "$eagerPredicateArgument74" (.local "c@1484"))
 (.seq (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["digit at ⟨\"lexer.lsr\", 86, 15, []⟩"]⟩⟩)
 (.assign "$lhs75" (.local "$eagerPredicateArgument74")))) (.seq (.seq (.assign "$rhs76" (.lit (.bits .w8 48)))
 (.assign "$shortCircuitLeft77" (.binary .ge .unsigned (.local "$lhs75") (.local "$rhs76"))))
 (.seq (.assign "$shortCircuitResult78" (.local "$shortCircuitLeft77"))
 (.ite .skip (.local "$shortCircuitLeft77") (.seq (.assign "$lhs79" (.local "$eagerPredicateArgument74"))
 (.seq (.assign "$rhs80" (.lit (.bits .w8 57)))
 (.assign "$shortCircuitResult78" (.binary .le .unsigned (.local "$lhs79") (.local "$rhs80"))))) .skip))) := rfl

theorem afterDigit_shape : afterDigit = .ite quotePrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209"))) quotedIgnored afterQuote := rfl

theorem quotePrep_shape : quotePrep = .seq (.assign "$equalityLeft208" (.local "c@1484")) (.assign "$equalityRight209" (.lit (.bits .w8 34))) := rfl

theorem afterQuote_shape : afterQuote = .ite templatePrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256"))) templateIgnored afterTemplate := rfl

theorem templatePrep_shape : templatePrep = .seq (.assign "$equalityLeft255" (.local "c@1484")) (.assign "$equalityRight256" (.lit (.bits .w8 96))) := rfl

theorem afterTemplate_shape : afterTemplate = .ite colorPrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272"))) colorIgnored punctuationBody := rfl

theorem colorPrep_shape : colorPrep = .seq (.assign "$equalityLeft271" (.local "c@1484")) (.assign "$equalityRight272" (.lit (.bits .w8 35))) := rfl

theorem punctuationBody_shape : punctuationBody = .seq punctuationFirst punctuationLast := rfl

theorem punctuationFirst_shape : punctuationFirst = .seq (.seq (.assign "$callArgument366" (.local "c@1484"))
 (.seq (.ite (.seq (.seq (.assign "$lhs368" (.local "i@1393"))
 (.assign "$rhs369" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .add .unsigned (.local "$lhs368") (.local "$rhs369") (0) (9007199254740991)) ⟨"lexer.lsr", 158, 26, []⟩ "E_OVERFLOW")
 (.seq (.assign "$lhs370" (.binary .add .unsigned (.local "$lhs368") (.local "$rhs369")))
 (.assign "$rhs371" (.local "end@1289"))))) (.binary .lt .unsigned (.local "$lhs370") (.local "$rhs371")) (.seq (.seq (.assign "$lhs372" (.local "i@1393"))
 (.seq (.assign "$rhs373" (.lit (.bits .w64 1)))
 (.guard (.safe .add .unsigned (.local "$lhs372") (.local "$rhs373") (0) (9007199254740991)) ⟨"lexer.lsr", 159, 11, []⟩ "E_OVERFLOW")))
 (.seq (.seq (.assign "$index374" (.binary .add .unsigned (.local "$lhs372") (.local "$rhs373")))
 (.guard (.binary .lt .unsigned (.local "$index374") (.len "b")) ⟨"lexer.lsr", 159, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.load "$loadField375" "b" (.local "$index374") "value" (.guard ⟨"lexer.lsr", 159, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$ifResult367" (.local "$loadField375"))))) (.assign "$ifResult367" (.lit (.bits .w8 0))))
 (.assign "$callArgument376" (.local "$ifResult367")))) (.seq (.seq (.call ["$callResult377"] "punct" [(.value (.local "$callArgument366")), (.value (.local "$callArgument376"))] ⟨"lexer.lsr", 158, 14, []⟩)
 (.assign "$assignmentRhs378" (.local "$callResult377")))
 (.seq (.assign "kind@1773" (.local "$assignmentRhs378"))
 (.ite (.seq (.assign "$equalityLeft379" (.local "kind@1773"))
 (.assign "$equalityRight380" (.lit (.bits .w32 0)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft379") (.local "$equalityRight380"))) (.ret [(.lit (.bits .w32 7))]) .skip))) := rfl

theorem punctuationLast_shape : punctuationLast = .seq (.seq (.assign "$compoundPlace381" (.local "i@1393"))
 (.seq (.ite (.seq (.assign "$lhs383" (.local "kind@1773"))
 (.assign "$rhs384" (.lit (.bits .w32 22)))) (.binary .le .unsigned (.local "$lhs383") (.local "$rhs384")) (.assign "$ifResult382" (.lit (.bits .w64 2))) (.assign "$ifResult382" (.lit (.bits .w64 1))))
 (.assign "$assignmentRhs385" (.local "$ifResult382")))) (.seq (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace381") (.local "$assignmentRhs385") (0) (9007199254740991)) ⟨"lexer.lsr", 166, 7, []⟩ "E_OVERFLOW")
 (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace381") (.local "$assignmentRhs385"))))
 (.seq (.ite (.seq (.seq (.seq (.assign "$equalityLeft386" (.local "c@1484"))
 (.assign "$equalityRight387" (.lit (.bits .w8 40))))
 (.seq (.assign "$shortCircuitLeft388" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft386") (.local "$equalityRight387"))))
 (.assign "$shortCircuitResult389" (.local "$shortCircuitLeft388"))))
 (.seq (.seq (.ite .skip (.local "$shortCircuitLeft388") .skip (.seq (.assign "$equalityLeft390" (.local "c@1484"))
 (.seq (.assign "$equalityRight391" (.lit (.bits .w8 91)))
 (.assign "$shortCircuitResult389" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft390") (.local "$equalityRight391")))))))
 (.assign "$shortCircuitLeft392" (.local "$shortCircuitResult389")))
 (.seq (.assign "$shortCircuitResult393" (.local "$shortCircuitLeft392"))
 (.ite .skip (.local "$shortCircuitLeft392") .skip (.seq (.assign "$equalityLeft394" (.local "c@1484"))
 (.seq (.assign "$equalityRight395" (.lit (.bits .w8 123)))
 (.assign "$shortCircuitResult393" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft394") (.local "$equalityRight395")))))))))) (.local "$shortCircuitResult393") (.seq (.seq (.assign "$compoundPlace396" (.local "s@1319.depth"))
 (.assign "$assignmentRhs397" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace396") (.local "$assignmentRhs397") (0) (9007199254740991)) ⟨"lexer.lsr", 172, 9, []⟩ "E_OVERFLOW")
 (.assign "s@1319.depth" (.binary .add .unsigned (.local "$compoundPlace396") (.local "$assignmentRhs397"))))) .skip)
 (.ite (.seq (.seq (.seq (.assign "$equalityLeft398" (.local "c@1484"))
 (.assign "$equalityRight399" (.lit (.bits .w8 41))))
 (.seq (.assign "$shortCircuitLeft400" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft398") (.local "$equalityRight399"))))
 (.seq (.assign "$shortCircuitResult401" (.local "$shortCircuitLeft400"))
 (.ite .skip (.local "$shortCircuitLeft400") .skip (.seq (.assign "$equalityLeft402" (.local "c@1484"))
 (.seq (.assign "$equalityRight403" (.lit (.bits .w8 93)))
 (.assign "$shortCircuitResult401" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft402") (.local "$equalityRight403"))))))))))
 (.seq (.seq (.assign "$shortCircuitLeft404" (.local "$shortCircuitResult401"))
 (.seq (.assign "$shortCircuitResult405" (.local "$shortCircuitLeft404"))
 (.ite .skip (.local "$shortCircuitLeft404") .skip (.seq (.assign "$equalityLeft406" (.local "c@1484"))
 (.seq (.assign "$equalityRight407" (.lit (.bits .w8 125)))
 (.assign "$shortCircuitResult405" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft406") (.local "$equalityRight407")))))))))
 (.seq (.assign "$shortCircuitLeft408" (.local "$shortCircuitResult405"))
 (.seq (.assign "$shortCircuitResult409" (.local "$shortCircuitLeft408"))
 (.ite .skip (.local "$shortCircuitLeft408") (.seq (.assign "$lhs410" (.local "s@1319.depth"))
 (.seq (.assign "$rhs411" (.lit (.bits .w64 0)))
 (.assign "$shortCircuitResult409" (.binary .gt .unsigned (.local "$lhs410") (.local "$rhs411"))))) .skip))))) (.local "$shortCircuitResult409") (.seq (.seq (.assign "$compoundPlace412" (.local "s@1319.depth"))
 (.assign "$assignmentRhs413" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace412") (.local "$assignmentRhs413") (0) (9007199254740991)) ⟨"lexer.lsr", 175, 9, []⟩ "E_OVERFLOW")
 (.assign "s@1319.depth" (.binary .sub .unsigned (.local "$compoundPlace412") (.local "$assignmentRhs413"))))) .skip))) := rfl

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
