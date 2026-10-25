import Validator.Showcase.LexerCore.ColumnArithmetic
import Validator.Showcase.LexerCore.Rules.PureIf
import Validator.Showcase.LexerCore.Rules.SizeInt

/-!
[inferred] The computed column fits u32 under the source bound, so the actual
conditional conversion and unwrap guard both succeed.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked diagnostic conversion and unwrap.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Column
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def castEnv (begin base : Nat) : Symbolic.Env := ("$optionPayload31",u32 (begin-base+1))::arithmeticEnv begin base

def conversionEnv (begin base : Nat) : Symbolic.Env :=
  ("$receiver33",u32 (begin-base+1))::("$receiver32",.bool true)::castEnv begin base

def outputEnv (begin base : Nat) : Symbolic.Env :=
  ("bad_col@1360",u32 (begin-base+1))::("$assignmentRhs34",u32 (begin-base+1))::conversionEnv begin base

 theorem conversion_exec (locals : List Local) (decls : Declarations locals) (begin base : Nat)
    (bound : begin ≤ 16777214) :
    Symbolic.exec locals keep Symbolic.noLengths (arithmeticEnv begin base) conversion = .ok (conversionEnv begin base,none) := by
  let col := begin-base+1
  have small : col < 2^64 := by dsimp [col]; omega
  have lower : (0 : Int) ≤ (col : Int) := by omega
  have upper : (col : Int) ≤ 4294967295 := by dsimp [col]; omega
  have asInt : Value.asInt .unsigned (u64 col) = .ok (Int.ofNat col) := size_as_int col small
  have range (env : Symbolic.Env) (read : Symbolic.read env "$conversionArg30" = .ok (u64 col)) :
      Symbolic.eval env Symbolic.noLengths (.inRange .unsigned (.local "$conversionArg30") 0 4294967295) = .ok (.bool true) := by
    simp only [Symbolic.eval,read,Bind.bind,Except.bind,asInt]
    simp [lower,upper,Pure.pure,Except.pure]
  have payload : Symbolic.exec locals keep Symbolic.noLengths (arithmeticEnv begin base)
      (.assign "$optionPayload31" (.cast .w32 .unsigned (.local "$conversionArg30"))) = .ok (castEnv begin base,none) := by
    apply Symbolic.pure_assign (value := u32 col)
    · have read : Symbolic.read (arithmeticEnv begin base) "$conversionArg30" = .ok (u64 col) := by
        simp [Symbolic.read,arithmeticEnv,valueEnv,col,Option.toExcept]
      simp only [Symbolic.eval,read,Bind.bind,Except.bind,asInt]
      rfl
    · exact decls.payload31
    · decide
    · rfl
  have selected : Symbolic.exec locals keep Symbolic.noLengths (arithmeticEnv begin base)
      (.ite .skip (.inRange .unsigned (.local "$conversionArg30") 0 4294967295)
        (.assign "$optionPayload31" (.cast .w32 .unsigned (.local "$conversionArg30"))) .skip) = .ok (castEnv begin base,none) :=
    Symbolic.pure_if_true (range _ (by simp [Symbolic.read,arithmeticEnv,valueEnv,col,Option.toExcept])) payload
  let env32 : Symbolic.Env := ("$receiver32",.bool true)::castEnv begin base
  have receiver32 : Symbolic.exec locals keep Symbolic.noLengths (castEnv begin base)
      (.assign "$receiver32" (.inRange .unsigned (.local "$conversionArg30") 0 4294967295)) = .ok (env32,none) := by
    apply Symbolic.pure_assign (value := .bool true)
    · exact range _ (by simp [Symbolic.read,castEnv,arithmeticEnv,valueEnv,col,Option.toExcept])
    · exact decls.receiver32
    · decide
    · rfl
  have receiver33 : Symbolic.exec locals keep Symbolic.noLengths env32
      (.assign "$receiver33" (.local "$optionPayload31")) = .ok (conversionEnv begin base,none) := by
    apply Symbolic.pure_assign (value := u32 col)
    · rfl
    · exact decls.receiver33
    · decide
    · rfl
  rw [conversion_shape]
  exact Symbolic.pure_seq selected (Symbolic.pure_seq receiver32 receiver33)

 theorem write_exec (locals : List Local) (decls : Declarations locals) (begin base : Nat) :
    Symbolic.exec locals keep Symbolic.noLengths (conversionEnv begin base) writeColumn = .ok (outputEnv begin base,none) := by
  have guard : Symbolic.exec locals keep Symbolic.noLengths (conversionEnv begin base)
      (.guard (.local "$receiver32") ⟨"lexer.lsr",72,15,[]⟩ "E_UNWRAP_NONE") = .ok (conversionEnv begin base,none) :=
    Symbolic.pure_guard rfl
  let env34 : Symbolic.Env := ("$assignmentRhs34",u32 (begin-base+1))::conversionEnv begin base
  have rhs : Symbolic.exec locals keep Symbolic.noLengths (conversionEnv begin base)
      (.assign "$assignmentRhs34" (.local "$receiver33")) = .ok (env34,none) :=
    Symbolic.pure_assign rfl decls.rhs34 (by decide) rfl
  have bad : Symbolic.exec locals keep Symbolic.noLengths env34
      (.assign "bad_col@1360" (.local "$assignmentRhs34")) = .ok (outputEnv begin base,none) :=
    Symbolic.pure_assign rfl decls.bad (by decide) rfl
  rw [write_shape]
  exact Symbolic.pure_seq guard (Symbolic.pure_seq rhs bad)

 theorem column_exec (locals : List Local) (decls : Declarations locals) (begin base : Nat)
    (ordered : base ≤ begin) (bound : begin ≤ 16777214) :
    Symbolic.exec locals keep Symbolic.noLengths (inputEnv begin base) bodyLeftTail = .ok (outputEnv begin base,none) := by
  rw [body_shape]
  exact Symbolic.pure_seq (arithmetic_exec locals decls begin base ordered bound)
    (Symbolic.pure_seq (conversion_exec locals decls begin base bound) (write_exec locals decls begin base))

#print axioms conversion_exec
#print axioms write_exec
#print axioms column_exec
end Validator.Showcase.FragmentV1.Lexer.Scan.Column
