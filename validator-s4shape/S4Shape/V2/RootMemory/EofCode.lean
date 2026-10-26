import S4Shape.V2.RootMemory.EofPair

-- @ref LLP 0002.003#118-s4-the-route — check the exact literal EOF scalar groups and range annotation.
namespace S4Shape.V2.RootMemory.EofCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def preparation : Stmt := match Stages.eof with | .ite p _ _ _ => p | _ => .skip
def test : Expr := match Stages.eof with | .ite _ e _ _ => e | _ => .lit (.bool false)
def success : Stmt := match Stages.eof with | .ite _ _ s _ => s | _ => .skip
def lead : Stmt := left success
def tail : Stmt := right success
def cursorSetup : Stmt := left (left tail)
def dedents : Stmt := left (right (left tail))
def eofKind : Stmt := right (right (left tail))
def last : Stmt := right tail
def loopPrep : Stmt := match dedents with | .while p _ _ _ => p | _ => .skip
def loopTest : Expr := match dedents with | .while _ e _ _ => e | _ => .lit (.bool false)
def loopAnn : LoopAnn := match dedents with | .while _ _ a _ => a | _ => Stages.annotation
def loopBody : Stmt := match dedents with | .while _ _ _ b => b | _ => .skip
def args : Stmt := left loopBody
def argCol : Stmt := left (right loopBody)
def call : Stmt := left (right (right loopBody))
def increment : Stmt := right (right (right loopBody))
def lastArgs : Stmt := left last
def lastCol : Stmt := left (right last)
def lastCall : Stmt := right (right last)

theorem eof_shape : Stages.eof = .ite preparation test success .skip := rfl
theorem preparation_shape : preparation = .seq .skip .skip := rfl
theorem test_shape : test = .binary .eq .unsigned (.local "s@5117.nref") (.lit (u64 0)) := rfl
theorem success_shape : success = .seq lead (.seq (.seq cursorSetup (.seq dedents eofKind)) last) := rfl
theorem body_shape : loopBody = .seq args (.seq argCol (.seq call increment)) := rfl
theorem last_shape : last = .seq lastArgs (.seq lastCol lastCall) := rfl
theorem dedents_shape : dedents = .while loopPrep loopTest loopAnn loopBody := rfl
theorem args_shape : args = .seq .skip (.seq .skip .skip) := rfl
theorem col_shape : argCol = .skip := rfl
theorem kind_shape : eofKind = .skip := rfl
theorem last_args_shape : lastArgs = .seq .skip .skip := rfl
theorem last_col_shape : lastCol = .skip := rfl
theorem cursor_shape : cursorSetup = .assign "$rangeCursor326" (.lit (u64 1)) := rfl
theorem loop_prep_shape : loopPrep = .skip := rfl
theorem loop_test_shape : loopTest = Eof.loopTest := rfl
theorem increment_shape : increment = Eof.increment := rfl
theorem call_shape : call = .call [] "emit" [.buffer "toks",.value (.lit (u32 8)),
  .value (.local "n@4773"),.value (.local "n@4773"),.value (.lit (u64 1)),
  .inout (LexState.names "s@5117")] ⟨"lexer.lsr",323,7,[]⟩ := rfl
theorem last_call_shape : lastCall = .call [] "emit" [.buffer "toks",.value (.lit (u32 9)),
  .value (.local "n@4773"),.value (.local "n@4773"),.value (.lit (u64 1)),
  .inout (LexState.names "s@5117")] ⟨"lexer.lsr",325,5,[]⟩ := rfl

theorem lead_shape : lead = .seq
  (.seq .skip (.seq .skip
    (.guard (.safe .add .unsigned (.local "s@5117.line") (.lit (u32 1)) 0 4294967295)
      ⟨"lexer.lsr",321,5,[]⟩ "E_OVERFLOW")))
  (.seq (.seq (.assign "s@5117.line" (.binary .add .unsigned (.local "s@5117.line") (.lit (u32 1)))) .skip)
    (.seq (.assign "$rangeEnd325" (.local "count@5214")) .skip)) := rfl

def leadEnv (a : EntryInput) (s : LexState) (count consumed : Nat) : Symbolic.Env :=
  [("$rangeEnd325",u64 count),("s@5117.line",u32 (s.line+1))] ++ Eof.inputs a s count consumed

def loopEnv (a : EntryInput) (s : LexState) (count consumed i : Nat) : Symbolic.Env :=
  [("$rangeCursor326",u64 i),("$rangeEnd325",u64 count)] ++ Eof.inputs a s count consumed

private theorem line_decl : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.line")) =
  some ⟨"s@5117.line",.int .w32 .unsigned .machine,"s@5117"⟩ := rfl
private theorem end_decl : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeEnd325")) =
  some ⟨"$rangeEnd325",.int .w64 .unsigned .size,"$rangeEnd325"⟩ := rfl
private theorem cursor_decl : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeCursor326")) =
  some ⟨"$rangeCursor326",.int .w64 .unsigned .size,"$rangeCursor326"⟩ := rfl
private theorem params : Eof.scalarKeep = ["n@4773","tok_cap@4807"] := rfl

theorem lead_exec (a : EntryInput) (s : LexState) (count consumed : Nat) (line : s.line ≤ 16777214) :
  Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths (Eof.inputs a s count consumed) lead =
    .ok (leadEnv a s count consumed,none) := by
  have safe := Hoare.safe_u32_add s.line 1 (by omega)
  have addition : evalBinary .add .unsigned (u32 s.line) (u32 1) = .ok (u32 (s.line+1)) := by
    simpa only [u32,BitVec.ofNat_add] using unsigned_add .w32 (BitVec.ofNat 32 s.line) (BitVec.ofNat 32 1)
  simp only [u32] at addition
  let env := Eof.inputs a s count consumed
  let afterLine := ("s@5117.line",u32 (s.line+1))::env
  have guard : Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths env
      (.guard (.safe .add .unsigned (.local "s@5117.line") (.lit (u32 1)) 0 4294967295)
        ⟨"lexer.lsr",321,5,[]⟩ "E_OVERFLOW") = .ok (env,none) := by
    apply Symbolic.pure_guard
    simp [env,Eof.inputs,LexState.values,Symbolic.eval,Symbolic.read,u32,safe,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have assigned : Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths env
      (.assign "s@5117.line" (.binary .add .unsigned (.local "s@5117.line") (.lit (u32 1)))) =
      .ok (afterLine,none) := by
    apply Symbolic.pure_assign (value := u32 (s.line+1)) _ line_decl (by rw [params]; decide) rfl
    simp [env,Eof.inputs,LexState.values,Symbolic.eval,Symbolic.read,u32,addition,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have last : Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths afterLine
      (.assign "$rangeEnd325" (.local "count@5214")) = .ok (leadEnv a s count consumed,none) := by
    apply Symbolic.pure_assign (value := u64 count) _ end_decl (by rw [params]; decide) rfl
    simp [afterLine,env,Eof.inputs,LexState.values,Symbolic.eval,Symbolic.read,Option.toExcept]
  rw [lead_shape]
  exact Symbolic.pure_seq (Symbolic.pure_seq rfl (Symbolic.pure_seq rfl guard))
    (Symbolic.pure_seq (Symbolic.pure_seq assigned rfl) (Symbolic.pure_seq last rfl))

theorem cursor_exec (env : Symbolic.Env) :
  Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths env cursorSetup =
    .ok (("$rangeCursor326",u64 1)::env,none) := by
  rw [cursor_shape]
  exact Symbolic.pure_assign rfl cursor_decl (by rw [params]; decide) rfl

theorem increment_exec (env : Symbolic.Env) (i : Nat) (bound : i ≤ 5793) :
  Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
    (("$rangeCursor326",u64 i)::env) increment =
    .ok (("$rangeCursor326",u64 (i+1))::("$rangeCursor326",u64 i)::env,none) := by
  rw [increment_shape,Eof.increment_shape]
  have safe := safe_size_add i 1 (by omega)
  have addition : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
  have guard : Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
      (("$rangeCursor326",u64 i)::env)
      (.guard (.safe .add .unsigned (.local "$rangeCursor326") (.lit (u64 1)) 0 9007199254740991)
        ⟨"lexer.lsr",322,5,[]⟩ "E_OVERFLOW") = .ok (("$rangeCursor326",u64 i)::env,none) := by
    apply Symbolic.pure_guard
    simp [Symbolic.eval,Symbolic.read,u64,safe,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have assigned : Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
      (("$rangeCursor326",u64 i)::env)
      (.assign "$rangeCursor326" (.binary .add .unsigned (.local "$rangeCursor326") (.lit (u64 1)))) =
      .ok (("$rangeCursor326",u64 (i+1))::("$rangeCursor326",u64 i)::env,none) := by
    apply Symbolic.pure_assign (value := u64 (i+1)) _ cursor_decl (by rw [params]; decide) rfl
    simpa [Symbolic.eval,Symbolic.read,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure] using addition
  exact Symbolic.pure_seq guard assigned

#print axioms lead_exec
#print axioms increment_exec
end S4Shape.V2.RootMemory.EofCode
