import Validator.Showcase.LexerCore.ScanQuotedColor.AtColor
import Validator.Showcase.LexerCore.ScanQuotedColor.ControlCertificates

/-!
[observed] Frozen count validation and color lookahead continuation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact color acceptance code.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

def colorPost : Stmt := right colorArm
def colorPostCode : Stmt :=
(.seq
(.seq
(.seq (.assign "$lhs309" (.binary .sub .unsigned (.local "$lhs307") (.local "$rhs308"))) (.assign "$rhs310" (.lit (.bits .w64 1))))
(.seq (.guard (.safe .sub .unsigned (.local "$lhs309") (.local "$rhs310") (0) (9007199254740991)) ⟨"lexer.lsr", 152, 19, []⟩ "E_OVERFLOW") (.assign "$initializer311" (.binary .sub .unsigned (.local "$lhs309") (.local "$rhs310")))))
(.seq
(.seq (.assign "count@3768" (.local "$initializer311"))
(.ite
(.seq
(.seq
(.seq
(.seq (.assign "$equalityLeft312" (.local "count@3768")) (.assign "$equalityRight313" (.lit (.bits .w64 3))))
(.seq (.assign "$shortCircuitLeft314" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft312") (.local "$equalityRight313")))) (.assign "$shortCircuitResult315" (.local "$shortCircuitLeft314"))))
(.seq
(.seq
(.ite .skip (.local "$shortCircuitLeft314") .skip
(.seq (.assign "$equalityLeft316" (.local "count@3768"))
(.seq (.assign "$equalityRight317" (.lit (.bits .w64 4))) (.assign "$shortCircuitResult315" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft316") (.local "$equalityRight317"))))))) (.assign "$shortCircuitLeft318" (.local "$shortCircuitResult315")))
(.seq (.assign "$shortCircuitResult319" (.local "$shortCircuitLeft318"))
(.ite .skip (.local "$shortCircuitLeft318") .skip
(.seq (.assign "$equalityLeft320" (.local "count@3768"))
(.seq (.assign "$equalityRight321" (.lit (.bits .w64 6))) (.assign "$shortCircuitResult319" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft320") (.local "$equalityRight321"))))))))))
(.seq
(.seq
(.seq (.assign "$shortCircuitLeft322" (.local "$shortCircuitResult319")) (.assign "$shortCircuitResult323" (.local "$shortCircuitLeft322")))
(.seq
(.ite .skip (.local "$shortCircuitLeft322") .skip
(.seq (.assign "$equalityLeft324" (.local "count@3768"))
(.seq (.assign "$equalityRight325" (.lit (.bits .w64 8))) (.assign "$shortCircuitResult323" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft324") (.local "$equalityRight325"))))))) (.assign "$shortCircuitLeft326" (.local "$shortCircuitResult323"))))
(.seq
(.seq (.assign "$shortCircuitResult327" (.local "$shortCircuitLeft326"))
(.ite .skip (.local "$shortCircuitLeft326")
(.seq
(.seq
(.seq
(.seq (.assign "$callArgument328" (.local "i@1393")) (.call ["$callResult329"] "at" [ (.buffer "b") , (.value (.local "$callArgument328")) ] ⟨"lexer.lsr", 153, 76, []⟩))
(.seq (.assign "$eagerPredicateArgument330" (.local "$callResult329"))
(.seq (.fact ⟨"eager predicate expansion: b0abd71ed059", (.lit (.bool true)) , .source, ⟨"scan.lsr", 25, 4, ["word at ⟨\"lexer.lsr\", 153, 71, []⟩"]⟩⟩) (.assign "$eagerPredicateArgument331" (.local "$eagerPredicateArgument330")))))
(.seq
(.seq (.fact ⟨"eager predicate expansion: a3fc2b4958a8", (.lit (.bool true)) , .source, ⟨"scan.lsr", 5, 4, ["word at ⟨\"lexer.lsr\", 153, 71, []⟩", "letter at ⟨\"scan.lsr\", 26, 3, [\"word at ⟨\\\"lexer.lsr\\\", 153, 71, []⟩\"]⟩" ]⟩⟩) (.assign "$lhs332" (.local "$eagerPredicateArgument331")))
(.seq (.assign "$rhs333" (.lit (.bits .w8 65)))
(.seq (.assign "$shortCircuitLeft334" (.binary .ge .unsigned (.local "$lhs332") (.local "$rhs333"))) (.assign "$shortCircuitResult335" (.local "$shortCircuitLeft334"))))))
(.seq
(.seq
(.seq
(.ite .skip (.local "$shortCircuitLeft334")
(.seq (.assign "$lhs336" (.local "$eagerPredicateArgument331"))
(.seq (.assign "$rhs337" (.lit (.bits .w8 90))) (.assign "$shortCircuitResult335" (.binary .le .unsigned (.local "$lhs336") (.local "$rhs337"))))) .skip) (.assign "$shortCircuitLeft338" (.local "$shortCircuitResult335")))
(.seq (.assign "$shortCircuitResult339" (.local "$shortCircuitLeft338"))
(.seq
(.ite .skip (.local "$shortCircuitLeft338") .skip
(.seq
(.seq (.assign "$lhs340" (.local "$eagerPredicateArgument331"))
(.seq (.assign "$rhs341" (.lit (.bits .w8 97))) (.assign "$shortCircuitLeft342" (.binary .ge .unsigned (.local "$lhs340") (.local "$rhs341")))))
(.seq (.assign "$shortCircuitResult343" (.local "$shortCircuitLeft342"))
(.seq
(.ite .skip (.local "$shortCircuitLeft342")
(.seq (.assign "$lhs344" (.local "$eagerPredicateArgument331"))
(.seq (.assign "$rhs345" (.lit (.bits .w8 122))) (.assign "$shortCircuitResult343" (.binary .le .unsigned (.local "$lhs344") (.local "$rhs345"))))) .skip) (.assign "$shortCircuitResult339" (.local "$shortCircuitResult343")))))) (.assign "$shortCircuitLeft346" (.local "$shortCircuitResult339")))))
(.seq
(.seq (.assign "$shortCircuitResult347" (.local "$shortCircuitLeft346"))
(.seq
(.ite .skip (.local "$shortCircuitLeft346") .skip
(.seq
(.seq
(.seq (.assign "$eagerPredicateArgument348" (.local "$eagerPredicateArgument330")) (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)) , .source, ⟨"scan.lsr", 10, 4, ["word at ⟨\"lexer.lsr\", 153, 71, []⟩", "digit at ⟨\"scan.lsr\", 26, 16, [\"word at ⟨\\\"lexer.lsr\\\", 153, 71, []⟩\"]⟩" ]⟩⟩))
(.seq (.assign "$lhs349" (.local "$eagerPredicateArgument348")) (.assign "$rhs350" (.lit (.bits .w8 48)))))
(.seq
(.seq (.assign "$shortCircuitLeft351" (.binary .ge .unsigned (.local "$lhs349") (.local "$rhs350"))) (.assign "$shortCircuitResult352" (.local "$shortCircuitLeft351")))
(.seq
(.ite .skip (.local "$shortCircuitLeft351")
(.seq (.assign "$lhs353" (.local "$eagerPredicateArgument348"))
(.seq (.assign "$rhs354" (.lit (.bits .w8 57))) (.assign "$shortCircuitResult352" (.binary .le .unsigned (.local "$lhs353") (.local "$rhs354"))))) .skip) (.assign "$shortCircuitResult347" (.local "$shortCircuitResult352")))))) (.assign "$shortCircuitLeft355" (.local "$shortCircuitResult347"))))
(.seq (.assign "$shortCircuitResult356" (.local "$shortCircuitLeft355"))
(.seq
(.ite .skip (.local "$shortCircuitLeft355") .skip
(.seq (.assign "$equalityLeft357" (.local "$eagerPredicateArgument330"))
(.seq (.assign "$equalityRight358" (.lit (.bits .w8 95))) (.assign "$shortCircuitResult356" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft357") (.local "$equalityRight358"))))))) (.assign "$shortCircuitResult327" (.boolNot (.local "$shortCircuitResult356")))))))) .skip))
(.seq (.assign "$shortCircuitLeft359" (.local "$shortCircuitResult327"))
(.seq (.assign "$shortCircuitResult360" (.local "$shortCircuitLeft359"))
(.ite .skip (.local "$shortCircuitLeft359")
(.seq
(.seq (.assign "$callArgument361" (.local "i@1393")) (.call ["$callResult362"] "at" [ (.buffer "b") , (.value (.local "$callArgument361")) ] ⟨"lexer.lsr", 153, 89, []⟩))
(.seq (.assign "$equalityLeft363" (.local "$callResult362"))
(.seq (.assign "$equalityRight364" (.lit (.bits .w8 45))) (.assign "$shortCircuitResult360" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft363") (.local "$equalityRight364")))))))) .skip)))))) (.boolNot (.local "$shortCircuitResult360")) (.ret [ (.lit (.bits .w32 7)) ]) .skip))
(.seq (.assign "$assignmentRhs365" (.lit (.bits .w32 5))) (.assign "kind@1773" (.local "$assignmentRhs365")))))

theorem color_post_code : colorPost = colorPostCode := rfl

def colorPostInput (begin next finish : Nat) : Symbolic.Env :=
  [("$lhs307",u64 next),("$rhs308",u64 begin),("i@1393",u64 next),("end@1289",u64 finish)]

theorem post_decl_0 : LaserFragment.fn_934.locals.find? (·.name == "$lhs309") =
    some ⟨"$lhs309",(.int .w64 .unsigned .size),"$lhs309"⟩ := rfl
theorem post_decl_1 : LaserFragment.fn_934.locals.find? (·.name == "$rhs310") =
    some ⟨"$rhs310",(.int .w64 .unsigned .size),"$rhs310"⟩ := rfl
theorem post_decl_2 : LaserFragment.fn_934.locals.find? (·.name == "$initializer311") =
    some ⟨"$initializer311",(.int .w64 .unsigned .size),"$initializer311"⟩ := rfl
theorem post_decl_3 : LaserFragment.fn_934.locals.find? (·.name == "count@3768") =
    some ⟨"count@3768",(.int .w64 .unsigned .size),"count@3768"⟩ := rfl
theorem post_decl_4 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft312") =
    some ⟨"$equalityLeft312",(.int .w64 .unsigned .size),"$equalityLeft312"⟩ := rfl
theorem post_decl_5 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight313") =
    some ⟨"$equalityRight313",(.int .w64 .unsigned .size),"$equalityRight313"⟩ := rfl
theorem post_decl_6 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft314") =
    some ⟨"$shortCircuitLeft314",.bool,"$shortCircuitLeft314"⟩ := rfl
theorem post_decl_7 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult315") =
    some ⟨"$shortCircuitResult315",.bool,"$shortCircuitResult315"⟩ := rfl
theorem post_decl_8 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft316") =
    some ⟨"$equalityLeft316",(.int .w64 .unsigned .size),"$equalityLeft316"⟩ := rfl
theorem post_decl_9 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight317") =
    some ⟨"$equalityRight317",(.int .w64 .unsigned .size),"$equalityRight317"⟩ := rfl
theorem post_decl_10 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft318") =
    some ⟨"$shortCircuitLeft318",.bool,"$shortCircuitLeft318"⟩ := rfl
theorem post_decl_11 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult319") =
    some ⟨"$shortCircuitResult319",.bool,"$shortCircuitResult319"⟩ := rfl
theorem post_decl_12 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft320") =
    some ⟨"$equalityLeft320",(.int .w64 .unsigned .size),"$equalityLeft320"⟩ := rfl
theorem post_decl_13 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight321") =
    some ⟨"$equalityRight321",(.int .w64 .unsigned .size),"$equalityRight321"⟩ := rfl
theorem post_decl_14 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft322") =
    some ⟨"$shortCircuitLeft322",.bool,"$shortCircuitLeft322"⟩ := rfl
theorem post_decl_15 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult323") =
    some ⟨"$shortCircuitResult323",.bool,"$shortCircuitResult323"⟩ := rfl
theorem post_decl_16 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft324") =
    some ⟨"$equalityLeft324",(.int .w64 .unsigned .size),"$equalityLeft324"⟩ := rfl
theorem post_decl_17 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight325") =
    some ⟨"$equalityRight325",(.int .w64 .unsigned .size),"$equalityRight325"⟩ := rfl
theorem post_decl_18 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft326") =
    some ⟨"$shortCircuitLeft326",.bool,"$shortCircuitLeft326"⟩ := rfl
theorem post_decl_19 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult327") =
    some ⟨"$shortCircuitResult327",.bool,"$shortCircuitResult327"⟩ := rfl
theorem post_decl_20 : LaserFragment.fn_934.locals.find? (·.name == "$callArgument328") =
    some ⟨"$callArgument328",(.int .w64 .unsigned .size),"$callArgument328"⟩ := rfl
theorem post_decl_21 : LaserFragment.fn_934.locals.find? (·.name == "$eagerPredicateArgument330") =
    some ⟨"$eagerPredicateArgument330",(.int .w8 .unsigned .machine),"$eagerPredicateArgument330"⟩ := rfl
theorem post_decl_22 : LaserFragment.fn_934.locals.find? (·.name == "$eagerPredicateArgument331") =
    some ⟨"$eagerPredicateArgument331",(.int .w8 .unsigned .machine),"$eagerPredicateArgument331"⟩ := rfl
theorem post_decl_23 : LaserFragment.fn_934.locals.find? (·.name == "$lhs332") =
    some ⟨"$lhs332",(.int .w8 .unsigned .machine),"$lhs332"⟩ := rfl
theorem post_decl_24 : LaserFragment.fn_934.locals.find? (·.name == "$rhs333") =
    some ⟨"$rhs333",(.int .w8 .unsigned .machine),"$rhs333"⟩ := rfl
theorem post_decl_25 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft334") =
    some ⟨"$shortCircuitLeft334",.bool,"$shortCircuitLeft334"⟩ := rfl
theorem post_decl_26 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult335") =
    some ⟨"$shortCircuitResult335",.bool,"$shortCircuitResult335"⟩ := rfl
theorem post_decl_27 : LaserFragment.fn_934.locals.find? (·.name == "$lhs336") =
    some ⟨"$lhs336",(.int .w8 .unsigned .machine),"$lhs336"⟩ := rfl
theorem post_decl_28 : LaserFragment.fn_934.locals.find? (·.name == "$rhs337") =
    some ⟨"$rhs337",(.int .w8 .unsigned .machine),"$rhs337"⟩ := rfl
theorem post_decl_29 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft338") =
    some ⟨"$shortCircuitLeft338",.bool,"$shortCircuitLeft338"⟩ := rfl
theorem post_decl_30 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult339") =
    some ⟨"$shortCircuitResult339",.bool,"$shortCircuitResult339"⟩ := rfl
theorem post_decl_31 : LaserFragment.fn_934.locals.find? (·.name == "$lhs340") =
    some ⟨"$lhs340",(.int .w8 .unsigned .machine),"$lhs340"⟩ := rfl
theorem post_decl_32 : LaserFragment.fn_934.locals.find? (·.name == "$rhs341") =
    some ⟨"$rhs341",(.int .w8 .unsigned .machine),"$rhs341"⟩ := rfl
theorem post_decl_33 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft342") =
    some ⟨"$shortCircuitLeft342",.bool,"$shortCircuitLeft342"⟩ := rfl
theorem post_decl_34 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult343") =
    some ⟨"$shortCircuitResult343",.bool,"$shortCircuitResult343"⟩ := rfl
theorem post_decl_35 : LaserFragment.fn_934.locals.find? (·.name == "$lhs344") =
    some ⟨"$lhs344",(.int .w8 .unsigned .machine),"$lhs344"⟩ := rfl
theorem post_decl_36 : LaserFragment.fn_934.locals.find? (·.name == "$rhs345") =
    some ⟨"$rhs345",(.int .w8 .unsigned .machine),"$rhs345"⟩ := rfl
theorem post_decl_37 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft346") =
    some ⟨"$shortCircuitLeft346",.bool,"$shortCircuitLeft346"⟩ := rfl
theorem post_decl_38 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult347") =
    some ⟨"$shortCircuitResult347",.bool,"$shortCircuitResult347"⟩ := rfl
theorem post_decl_39 : LaserFragment.fn_934.locals.find? (·.name == "$eagerPredicateArgument348") =
    some ⟨"$eagerPredicateArgument348",(.int .w8 .unsigned .machine),"$eagerPredicateArgument348"⟩ := rfl
theorem post_decl_40 : LaserFragment.fn_934.locals.find? (·.name == "$lhs349") =
    some ⟨"$lhs349",(.int .w8 .unsigned .machine),"$lhs349"⟩ := rfl
theorem post_decl_41 : LaserFragment.fn_934.locals.find? (·.name == "$rhs350") =
    some ⟨"$rhs350",(.int .w8 .unsigned .machine),"$rhs350"⟩ := rfl
theorem post_decl_42 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft351") =
    some ⟨"$shortCircuitLeft351",.bool,"$shortCircuitLeft351"⟩ := rfl
theorem post_decl_43 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult352") =
    some ⟨"$shortCircuitResult352",.bool,"$shortCircuitResult352"⟩ := rfl
theorem post_decl_44 : LaserFragment.fn_934.locals.find? (·.name == "$lhs353") =
    some ⟨"$lhs353",(.int .w8 .unsigned .machine),"$lhs353"⟩ := rfl
theorem post_decl_45 : LaserFragment.fn_934.locals.find? (·.name == "$rhs354") =
    some ⟨"$rhs354",(.int .w8 .unsigned .machine),"$rhs354"⟩ := rfl
theorem post_decl_46 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft355") =
    some ⟨"$shortCircuitLeft355",.bool,"$shortCircuitLeft355"⟩ := rfl
theorem post_decl_47 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult356") =
    some ⟨"$shortCircuitResult356",.bool,"$shortCircuitResult356"⟩ := rfl
theorem post_decl_48 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft357") =
    some ⟨"$equalityLeft357",(.int .w8 .unsigned .machine),"$equalityLeft357"⟩ := rfl
theorem post_decl_49 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight358") =
    some ⟨"$equalityRight358",(.int .w8 .unsigned .machine),"$equalityRight358"⟩ := rfl
theorem post_decl_50 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft359") =
    some ⟨"$shortCircuitLeft359",.bool,"$shortCircuitLeft359"⟩ := rfl
theorem post_decl_51 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult360") =
    some ⟨"$shortCircuitResult360",.bool,"$shortCircuitResult360"⟩ := rfl
theorem post_decl_52 : LaserFragment.fn_934.locals.find? (·.name == "$callArgument361") =
    some ⟨"$callArgument361",(.int .w64 .unsigned .size),"$callArgument361"⟩ := rfl
theorem post_decl_53 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft363") =
    some ⟨"$equalityLeft363",(.int .w8 .unsigned .machine),"$equalityLeft363"⟩ := rfl
theorem post_decl_54 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight364") =
    some ⟨"$equalityRight364",(.int .w8 .unsigned .machine),"$equalityRight364"⟩ := rfl
theorem post_decl_55 : LaserFragment.fn_934.locals.find? (·.name == "$assignmentRhs365") =
    some ⟨"$assignmentRhs365",(.int .w32 .unsigned .machine),"$assignmentRhs365"⟩ := rfl
theorem post_decl_56 : LaserFragment.fn_934.locals.find? (·.name == "kind@1773") =
    some ⟨"kind@1773",(.int .w32 .unsigned .machine),"kind@1773"⟩ := rfl

theorem sub_eval (x y : Nat) (small : x < 2^64) (ordered : y ≤ x) :
    evalBinary .sub .unsigned (u64 x) (u64 y) = .ok (u64 (x-y)) := by
  unfold u64
  rw [unsigned_sub .w64,ofNat64_sub x y small ordered]

theorem byte_eq (x y : Nat) (hx : x < 256) (hy : y < 256) :
    evalBinary .eq .unsigned (u8 x) (u8 y) = .ok (.bool (decide (x=y))) := by
  simp [u8,Width.bits,unsigned_eq .w8,bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy]

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
