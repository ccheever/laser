import Validator.Showcase.LexerCore.ScanSplit.Contracts
import Validator.Showcase.LexerCore.Rules.PureCertificates
import Validator.Showcase.LexerCore.Rules.EnvFacts
import Validator.Showcase.LexerCore.Rules.Arithmetic
import Validator.Showcase.LexerCore.ScanLocal

/-!
[observed] Small projections of the frozen commit continuation. Shape proofs
retain the actual assignment/guard tree, including the delayed seen assignment.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — bounded kernel reductions of the frozen IR.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Commit
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def keep : List Name := scanKeep.filter (fun n =>
  n != "s@1319.seen" && n != "s@1319.first" && n != "s@1319.second")

theorem classification_shape : classification =
  .seq
    (.ite (.seq (.assign "$equalityLeft414" (.local "s@1319.seen"))
      (.assign "$equalityRight415" (.lit (u64 0))))
      (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft414") (.local "$equalityRight415")))
      (.seq (.assign "$assignmentRhs416" (.local "kind@1773"))
        (.assign "s@1319.first" (.local "$assignmentRhs416"))) .skip)
    (.ite (.seq (.assign "$equalityLeft417" (.local "s@1319.seen"))
      (.assign "$equalityRight418" (.lit (u64 1))))
      (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft417") (.local "$equalityRight418")))
      (.seq (.assign "$assignmentRhs419" (.local "kind@1773"))
        (.assign "s@1319.second" (.local "$assignmentRhs419"))) .skip) := rfl

theorem increment_shape : increment =
  .seq (.assign "$compoundPlace420" (.local "s@1319.seen"))
    (.seq (.assign "$assignmentRhs421" (.lit (u64 1)))
      (.guard (.safe .add .unsigned (.local "$compoundPlace420") (.local "$assignmentRhs421")
        0 9007199254740991) ⟨"lexer.lsr",184,5,[]⟩ "E_OVERFLOW")) := rfl

def emitSetup : Stmt := match emission with | .seq setup _ => setup | _ => .skip
def emitColumn : Stmt := match emission with | .seq _ column => column | _ => .skip

theorem emission_shape : emission = .seq emitSetup emitColumn := rfl

theorem emitSetup_shape : emitSetup =
  .seq
    (.seq (.assign "s@1319.seen" (.binary .add .unsigned (.local "$compoundPlace420") (.local "$assignmentRhs421")))
      (.seq (.assign "$callArgument422" (.local "kind@1773")) (.assign "$callArgument423" (.local "begin@1610"))))
    (.seq (.assign "$callArgument424" (.local "i@1393"))
      (.seq (.assign "$lhs425" (.local "begin@1610")) (.assign "$rhs426" (.local "s@1319.base")))) := rfl

def columnArithmetic : Stmt := match emitColumn with
  | .seq sub (.seq guard (.seq add _)) => .seq sub (.seq guard add)
  | _ => .skip

theorem emitColumn_shape : emitColumn =
  .seq
    (.seq (.guard (.safe .sub .unsigned (.local "$lhs425") (.local "$rhs426") 0 9007199254740991)
        ⟨"lexer.lsr",185,32,[]⟩ "E_OVERFLOW")
      (.seq (.assign "$lhs427" (.binary .sub .unsigned (.local "$lhs425") (.local "$rhs426")))
        (.assign "$rhs428" (.lit (u64 1)))))
    (.seq (.guard (.safe .add .unsigned (.local "$lhs427") (.local "$rhs428") 0 9007199254740991)
        ⟨"lexer.lsr",185,32,[]⟩ "E_OVERFLOW")
      (.seq (.assign "$callArgument429" (.binary .add .unsigned (.local "$lhs427") (.local "$rhs428")))
        emissionStatement)) := rfl

theorem columnArithmetic_shape : columnArithmetic =
  .seq
    (.seq (.guard (.safe .sub .unsigned (.local "$lhs425") (.local "$rhs426") 0 9007199254740991)
        ⟨"lexer.lsr",185,32,[]⟩ "E_OVERFLOW")
      (.seq (.assign "$lhs427" (.binary .sub .unsigned (.local "$lhs425") (.local "$rhs426")))
        (.assign "$rhs428" (.lit (u64 1)))))
    (.seq (.guard (.safe .add .unsigned (.local "$lhs427") (.local "$rhs428") 0 9007199254740991)
        ⟨"lexer.lsr",185,32,[]⟩ "E_OVERFLOW")
      (.assign "$callArgument429" (.binary .add .unsigned (.local "$lhs427") (.local "$rhs428")))) := rfl

@[simp] theorem decl_0 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft414")) =
    some ⟨"$equalityLeft414",(.int .w64 .unsigned .size),"$equalityLeft414"⟩ := rfl
@[simp] theorem decl_1 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight415")) =
    some ⟨"$equalityRight415",(.int .w64 .unsigned .size),"$equalityRight415"⟩ := rfl
@[simp] theorem decl_2 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs416")) =
    some ⟨"$assignmentRhs416",(.int .w32 .unsigned .machine),"$assignmentRhs416"⟩ := rfl
@[simp] theorem decl_3 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "s@1319.first")) =
    some ⟨"s@1319.first",(.int .w32 .unsigned .machine),"s@1319"⟩ := rfl
@[simp] theorem decl_4 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft417")) =
    some ⟨"$equalityLeft417",(.int .w64 .unsigned .size),"$equalityLeft417"⟩ := rfl
@[simp] theorem decl_5 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight418")) =
    some ⟨"$equalityRight418",(.int .w64 .unsigned .size),"$equalityRight418"⟩ := rfl
@[simp] theorem decl_6 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs419")) =
    some ⟨"$assignmentRhs419",(.int .w32 .unsigned .machine),"$assignmentRhs419"⟩ := rfl
@[simp] theorem decl_7 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "s@1319.second")) =
    some ⟨"s@1319.second",(.int .w32 .unsigned .machine),"s@1319"⟩ := rfl
@[simp] theorem decl_8 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$compoundPlace420")) =
    some ⟨"$compoundPlace420",(.int .w64 .unsigned .size),"$compoundPlace420"⟩ := rfl
@[simp] theorem decl_9 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs421")) =
    some ⟨"$assignmentRhs421",(.int .w64 .unsigned .size),"$assignmentRhs421"⟩ := rfl
@[simp] theorem decl_10 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "s@1319.seen")) =
    some ⟨"s@1319.seen",(.int .w64 .unsigned .size),"s@1319"⟩ := rfl
@[simp] theorem decl_11 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument422")) =
    some ⟨"$callArgument422",(.int .w32 .unsigned .machine),"$callArgument422"⟩ := rfl
@[simp] theorem decl_12 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument423")) =
    some ⟨"$callArgument423",(.int .w64 .unsigned .size),"$callArgument423"⟩ := rfl
@[simp] theorem decl_13 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument424")) =
    some ⟨"$callArgument424",(.int .w64 .unsigned .size),"$callArgument424"⟩ := rfl
@[simp] theorem decl_14 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs425")) =
    some ⟨"$lhs425",(.int .w64 .unsigned .size),"$lhs425"⟩ := rfl
@[simp] theorem decl_15 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs426")) =
    some ⟨"$rhs426",(.int .w64 .unsigned .size),"$rhs426"⟩ := rfl
@[simp] theorem decl_16 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs427")) =
    some ⟨"$lhs427",(.int .w64 .unsigned .size),"$lhs427"⟩ := rfl
@[simp] theorem decl_17 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs428")) =
    some ⟨"$rhs428",(.int .w64 .unsigned .size),"$rhs428"⟩ := rfl
@[simp] theorem decl_18 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$callArgument429")) =
    some ⟨"$callArgument429",(.int .w64 .unsigned .size),"$callArgument429"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Commit
