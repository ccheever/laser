import Validator.Showcase.LexerCore.ScanQuotedColor.ControlCertificates

/-!
[observed] Frozen color-loop code and destination declarations.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — bounded reductions of the inlined hex predicate.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

def colorLoop : Stmt := left (left (right (left colorArm)))
def colorPrep : Stmt := match colorLoop with | .while p _ _ _ => p | _ => .skip
def colorCondition : Expr := match colorLoop with | .while _ e _ _ => e | _ => .lit (.bool false)
def colorAnnotation : LoopAnn := match colorLoop with
  | .while _ _ ann _ => ann
  | _ => ⟨"unreachable",[],.lit (u64 0),⟨"",0,0,[]⟩,[],[],[]⟩
def colorBody : Stmt := match colorLoop with | .while _ _ _ b => b | _ => .skip

def colorEnv (pos finish : Nat) : Symbolic.Env := [("i@1393",u64 pos),("end@1289",u64 finish)]

def colorPrepCode : Stmt :=
(.seq
(.seq (.assign "$lhs275" (.local "i@1393")) (.assign "$rhs276" (.local "end@1289")))
(.seq (.assign "$shortCircuitLeft277" (.binary .lt .unsigned (.local "$lhs275") (.local "$rhs276")))
(.seq (.assign "$shortCircuitResult278" (.local "$shortCircuitLeft277"))
(.ite .skip (.local "$shortCircuitLeft277")
(.seq
(.seq
(.seq
(.seq (.assign "$index279" (.local "i@1393")) (.guard (.binary .lt .unsigned (.local "$index279") (.len "b")) ⟨"lexer.lsr", 149, 28, []⟩ "E_INDEX_OUT_OF_RANGE"))
(.seq (.load "$loadField280" "b" (.local "$index279") "value" (.guard ⟨"lexer.lsr", 149, 28, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$eagerPredicateArgument281" (.local "$loadField280"))))
(.seq
(.seq (.fact ⟨"eager predicate expansion: f065771e86ab", (.lit (.bool true)) , .source, ⟨"scan.lsr", 15, 4, ["hex at ⟨\"lexer.lsr\", 149, 24, []⟩"]⟩⟩) (.assign "$eagerPredicateArgument282" (.local "$eagerPredicateArgument281")))
(.seq (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)) , .source, ⟨"scan.lsr", 10, 4, ["hex at ⟨\"lexer.lsr\", 149, 24, []⟩", "digit at ⟨\"scan.lsr\", 16, 3, [\"hex at ⟨\\\"lexer.lsr\\\", 149, 24, []⟩\"]⟩" ]⟩⟩)
(.seq (.assign "$lhs283" (.local "$eagerPredicateArgument282")) (.assign "$rhs284" (.lit (.bits .w8 48)))))))
(.seq
(.seq
(.seq (.assign "$shortCircuitLeft285" (.binary .ge .unsigned (.local "$lhs283") (.local "$rhs284"))) (.assign "$shortCircuitResult286" (.local "$shortCircuitLeft285")))
(.seq
(.ite .skip (.local "$shortCircuitLeft285")
(.seq (.assign "$lhs287" (.local "$eagerPredicateArgument282"))
(.seq (.assign "$rhs288" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult286" (.binary .le .unsigned (.local "$lhs287") (.local "$rhs288"))))) .skip)
(.seq (.assign "$shortCircuitLeft289" (.local "$shortCircuitResult286")) (.assign "$shortCircuitResult290" (.local "$shortCircuitLeft289")))))
(.seq
(.seq
(.ite .skip (.local "$shortCircuitLeft289") .skip
(.seq
(.seq (.assign "$lhs291" (.local "$eagerPredicateArgument281"))
(.seq (.assign "$rhs292" (.lit (.bits .w8 65))) (.assign "$shortCircuitLeft293" (.binary .ge .unsigned (.local "$lhs291") (.local "$rhs292")))))
(.seq (.assign "$shortCircuitResult294" (.local "$shortCircuitLeft293"))
(.seq
(.ite .skip (.local "$shortCircuitLeft293")
(.seq (.assign "$lhs295" (.local "$eagerPredicateArgument281"))
(.seq (.assign "$rhs296" (.lit (.bits .w8 70))) (.assign "$shortCircuitResult294" (.binary .le .unsigned (.local "$lhs295") (.local "$rhs296"))))) .skip) (.assign "$shortCircuitResult290" (.local "$shortCircuitResult294")))))) (.assign "$shortCircuitLeft297" (.local "$shortCircuitResult290")))
(.seq (.assign "$shortCircuitResult298" (.local "$shortCircuitLeft297"))
(.seq
(.ite .skip (.local "$shortCircuitLeft297") .skip
(.seq
(.seq (.assign "$lhs299" (.local "$eagerPredicateArgument281"))
(.seq (.assign "$rhs300" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft301" (.binary .ge .unsigned (.local "$lhs299") (.local "$rhs300")))))
(.seq (.assign "$shortCircuitResult302" (.local "$shortCircuitLeft301"))
(.seq
(.ite .skip (.local "$shortCircuitLeft301")
(.seq (.assign "$lhs303" (.local "$eagerPredicateArgument281"))
(.seq (.assign "$rhs304" (.lit (.bits .w8 102))) (.assign "$shortCircuitResult302" (.binary .le .unsigned (.local "$lhs303") (.local "$rhs304"))))) .skip) (.assign "$shortCircuitResult298" (.local "$shortCircuitResult302")))))) (.assign "$shortCircuitResult278" (.local "$shortCircuitResult298"))))))) .skip))))

def colorBodyCode : Stmt :=
(.seq
(.seq (.assign "$compoundPlace305" (.local "i@1393")) (.assign "$assignmentRhs306" (.lit (.bits .w64 1))))
(.seq (.guard (.safe .add .unsigned (.local "$compoundPlace305") (.local "$assignmentRhs306") (0) (9007199254740991)) ⟨"lexer.lsr", 150, 9, []⟩ "E_OVERFLOW") (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace305") (.local "$assignmentRhs306")))))

theorem color_prep_code : colorPrep = colorPrepCode := rfl
theorem color_body_code : colorBody = colorBodyCode := rfl
theorem color_loop_shape : colorLoop = .while colorPrep colorCondition colorAnnotation colorBody := rfl
theorem color_condition_shape : colorCondition = .local "$shortCircuitResult278" := rfl

theorem color_decl_0 : LaserFragment.fn_934.locals.find? (·.name == "$lhs275") =
    some ⟨"$lhs275",(.int .w64 .unsigned .size),"$lhs275"⟩ := rfl
theorem color_decl_1 : LaserFragment.fn_934.locals.find? (·.name == "$rhs276") =
    some ⟨"$rhs276",(.int .w64 .unsigned .size),"$rhs276"⟩ := rfl
theorem color_decl_2 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft277") =
    some ⟨"$shortCircuitLeft277",.bool,"$shortCircuitLeft277"⟩ := rfl
theorem color_decl_3 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult278") =
    some ⟨"$shortCircuitResult278",.bool,"$shortCircuitResult278"⟩ := rfl
theorem color_decl_4 : LaserFragment.fn_934.locals.find? (·.name == "$index279") =
    some ⟨"$index279",(.int .w64 .unsigned .size),"$index279"⟩ := rfl
theorem color_decl_5 : LaserFragment.fn_934.locals.find? (·.name == "$loadField280") =
    some ⟨"$loadField280",(.int .w8 .unsigned .machine),"$loadField280"⟩ := rfl
theorem color_decl_6 : LaserFragment.fn_934.locals.find? (·.name == "$eagerPredicateArgument281") =
    some ⟨"$eagerPredicateArgument281",(.int .w8 .unsigned .machine),"$eagerPredicateArgument281"⟩ := rfl
theorem color_decl_7 : LaserFragment.fn_934.locals.find? (·.name == "$eagerPredicateArgument282") =
    some ⟨"$eagerPredicateArgument282",(.int .w8 .unsigned .machine),"$eagerPredicateArgument282"⟩ := rfl
theorem color_decl_8 : LaserFragment.fn_934.locals.find? (·.name == "$lhs283") =
    some ⟨"$lhs283",(.int .w8 .unsigned .machine),"$lhs283"⟩ := rfl
theorem color_decl_9 : LaserFragment.fn_934.locals.find? (·.name == "$rhs284") =
    some ⟨"$rhs284",(.int .w8 .unsigned .machine),"$rhs284"⟩ := rfl
theorem color_decl_10 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft285") =
    some ⟨"$shortCircuitLeft285",.bool,"$shortCircuitLeft285"⟩ := rfl
theorem color_decl_11 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult286") =
    some ⟨"$shortCircuitResult286",.bool,"$shortCircuitResult286"⟩ := rfl
theorem color_decl_12 : LaserFragment.fn_934.locals.find? (·.name == "$lhs287") =
    some ⟨"$lhs287",(.int .w8 .unsigned .machine),"$lhs287"⟩ := rfl
theorem color_decl_13 : LaserFragment.fn_934.locals.find? (·.name == "$rhs288") =
    some ⟨"$rhs288",(.int .w8 .unsigned .machine),"$rhs288"⟩ := rfl
theorem color_decl_14 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft289") =
    some ⟨"$shortCircuitLeft289",.bool,"$shortCircuitLeft289"⟩ := rfl
theorem color_decl_15 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult290") =
    some ⟨"$shortCircuitResult290",.bool,"$shortCircuitResult290"⟩ := rfl
theorem color_decl_16 : LaserFragment.fn_934.locals.find? (·.name == "$lhs291") =
    some ⟨"$lhs291",(.int .w8 .unsigned .machine),"$lhs291"⟩ := rfl
theorem color_decl_17 : LaserFragment.fn_934.locals.find? (·.name == "$rhs292") =
    some ⟨"$rhs292",(.int .w8 .unsigned .machine),"$rhs292"⟩ := rfl
theorem color_decl_18 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft293") =
    some ⟨"$shortCircuitLeft293",.bool,"$shortCircuitLeft293"⟩ := rfl
theorem color_decl_19 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult294") =
    some ⟨"$shortCircuitResult294",.bool,"$shortCircuitResult294"⟩ := rfl
theorem color_decl_20 : LaserFragment.fn_934.locals.find? (·.name == "$lhs295") =
    some ⟨"$lhs295",(.int .w8 .unsigned .machine),"$lhs295"⟩ := rfl
theorem color_decl_21 : LaserFragment.fn_934.locals.find? (·.name == "$rhs296") =
    some ⟨"$rhs296",(.int .w8 .unsigned .machine),"$rhs296"⟩ := rfl
theorem color_decl_22 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft297") =
    some ⟨"$shortCircuitLeft297",.bool,"$shortCircuitLeft297"⟩ := rfl
theorem color_decl_23 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult298") =
    some ⟨"$shortCircuitResult298",.bool,"$shortCircuitResult298"⟩ := rfl
theorem color_decl_24 : LaserFragment.fn_934.locals.find? (·.name == "$lhs299") =
    some ⟨"$lhs299",(.int .w8 .unsigned .machine),"$lhs299"⟩ := rfl
theorem color_decl_25 : LaserFragment.fn_934.locals.find? (·.name == "$rhs300") =
    some ⟨"$rhs300",(.int .w8 .unsigned .machine),"$rhs300"⟩ := rfl
theorem color_decl_26 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft301") =
    some ⟨"$shortCircuitLeft301",.bool,"$shortCircuitLeft301"⟩ := rfl
theorem color_decl_27 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult302") =
    some ⟨"$shortCircuitResult302",.bool,"$shortCircuitResult302"⟩ := rfl
theorem color_decl_28 : LaserFragment.fn_934.locals.find? (·.name == "$lhs303") =
    some ⟨"$lhs303",(.int .w8 .unsigned .machine),"$lhs303"⟩ := rfl
theorem color_decl_29 : LaserFragment.fn_934.locals.find? (·.name == "$rhs304") =
    some ⟨"$rhs304",(.int .w8 .unsigned .machine),"$rhs304"⟩ := rfl
theorem color_decl_30 : LaserFragment.fn_934.locals.find? (·.name == "$compoundPlace305") =
    some ⟨"$compoundPlace305",(.int .w64 .unsigned .size),"$compoundPlace305"⟩ := rfl
theorem color_decl_31 : LaserFragment.fn_934.locals.find? (·.name == "$assignmentRhs306") =
    some ⟨"$assignmentRhs306",(.int .w64 .unsigned .size),"$assignmentRhs306"⟩ := rfl
theorem color_decl_32 : LaserFragment.fn_934.locals.find? (·.name == "i@1393") =
    some ⟨"i@1393",(.int .w64 .unsigned .size),"i@1393"⟩ := rfl

theorem or_expr (hx : Symbolic.eval env lens x = .ok (.bool a))
    (hy : Symbolic.eval env lens y = .ok (.bool b)) :
    Symbolic.eval env lens (.orElse x y) = .ok (.bool (a || b)) := by
  cases a <;> simp only [Symbolic.eval,hx,hy,Value.asBool,Bind.bind,Except.bind,
    Bool.false_eq_true,↓reduceIte,Pure.pure,Except.pure,Bool.false_or,Bool.true_or]

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
