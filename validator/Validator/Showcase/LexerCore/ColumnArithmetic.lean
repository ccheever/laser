import Validator.Showcase.LexerCore.ColumnCode
import Validator.Showcase.LexerCore.Rules.PureCertificates

/-!
[inferred] The two size guards are justified from base ≤ cursor and the source
bound. Small certificates isolate subtraction and addition kernel proofs.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — nonwrapping diagnostic-column arithmetic.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Column
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def inputEnv (begin base : Nat) : Symbolic.Env := [("$lhs26",u64 begin),("$rhs27",u64 base)]
def differenceEnv (begin base : Nat) : Symbolic.Env := ("$lhs28",u64 (begin-base))::inputEnv begin base
def addEnv (begin base : Nat) : Symbolic.Env := ("$rhs29",u64 1)::differenceEnv begin base
def valueEnv (begin base : Nat) : Symbolic.Env := ("$conversionArg30",u64 (begin-base+1))::addEnv begin base
def arithmeticEnv (begin base : Nat) : Symbolic.Env := ("$optionPayload31",u32 0)::valueEnv begin base

 theorem arithmetic_exec (locals : List Local) (decls : Declarations locals) (begin base : Nat)
    (ordered : base ≤ begin) (bound : begin ≤ 16777214) :
    Symbolic.exec locals keep Symbolic.noLengths (inputEnv begin base) arithmetic =
      .ok (arithmeticEnv begin base,none) := by
  have subSafe := safe_size_sub begin base ordered (by omega)
  have addSafe := safe_size_add (begin-base) 1 (by omega)
  have subBits := ofNat64_sub begin base (by omega) ordered
  have guard0 : Symbolic.exec locals keep Symbolic.noLengths (inputEnv begin base)
      (.guard (.safe .sub .unsigned (.local "$lhs26") (.local "$rhs27") 0 9007199254740991)
        ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW") = .ok (inputEnv begin base,none) := by
    apply Symbolic.pure_guard
    simpa [Symbolic.eval,Symbolic.read,inputEnv,u64,Except.map,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure] using congrArg (fun x => x.map Value.bool) subSafe
  have difference : Symbolic.exec locals keep Symbolic.noLengths (inputEnv begin base)
      (.assign "$lhs28" (.binary .sub .unsigned (.local "$lhs26") (.local "$rhs27"))) = .ok (differenceEnv begin base,none) := by
    apply Symbolic.pure_assign (value := u64 (begin-base))
    · simp [Symbolic.eval,Symbolic.read,inputEnv,u64,unsigned_sub,Width.bits,subBits,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · exact decls.lhs28
    · decide
    · rfl
  have one : Symbolic.exec locals keep Symbolic.noLengths (differenceEnv begin base)
      (.assign "$rhs29" (.lit (u64 1))) = .ok (addEnv begin base,none) := by
    exact Symbolic.pure_assign rfl decls.rhs29 (by decide) rfl
  have guard1 : Symbolic.exec locals keep Symbolic.noLengths (addEnv begin base)
      (.guard (.safe .add .unsigned (.local "$lhs28") (.local "$rhs29") 0 9007199254740991)
        ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW") = .ok (addEnv begin base,none) := by
    apply Symbolic.pure_guard
    simpa [Symbolic.eval,Symbolic.read,addEnv,differenceEnv,inputEnv,u64,Except.map,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure] using congrArg (fun x => x.map Value.bool) addSafe
  have value : Symbolic.exec locals keep Symbolic.noLengths (addEnv begin base)
      (.assign "$conversionArg30" (.binary .add .unsigned (.local "$lhs28") (.local "$rhs29"))) = .ok (valueEnv begin base,none) := by
    apply Symbolic.pure_assign (value := u64 (begin-base+1))
    · simp [Symbolic.eval,Symbolic.read,addEnv,differenceEnv,inputEnv,u64,unsigned_add,Width.bits,←BitVec.ofNat_add,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · exact decls.arg30
    · decide
    · rfl
  have zero : Symbolic.exec locals keep Symbolic.noLengths (valueEnv begin base)
      (.assign "$optionPayload31" (.lit (u32 0))) = .ok (arithmeticEnv begin base,none) := by
    exact Symbolic.pure_assign rfl decls.payload31 (by decide) rfl
  rw [arithmetic_shape]
  exact Symbolic.pure_seq (Symbolic.pure_seq guard0 (Symbolic.pure_seq difference one))
    (Symbolic.pure_seq guard1 (Symbolic.pure_seq value zero))

#print axioms arithmetic_exec
end Validator.Showcase.FragmentV1.Lexer.Scan.Column
