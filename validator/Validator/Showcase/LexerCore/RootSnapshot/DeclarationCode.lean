import Validator.Showcase.LexerCore.RootSnapshot.Scalar
import Validator.Showcase.LexerCore.RootSnapshot.DeclarationSyntax

/-! [observed] Scalar certificates for the frozen short-circuit declaration test.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — do not evaluate the declaration call on a skipped branch.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def declFlag (depth indent : Nat) : Bool := decide (0 < depth ∧ indent = 0)
def declEnv0 (depth indent : Nat) : Env := [("s@5117.depth",u64 depth),("indent@6095",u64 indent)]
def declEnvA (depth indent : Nat) : Env :=
  [("$shortCircuitResult116",.bool (decide (0 < depth))),("$shortCircuitLeft115",.bool (decide (0 < depth))),
    ("$rhs114",u64 0),("$lhs113",u64 depth)] ++ declEnv0 depth indent
def declEnvB (depth indent : Nat) : Env :=
  if 0 < depth then [("$shortCircuitLeft119",.bool (decide (indent = 0))),
    ("$shortCircuitResult116",.bool (decide (indent = 0))),("$equalityRight118",u64 0),
    ("$equalityLeft117",u64 indent)] ++ declEnvA depth indent
  else ("$shortCircuitLeft119",.bool false)::declEnvA depth indent
def declEnvC (depth indent : Nat) : Env :=
  ("$shortCircuitResult120",.bool (declFlag depth indent))::declEnvB depth indent

theorem decl_a_exec (depth indent : Nat) (bound : depth < 2^64) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (declEnv0 depth indent) declA =
      .ok (declEnvA depth indent,none) := by
  simp [declA,declPrep,declaration,snapshot,right,left,lineTail,body,outer,LaserFragment.fn_935,LaserFragment.stmt_935_0,
    Symbolic.exec,Symbolic.eval,Symbolic.read,declEnv0,declEnvA,keep,LexState.names,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits,
    CoreRules.unsigned_gt,Nat.mod_eq_of_lt bound]

theorem decl_b_exec (depth indent : Nat) (bound : indent < 2^64) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (declEnvA depth indent) declB =
      .ok (declEnvB depth indent,none) := by
  by_cases active : 0 < depth <;>
    simp [declB,declPrep,declaration,snapshot,right,left,lineTail,body,outer,LaserFragment.fn_935,LaserFragment.stmt_935_0,
      Symbolic.exec,Symbolic.eval,Symbolic.read,declEnv0,declEnvA,declEnvB,keep,LexState.names,u64,Ty.accepts,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits,
      CoreRules.unsigned_eq,CoreRules.bits_beq,Nat.mod_eq_of_lt bound,Value.asBool,active]
  all_goals
    constructor
    · intro eq
      have values := congrArg BitVec.toNat eq
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,BitVec.toNat_zero] using values
    · intro eq
      subst indent
      rfl

theorem decl_c_exec (depth indent : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (declEnvB depth indent) declC =
      .ok (declEnvC depth indent,none) := by
  by_cases active : 0 < depth <;>
    simp [declC,declPrep,declaration,snapshot,right,left,lineTail,body,outer,LaserFragment.fn_935,LaserFragment.stmt_935_0,
      Symbolic.exec,Symbolic.eval,Symbolic.read,declEnv0,declEnvA,declEnvB,declEnvC,declFlag,keep,LexState.names,
      Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,active]

theorem decl_c_reads (depth indent : Nat) :
    Symbolic.read (declEnvC depth indent) "$shortCircuitLeft119" = .ok (.bool (declFlag depth indent)) ∧
    Symbolic.read (declEnvC depth indent) "$shortCircuitResult120" = .ok (.bool (declFlag depth indent)) := by
  by_cases active : 0 < depth <;>
    simp [declEnvC,declEnvB,declEnvA,declEnv0,declFlag,Symbolic.read,Option.toExcept,active]

def declArgsEnv (begin finish : Nat) : Env := [("pos@5780",u64 begin),("end@5725",u64 finish)]
def declArgsAfter (begin finish : Nat) : Env :=
  [("$callArgument122",u64 finish),("$callArgument121",u64 begin)] ++ declArgsEnv begin finish

theorem decl_args_exec (begin finish : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (declArgsEnv begin finish) declArgs =
      .ok (declArgsAfter begin finish,none) := by
  simp [declArgs,declD,declPrep,declaration,snapshot,right,left,lineTail,body,outer,LaserFragment.fn_935,LaserFragment.stmt_935_0,
    Symbolic.exec,Symbolic.eval,Symbolic.read,declArgsEnv,declArgsAfter,keep,LexState.names,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

theorem decl_result_exec (b : Bool) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths [("$callResult123",.bool b)] declResult =
      .ok ([("$shortCircuitResult120",.bool b),("$callResult123",.bool b)],none) := by
  rw [decl_result_shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,keep,LexState.names,LaserFragment.fn_935,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms decl_b_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
