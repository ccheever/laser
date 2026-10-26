import S4Shape.V2.RootMemory.RootEmitPair

-- @ref LLP 0002.003#118-s4-the-route — literal structural-newline subtrees retain both arithmetic guards.
namespace S4Shape.V2.RootMemory.NewlineCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def newline : Stmt := right AttributeCode.success
def prep : Stmt := match newline with | .ite p _ _ _ => p | _ => .skip
def test : Expr := match newline with | .ite _ e _ _ => e | _ => .lit (.bool false)
def yes : Stmt := match newline with | .ite _ _ s _ => s | _ => .skip
def args : Stmt := left yes
def sub : Stmt := left (right yes)
def guard : Stmt := left (right (right yes))
def col : Stmt := left (right (right (right yes)))
def call : Stmt := right (right (right (right yes)))
def column : Expr := .binary .add .unsigned
  (.binary .sub .unsigned (.local "end@5725") (.local "s@5117.base")) (.lit (u64 1))

theorem newline_shape : newline = .ite prep test yes .skip := rfl
theorem yes_shape : yes = .seq args (.seq sub (.seq guard (.seq col call))) := rfl
theorem prep_shape : prep = .seq .skip .skip := rfl
theorem test_shape : test = .binary .eq .unsigned (.local "s@5117.depth") (.lit (u64 0)) := rfl
theorem sub_shape : sub = .seq
  (.guard (.safe .sub .unsigned (.local "end@5725") (.local "s@5117.base") 0 9007199254740991)
    ⟨"lexer.lsr",315,33,[]⟩ "E_OVERFLOW") (.seq .skip .skip) := rfl
theorem guard_shape : guard = .guard
  (.safe .add .unsigned (.binary .sub .unsigned (.local "end@5725") (.local "s@5117.base")) (.lit (u64 1)) 0 9007199254740991)
    ⟨"lexer.lsr",315,33,[]⟩ "E_OVERFLOW" := rfl
theorem call_shape : call = .call [] "emit" [.buffer "toks",.value (.lit (u32 6)),
  .value (.local "end@5725"),.value (.local "end@5725"),.value column,.inout (LexState.names "s@5117")]
    ⟨"lexer.lsr",315,9,[]⟩ := rfl

theorem prep_exec (depth : Nat) : Symbolic.exec shapeRoot.locals keep Symbolic.noLengths
    [("s@5117.depth",u64 depth)] prep = .ok ([("s@5117.depth",u64 depth)],none) := rfl
theorem args_exec (env : Symbolic.Env) : Symbolic.exec shapeRoot.locals keep Symbolic.noLengths
    env args = .ok (env,none) := rfl
theorem col_exec (env : Symbolic.Env) : Symbolic.exec shapeRoot.locals keep Symbolic.noLengths
    env col = .ok (env,none) := rfl

theorem difference (base finish : Nat) (ordered : base ≤ finish) (bound : finish ≤ 16777214) :
    evalBinary .sub .unsigned (u64 finish) (u64 base) = .ok (u64 (finish-base)) := by
  simp only [u64,unsigned_sub]
  rw [ofNat64_sub finish base (by omega) ordered]

theorem sub_exec (base finish : Nat) (ordered : base ≤ finish) (bound : finish ≤ 16777214) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (nlEnv0 base finish) sub = .ok (nlEnv0 base finish,none) := by
  have safe := safe_size_sub finish base ordered (by omega)
  rw [sub_shape]
  have check : Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (nlEnv0 base finish)
      (.guard (.safe .sub .unsigned (.local "end@5725") (.local "s@5117.base") 0 9007199254740991)
        ⟨"lexer.lsr",315,33,[]⟩ "E_OVERFLOW") = .ok (nlEnv0 base finish,none) := by
    apply Symbolic.pure_guard
    simp [Symbolic.eval,Symbolic.read,nlEnv0,u64,safe,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact Symbolic.pure_seq check rfl

theorem guard_exec (base finish : Nat) (ordered : base ≤ finish) (bound : finish ≤ 16777214) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (nlEnv0 base finish) guard = .ok (nlEnv0 base finish,none) := by
  have safe := safe_size_add (finish-base) 1 (by omega)
  have sub := difference base finish ordered bound
  simp only [u64] at sub
  rw [guard_shape]
  apply Symbolic.pure_guard
  simp [Symbolic.eval,Symbolic.read,nlEnv0,u64,sub,safe,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem column_eval (base finish : Nat) (ordered : base ≤ finish) (bound : finish ≤ 16777214) :
    Symbolic.eval (nlEnv0 base finish) Symbolic.noLengths column = .ok (u64 (finish-base+1)) := by
  have sub := difference base finish ordered bound
  have add : evalBinary .add .unsigned (u64 (finish-base)) (u64 1) = .ok (u64 (finish-base+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 (finish-base)) (BitVec.ofNat 64 1)
  simp [column,Symbolic.eval,Symbolic.read,nlEnv0,sub,add,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms sub_exec
#print axioms guard_exec
end S4Shape.V2.RootMemory.NewlineCode
