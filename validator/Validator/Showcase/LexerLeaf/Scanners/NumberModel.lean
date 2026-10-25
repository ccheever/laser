import Validator.Showcase.LexerLeaf.Scanners.NumberLocals
import Validator.Showcase.FragmentV1Rules.CallEval

/-!
[inferred] Mathematical counters track the numeric scanner independently of temporary locals.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric counter bounds and checked arithmetic.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def i64 (x : Int) : Value := .bits .w64 (BitVec.ofInt 64 x)

def numberProtected : List Name := ["begin@4894","end@4907"]
def numberMantissaProtected : List Name := numberProtected ++ ["exponent@5850","order@6244"]

noncomputable def numberExec (readonly : List Name) (a : EntryInput) (m : Mem) :=
  execControl (thresholdReadAtom LaserFragment.fn_938.locals readonly a m "$callArgument40" "$callResult41"
    ⟨"number.lsr",342,15,[]⟩) LaserFragment.fn_938.locals readonly (sourceLengths a)

structure Mantissa where
  pos : Nat
  integerDigits : Nat
  zeros : Nat
  significant : Nat
  fraction : Bool
  comparison : Int

 def mantissaEnv (begin finish : Nat) (s : Mantissa) : Env :=
  [("begin@4894",u64 begin),("end@4907",u64 finish),("pos@5095",u64 s.pos),
    ("integer_digits@4947",u64 s.integerDigits),("zeros@4981",u64 s.zeros),
    ("significant@5006",u64 s.significant),("fraction@5038",.bool s.fraction),
    ("comparison@5065",i64 s.comparison)]

 def Mantissa.Bounded (begin marker : Nat) (s : Mantissa) : Prop :=
  begin ≤ s.pos ∧ s.pos ≤ marker ∧ s.integerDigits ≤ s.pos-begin ∧
    s.zeros ≤ s.pos-begin ∧ s.significant ≤ s.pos-begin ∧ -1 ≤ s.comparison ∧ s.comparison ≤ 1

 def mantissaStep (s : Mantissa) (d threshold : Nat) : Mantissa :=
  if d = 46 then {s with pos := s.pos+1, fraction := true}
  else
    let n := if s.fraction then s.integerDigits else s.integerDigits+1
    if s.significant = 0 ∧ d = 48 then {s with pos := s.pos+1,integerDigits := n,zeros := s.zeros+1}
    else {s with pos := s.pos+1,integerDigits := n, significant := s.significant+1, comparison := if s.comparison = 0 then if d < threshold then -1 else if d > threshold then 1 else 0 else s.comparison}

 theorem mantissa_step_bounded (h : s.Bounded begin marker) (more : s.pos < marker) :
    (mantissaStep s d threshold).Bounded begin marker := by
  rcases h with ⟨h0,h1,h2,h3,h4,h5,h6⟩
  by_cases dot : d = 46
  · simpa only [mantissaStep,if_pos dot,Mantissa.Bounded] using
      (show begin ≤ s.pos+1 ∧ s.pos+1 ≤ marker ∧ s.integerDigits ≤ s.pos+1-begin ∧
        s.zeros ≤ s.pos+1-begin ∧ s.significant ≤ s.pos+1-begin ∧ -1 ≤ s.comparison ∧ s.comparison ≤ 1 by omega)
  · cases hf : s.fraction <;> by_cases hz : s.significant = 0 ∧ d = 48 <;>
      by_cases hc : s.comparison = 0 <;> by_cases hl : d < threshold <;> by_cases hg : d > threshold
    all_goals simp [mantissaStep,dot,hf,hz,hc,hl,hg,Mantissa.Bounded] <;> omega

 theorem pool_of_alloc (pool : Pool a c) (frame : t.frame = c.frame)
    (effect : AllocReadEffect readonly c.frame c.state t.state) : Pool a t := by
  simpa only [Pool,Context,frame,effect.memory,effect.initialized] using pool

 theorem number_exec_sound (c : Config) (source : Source a c) (pool : Pool a c) (live : Live c)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_938.locals) (distinct : CellDistinct c.frame)
    (agree : Agrees c.frame c.state env)
    (run : numberExec readonly a c.state.mem env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      AllocReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env' ∧ ExitStack flow c t :=
  threshold_read_exec_sound c shape distinct source pool agree live.bounds live.fresh live.rank live.ranks run

 theorem eval_signed_eq (w : Width) (x y : BitVec w.bits) :
    evalBinary .eq .signed (.bits w x) (.bits w y) = .ok (.bool (x == y)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem eval_signed_add (w : Width) (x y : BitVec w.bits) :
    evalBinary .add .signed (.bits w x) (.bits w y) = .ok (.bits w (x+y)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem eval_signed_sub (w : Width) (x y : BitVec w.bits) :
    evalBinary .sub .signed (.bits w x) (.bits w y) = .ok (.bits w (x-y)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem eval_signed_mul (w : Width) (x y : BitVec w.bits) :
    evalBinary .mul .signed (.bits w x) (.bits w y) = .ok (.bits w (x*y)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem number_nat_toInt (x : Nat) (hx : x ≤ 16777214) : (BitVec.ofNat 64 x).toInt = (x : Int) := by
  exact signed64_roundtrip (x := (x : Int)) (by constructor <;> omega)

 theorem number_nat_counter_guard (x : Nat) (hx : x ≤ 16777214) :
    safeResult .add .signed (u64 x) (u64 1) (-9223372036854775808) 9223372036854775807 = .ok true :=
  number_counter_add_guard (x : Int) (by omega) (by omega)

 theorem number_cmp_beq_zero (x : Int) (hlo : -1 ≤ x) (hhi : x ≤ 1) :
    (BitVec.ofInt 64 x == (0 : BitVec 64)) = decide (x = 0) := by
  by_cases hz : x = 0
  · subst x; rfl
  · have hn : BitVec.ofInt 64 x ≠ 0 := by
      intro he
      have h := congrArg BitVec.toInt he
      rw [signed64_roundtrip (by constructor <;> omega)] at h
      exact hz h
    rw [show decide (x = 0) = false by simp [hz]]
    exact beq_eq_false_iff_ne.mpr hn

 theorem number_cmp_eval (x : Int) (lo : -1 ≤ x) (hi : x ≤ 1) :
    evalBinary .eq .signed (.bits .w64 (BitVec.ofInt 64 x)) (.bits .w64 0) =
      .ok (.bool (decide (x = 0))) := by
  rw [eval_signed_eq,number_cmp_beq_zero x lo hi]

@[simp] theorem number_threshold_mod (i : Nat) : thresholdValue i % 256 = thresholdValue i := by
  apply Nat.mod_eq_of_lt
  rw [thresholdValue_digit]
  have := poolDigit_bound i
  omega

open Lean Meta Elab Tactic
elab "number_control_step" : tactic => withMainContext do
  evalTactic (← `(tactic| try dsimp only))
  let target ← instantiateMVars (← getMainTarget)
  unless target.isAppOfArity ``Eq 3 do throwError "expected execution equation"
  let lhs := target.getArg! 1
  unless lhs.isAppOfArity ``execControl 6 do throwError "expected structured execution"
  let stmt ← whnf (lhs.getArg! 5)
  let rule ← match stmt.getAppFn.constName? with
    | some ``Stmt.seq => pure ``exec_seq
    | some ``Stmt.ite => pure ``exec_ite
    | some ``Stmt.assign => pure ``exec_assign
    | some ``Stmt.guard => pure ``exec_guard
    | some ``Stmt.fact => pure ``exec_fact
    | some ``Stmt.ret => pure ``exec_return
    | some ``Stmt.load => pure ``exec_load
    | some ``Stmt.call => pure ``exec_call
    | some ``Stmt.skip | some ``Stmt.breakLoop | some ``Stmt.continueLoop =>
      evalTactic (← `(tactic| rfl))
      return
    | _ => throwError "unsupported structured execution"
  let goals ← (← getMainGoal).applyConst rule {newGoals := .nonDependentOnly}
  replaceMainGoal goals

#print axioms mantissa_step_bounded
end Validator.Showcase.FragmentV1.Lexer.Scanners
