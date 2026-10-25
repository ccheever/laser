import Validator.Showcase.LexerCore.RootSnapshot.NewlineSyntax
import Validator.Showcase.LexerCore.RootSnapshot.Scalar
import Validator.Showcase.LexerCore.RootStructural.Emission

/-! [observed] The fallback emits a zero-width newline at base, or suppresses it.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual fallback argument preparation and helper call.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def fbA : Stmt := left fallbackNewline
def fbB : Stmt := left (right fallbackNewline)
def fbC : Stmt := left (right (right fallbackNewline))
def fbCall : Stmt := right (right (right fallbackNewline))
def fb0 (base : Nat) : Env := [("s@5117.base",u64 base)]
def fb1 (base : Nat) : Env := [("$callArgument163",u64 base),("$callArgument162",u32 6)]++fb0 base
def fb2 (base : Nat) : Env := ("$callArgument164",u64 base)::fb1 base
def fb3 (base : Nat) : Env := ("$callArgument165",u64 1)::fb2 base

theorem fb_shape : fallbackNewline = .seq fbA (.seq fbB (.seq fbC fbCall)) := rfl
theorem fb_call_shape : fbCall = .call [] "emit" [.buffer "toks",.value (.local "$callArgument162"),
    .value (.local "$callArgument163"),.value (.local "$callArgument164"),.value (.local "$callArgument165"),
    .inout (LexState.names "s@5117")] ⟨"lexer.lsr",239,9,[]⟩ := rfl

theorem fb_a_exec (base : Nat) : Symbolic.exec LaserFragment.fn_935.locals stateKeep noLengths (fb0 base) fbA =
    .ok (fb1 base,none) := by
  change Symbolic.exec _ _ _ _ (.seq (.assign "$callArgument162" (.lit (u32 6)))
    (.assign "$callArgument163" (.local "s@5117.base"))) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,fb0,fb1,stateKeep,LexState.names,LaserFragment.fn_935,
    u64,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]
theorem fb_b_exec (base : Nat) : Symbolic.exec LaserFragment.fn_935.locals stateKeep noLengths (fb1 base) fbB =
    .ok (fb2 base,none) := by
  change Symbolic.exec _ _ _ _ (.assign "$callArgument164" (.local "s@5117.base")) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,fb0,fb1,fb2,stateKeep,LexState.names,LaserFragment.fn_935,
    u64,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]
theorem fb_c_exec (base : Nat) : Symbolic.exec LaserFragment.fn_935.locals stateKeep noLengths (fb2 base) fbC =
    .ok (fb3 base,none) := by
  change Symbolic.exec _ _ _ _ (.assign "$callArgument165" (.lit (u64 1))) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,fb0,fb1,fb2,fb3,stateKeep,LexState.names,LaserFragment.fn_935,
    u64,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
