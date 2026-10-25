import Validator.Showcase.LexerCore.RootEof.ReadyState
import Validator.Showcase.LexerCore.Rules.Pure
import Validator.Showcase.LexerCore.Rules.Arithmetic

/-!
[observed] These are projections of the frozen EOF conditional and range loop.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact frozen EOF subtrees.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def preparation : Stmt := match eof with | .ite p _ _ _ => p | _ => .skip
def test : Expr := match eof with | .ite _ e _ _ => e | _ => .lit (.bool false)
def success : Stmt := match eof with | .ite _ _ yes _ => yes | _ => .skip
def lead : Stmt := left success
def tail : Stmt := right success
def cursorSetup : Stmt := left (left tail)
def dedents : Stmt := left (right (left tail))
def eofKind : Stmt := right (right (left tail))
def last : Stmt := right tail
def loopPrep : Stmt := match dedents with | .while p _ _ _ => p | _ => .skip
def loopTest : Expr := match dedents with | .while _ e _ _ => e | _ => .lit (.bool false)
def loopAnn : LoopAnn := match dedents with | .while _ _ ann _ => ann | _ => annotation
def loopBody : Stmt := match dedents with | .while _ _ _ b => b | _ => .skip
def args : Stmt := left loopBody
def argCol : Stmt := left (right loopBody)
def call : Stmt := left (right (right loopBody))
def increment : Stmt := right (right (right loopBody))
def lastArgs : Stmt := left last
def lastCol : Stmt := left (right last)
def lastCall : Stmt := right (right last)

theorem eof_shape : eof = .ite preparation test success .skip := rfl
theorem success_shape : success = .seq lead (.seq (.seq cursorSetup (.seq dedents eofKind)) last) := rfl
theorem body_shape : loopBody = .seq args (.seq argCol (.seq call increment)) := rfl
theorem last_shape : last = .seq lastArgs (.seq lastCol lastCall) := rfl
theorem dedents_shape : dedents = .while loopPrep loopTest loopAnn loopBody := rfl

theorem prep_shape : preparation = .seq
  (.assign "$equalityLeft320" (.local "s@5117.nref"))
  (.assign "$equalityRight321" (.lit (u64 0))) := rfl
theorem test_shape : test = .andThen (.lit (.bool true))
  (.binary .eq .unsigned (.local "$equalityLeft320") (.local "$equalityRight321")) := rfl

theorem lead_shape : lead = .seq
  (.seq (.assign "$compoundPlace322" (.local "s@5117.line"))
    (.seq (.assign "$assignmentRhs323" (.lit (u32 1)))
      (.guard (.safe .add .unsigned (.local "$compoundPlace322") (.local "$assignmentRhs323") 0 4294967295)
        ⟨"lexer.lsr",321,5,[]⟩ "E_OVERFLOW")))
  (.seq (.seq (.assign "s@5117.line" (.binary .add .unsigned (.local "$compoundPlace322") (.local "$assignmentRhs323")))
    (.assign "$rangeStart324" (.lit (u64 1))))
    (.seq (.assign "$rangeEnd325" (.local "count@5214"))
      (.assign "j@8779" (.local "$rangeStart324")))) := rfl

theorem args_shape : args = .seq (.assign "$callArgument327" (.lit (u32 8)))
  (.seq (.assign "$callArgument328" (.local "n@4773"))
    (.assign "$callArgument329" (.local "n@4773"))) := rfl
theorem col_shape : argCol = .assign "$callArgument330" (.lit (u64 1)) := rfl
theorem call_shape : call = .call [] "emit" [.buffer "toks",.value (.local "$callArgument327"),
  .value (.local "$callArgument328"),.value (.local "$callArgument329"),.value (.local "$callArgument330"),
  .inout (LexState.names "s@5117")] ⟨"lexer.lsr",323,7,[]⟩ := rfl
theorem increment_shape : increment = .seq
  (.guard (.safe .add .unsigned (.local "$rangeCursor326") (.lit (u64 1)) 0 9007199254740991)
    ⟨"lexer.lsr",322,5,[]⟩ "E_OVERFLOW")
  (.assign "$rangeCursor326" (.binary .add .unsigned (.local "$rangeCursor326") (.lit (u64 1)))) := rfl
theorem cursor_shape : cursorSetup = .assign "$rangeCursor326" (.local "$rangeStart324") := rfl
theorem loop_prep_shape : loopPrep = .assign "j@8779" (.local "$rangeCursor326") := rfl
theorem loop_test_shape : loopTest = .binary .lt .unsigned (.local "$rangeCursor326") (.local "$rangeEnd325") := rfl
theorem last_args_shape : lastArgs = .seq (.assign "$callArgument332" (.local "n@4773"))
  (.assign "$callArgument333" (.local "n@4773")) := rfl
theorem last_col_shape : lastCol = .assign "$callArgument334" (.lit (u64 1)) := rfl
theorem kind_shape : eofKind = .assign "$callArgument331" (.lit (u32 9)) := rfl
theorem last_call_shape : lastCall = .call [] "emit" [.buffer "toks",.value (.local "$callArgument331"),
  .value (.local "$callArgument332"),.value (.local "$callArgument333"),.value (.local "$callArgument334"),
  .inout (LexState.names "s@5117")] ⟨"lexer.lsr",325,5,[]⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
