import Validator.Showcase.LexerCore.RootStructural.Execution

/-! [observed] Guarded newline arguments are copied from the frozen root tree.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked column arithmetic at the structural newline.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def nlArgs : Stmt := left newlineYes
def nlSub : Stmt := left (right newlineYes)
def nlGuard : Stmt := left (right (right newlineYes))
def nlCol : Stmt := left (right (right (right newlineYes)))
def nlCall : Stmt := right (right (right (right newlineYes)))
theorem nl_shape : newlineYes = .seq nlArgs (.seq nlSub (.seq nlGuard (.seq nlCol nlCall))) := rfl
theorem nlGuard_shape : nlGuard = .guard (.safe .add .unsigned (.local "$lhs316") (.local "$rhs317")
    0 9007199254740991) ⟨"lexer.lsr",315,33,[]⟩ "E_OVERFLOW" := rfl
theorem nlCall_shape : nlCall = .call [] "emit" [.buffer "toks",.value (.local "$callArgument311"),
    .value (.local "$callArgument312"),.value (.local "$callArgument313"),.value (.local "$callArgument318"),
    .inout (LexState.names "s@5117")] ⟨"lexer.lsr",315,9,[]⟩ := rfl

def nlEnv0 (base finish : Nat) : Env := [("end@5725",u64 finish),("s@5117.base",u64 base)]
def nlEnv1 (base finish : Nat) : Env := [("$rhs315",u64 base),("$lhs314",u64 finish),
  ("$callArgument313",u64 finish),("$callArgument312",u64 finish),("$callArgument311",u32 6)] ++ nlEnv0 base finish
def nlEnv2 (base finish : Nat) : Env := [("$rhs317",u64 1),("$lhs316",u64 (finish-base))] ++ nlEnv1 base finish
def nlEnv4 (base finish : Nat) : Env := ("$callArgument318",u64 (finish-base+1))::nlEnv2 base finish

theorem nl_args_exec (base finish : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (nlEnv0 base finish) nlArgs =
      .ok (nlEnv1 base finish,none) := by
  simp [nlArgs,newlineYes,newline,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
    nlEnv0,nlEnv1,keep,u64,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    BEq.beq,instBEqWidth.beq,Width.bits]

theorem nl_sub_exec (base finish : Nat) (ordered : base ≤ finish) (bound : finish ≤ 16777214) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (nlEnv1 base finish) nlSub =
      .ok (nlEnv2 base finish,none) := by
  have safe := CoreRules.safe_size_sub finish base ordered (by omega)
  have sub : evalBinary .sub .unsigned (u64 finish) (u64 base) = .ok (u64 (finish-base)) := by
    simp only [u64,CoreRules.unsigned_sub]
    rw [CoreRules.ofNat64_sub finish base (by omega) ordered]
  dsimp only [u64] at sub
  simp [nlSub,newlineYes,newline,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
    nlEnv1,nlEnv2,nlEnv0,keep,u64,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    BEq.beq,instBEqWidth.beq,Width.bits,safe,sub,Value.asBool]

theorem scalar_guard_exec (truth : Symbolic.eval env lengths expr = .ok (.bool true)) :
    Symbolic.exec locals readonly lengths env (.guard expr site code) = .ok (env,none) := by
  simp only [Symbolic.exec,truth,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,↓reduceIte]

theorem nl_guard_exec (base finish : Nat) (bound : finish ≤ 16777214) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (nlEnv2 base finish) nlGuard =
      .ok (nlEnv2 base finish,none) := by
  have leftRead : Symbolic.read (nlEnv2 base finish) "$lhs316" = .ok (u64 (finish-base)) := by
    simp [nlEnv2,sym_read_cons]
  have rightRead : Symbolic.read (nlEnv2 base finish) "$rhs317" = .ok (u64 1) := by rfl
  have evaluated : Symbolic.eval (nlEnv2 base finish) Symbolic.noLengths
      (.safe .add .unsigned (.local "$lhs316") (.local "$rhs317") 0 9007199254740991) = .ok (.bool true) := by
    simp only [Symbolic.eval,leftRead,rightRead,Bind.bind,Except.bind]
    dsimp only [u64]
    rw [CoreRules.safe_size_add (finish-base) 1 (by omega)]
    rfl
  rw [nlGuard_shape]
  exact scalar_guard_exec evaluated

theorem nl_col_exec (base finish : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (nlEnv2 base finish) nlCol =
      .ok (nlEnv4 base finish,none) := by
  have sum : evalBinary .add .unsigned (u64 (finish-base)) (u64 1) = .ok (u64 (finish-base+1)) := by
    simp only [u64,CoreRules.unsigned_add]
    rw [← BitVec.ofNat_add]
  dsimp only [u64] at sum
  simp [nlCol,newlineYes,newline,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
    nlEnv1,nlEnv2,nlEnv4,nlEnv0,keep,u64,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    BEq.beq,instBEqWidth.beq,Width.bits,sum,Value.asBool]

def nlPrepEnv (depth : Nat) : Env := [("$equalityRight310",u64 0),("$equalityLeft309",u64 depth),("s@5117.depth",u64 depth)]
theorem nl_prep_exec (depth : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths [("s@5117.depth",u64 depth)] newlinePrep =
      .ok (nlPrepEnv depth,none) := by
  simp [newlinePrep,newline,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,
    nlPrepEnv,keep,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    BEq.beq,instBEqWidth.beq,Width.bits]

theorem nl_prep_test (depth : Nat) (bound : depth < 2^64) :
    Symbolic.eval (nlPrepEnv depth) Symbolic.noLengths newlineCond = .ok (.bool (decide (depth = 0))) := by
  simp [newlineCond,newline,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Symbolic.eval,Symbolic.read,
    nlPrepEnv,u64,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    CoreRules.unsigned_eq,CoreRules.bits_beq,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,Value.asBool]

#print axioms nl_sub_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
