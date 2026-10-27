import S6.SurfaceEval

/-!
[inferred] Finite control histories carry arbitrary states, so memory and
initialization are not reconstructed separately for each exit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — measure call/control/effect composition.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000

/-- Executing a normal pre carries its entire final context into the suffix. -/
theorem exec_append (first : ErasedExec layouts p pre c .normal middle)
    (last : ErasedExec layouts p suffix middle flow final) :
    ErasedExec layouts p (pre ++ suffix) c flow final := by
  generalize hf : Flow.normal = f at first
  induction first generalizing suffix flow final with
  | nil => exact last
  | invokeRoots args body copy _ _ ih => exact .invokeRoots args body copy (ih last hf)
  | invokeRootsReturn args body copy _ _ ih => exact .invokeRootsReturn args body copy (ih last hf)
  | bindingCall args body copy _ _ ih => exact .bindingCall args body copy (ih last hf)
  | letMutCall args body copy _ _ ih => exact .letMutCall args body copy (ih last hf)
  | setLocalCall args body copy _ _ ih => exact .setLocalCall args body copy (ih last hf)
  | machineNormal run _ ih =>
    simpa only [List.append_assoc] using ErasedExec.machineNormal run (ih last hf)
  | machineExit _ exit_ => exact False.elim (exit_ hf.symm)
  | letMut value _ ih => exact .letMut value (ih last hf)
  | set target value write _ ih => exact .set target value write (ih last hf)
  | addAssign target lhs rhs sum write _ ih => exact .addAssign target lhs rhs sum write (ih last hf)
  | branch test _ ih =>
    apply ErasedExec.branch test
    simpa only [List.append_eq,List.append_assoc] using ih last hf
  | loopFalse test _ ih => exact .loopFalse test (ih last hf)
  | loopTrue test body _ _ ih => exact .loopTrue test body (ih last hf)
  | result _ => cases hf
  | binding value _ ih => exact .binding value (ih last hf)
  | subAssign target lhs rhs diff write _ ih => exact .subAssign target lhs rhs diff write (ih last hf)
  | earlyReturn _ => cases hf
  | breakLoop => cases hf
  | continueLoop => cases hf
  | loopContinue test body _ _ ih => exact .loopContinue test body (ih last hf)
  | loopBreak test body _ _ ih => exact .loopBreak test body (ih last hf)
  | loopReturn _ _ => cases hf
  | eraseLoopAnnotations _ ih => exact .eraseLoopAnnotations (ih last hf)
  | annotatedLoop _ ih => exact .annotatedLoop (ih last hf)
  | elseIf _ ih => exact .elseIf (ih last hf)
  | invoke lookup args body _ _ ih => exact .invoke lookup args body (ih last hf)
  | invokeReturn lookup args body _ _ ih => exact .invokeReturn lookup args body (ih last hf)

/-- A history records construct steps, not named function branches. `σ` can
contain the whole evolving heap, locals, initialized bits and an IR certificate. -/
inductive LoopTrace (test : σ → Bool → Prop) (body : σ → Flow → σ → Prop) :
    σ → Flow → σ → Prop where
  | stop (negative : test s false) : LoopTrace test body s .normal s
  | next (positive : test s true) (step : body s mode middle)
      (back : mode = .normal ∨ mode = .continueLoop)
      (rest : LoopTrace test body middle flow final) : LoopTrace test body s flow final
  | break_ (positive : test s true) (step : body s .breakLoop final) :
      LoopTrace test body s .normal final
  | return_ (positive : test s true) (step : body s (.returned v) final) :
      LoopTrace test body s (.returned v) final

/-- Only normal control resumes the surrounding sequence. -/
def Resume (layouts : List Layout) (p : Program) (rest : List Stmt)
    (flow : Flow) (middle : Context) (out : Flow) (final : Context) : Prop :=
  match flow with
  | .normal => ErasedExec layouts p rest middle out final
  | _ => flow = out ∧ middle = final

/-- One replay proof handles normal, continue, break and return with all effects.
The body simulation can itself use this rule for a nested loop. -/
theorem replay_loop {σ : Type} {s0 sf : σ}
    {test : σ → Bool → Prop} {body : σ → Flow → σ → Prop} (view : σ → Context)
    (tests : ∀ s b, test s b → eval layouts p fuel (view s) condition = .ok (.bool b))
    (bodies : ∀ s f t, body s f t → ErasedExec layouts p statements (view s) f (view t))
    (history : LoopTrace test body s0 flow sf)
    (tail : Resume layouts p rest flow (view sf) out final) :
    ErasedExec layouts p (.loop condition inv rank statements :: rest) (view s0) out final := by
  induction history with
  | stop negative => exact .loopFalse (tests _ _ negative) tail
  | next positive step back _ ih =>
    rcases back with rfl | rfl
    · exact .loopTrue (tests _ _ positive) (bodies _ _ _ step) (ih tail)
    · exact .loopContinue (tests _ _ positive) (bodies _ _ _ step) (ih tail)
  | break_ positive step => exact .loopBreak (tests _ _ positive) (bodies _ _ _ step) tail
  | return_ positive step =>
    obtain ⟨rfl,rfl⟩ := tail
    exact .loopReturn (tests _ _ positive) (bodies _ _ _ step)

/-- The body value chooses one conditional arm; the other arm is never run. -/
theorem conditional_selected (test : eval layouts p fuel c condition = .ok (.bool b)) :
    eval layouts p (fuel+1) c (.conditional condition yes no) =
      eval layouts p fuel c (if b then yes else no) := by
  cases b <;> simp [eval,test,lift,Val.asBool,Bind.bind,Except.bind,Except.mapError]

theorem some_size (value : eval layouts p fuel c arg = .ok (.scalar .size (.bits .w64 v))) :
    eval layouts p (fuel+1) c (.someSize arg) = .ok (.optionSize (some v)) := by
  simp [eval,value,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem none_size : eval layouts p (fuel+1) c .noneSize = .ok (.optionSize none) := rfl

/-- Option<size> uses the frozen IR's explicit tag/payload pair. -/
def optionSizeValues : Option (BitVec 64) → List Value
  | none => [.bool false,.bits .w64 0]
  | some v => [.bool true,.bits .w64 v]

theorem option_size_injective (same : optionSizeValues a = optionSizeValues b) : a = b := by
  cases a <;> cases b <;> simp_all [optionSizeValues]
  cases same
  rfl

/-- Callee-local changes stay local; every heap component, including bytes and
initialized bits, crosses the call boundary. No write-region summary is used. -/
theorem call_effect (caller callee : Context) :
    (callExit caller callee).heap.mem = callee.heap.mem ∧
    (callExit caller callee).heap.initialized = callee.heap.initialized ∧
    (callExit caller callee).locals = caller.locals ∧
    (callExit caller callee).reservations = caller.reservations := ⟨rfl,rfl,rfl,rfl⟩

theorem machine_steps_trans (first : MachineSteps layouts p a b)
    (last : MachineSteps layouts p b c) : MachineSteps layouts p a c := by
  induction first with
  | refl => exact last
  | next step _ ih => exact .next step (ih last)

/-- Already-proved helper bodies compose without running a bounded body search.
Only the ordered argument prefix needs a preparation certificate. -/
theorem call_statement (arguments : CallReady layouts p fn args c caller bindings copies)
    (body : ErasedExec layouts p fn.body (callEntry caller bindings) .normal middle)
    (copy : copyOut caller middle copies = .ok afterCall)
    (rest : ErasedExec layouts p ss afterCall flow final) :
    ErasedExec layouts p (.invoke fn.name args :: ss) c flow final :=
  .invokeRoots arguments body copy rest

theorem call_binding (arguments : CallReady layouts p fn args c caller bindings copies)
    (body : ErasedExec layouts p fn.body (callEntry caller bindings) (.returned v) middle)
    (copy : copyOut caller middle copies = .ok afterCall)
    (rest : ErasedExec layouts p ss (afterCall.set n v) flow final) :
    ErasedExec layouts p (.binding mutable_ n ty (.call fn.name args) :: ss) c flow final :=
  .bindingCall arguments body copy rest

private theorem copy_fold_heap (copies : List (String × String)) (caller callee final : Context)
    (run : copies.foldlM (fun c (param,root) => do
      let v ← callee.read param
      pure (c.set root v)) caller = (Except.ok final : EvalM Context)) :
    final.heap = caller.heap := by
  induction copies generalizing caller with
  | nil => cases run; rfl
  | cons pair rest ih =>
    rcases pair with ⟨param,root⟩
    cases hr : callee.read param with
    | error e => simp [List.foldlM,hr,Bind.bind,Except.bind] at run
    | ok v =>
      simp only [List.foldlM,hr,Bind.bind,Except.bind,Pure.pure,Except.pure] at run
      exact ih (caller.set root v) run

theorem copy_out_heap (copy : copyOut caller callee copies = .ok final) :
    final.heap = callee.heap := copy_fold_heap copies (callExit caller callee) callee final copy

theorem copy_out_effect (copy : copyOut caller callee copies = .ok final) :
    final.heap.mem = callee.heap.mem ∧ final.heap.initialized = callee.heap.initialized := by
  have h := copy_out_heap copy
  exact ⟨congrArg State.mem h,congrArg State.initialized h⟩

theorem option_size_unwrap (value : eval layouts p fuel c e = .ok (.optionSize (some n))) :
    eval layouts p (fuel+1) c (.unwrap e) = .ok (.scalar .size (.bits .w64 n)) := by
  simp [eval,value,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem option_size_is_none (value : eval layouts p fuel c e = .ok (.optionSize n)) :
    eval layouts p (fuel+1) c (.isNone e) = .ok (.bool n.isNone) := by
  simp [eval,value,isNoneValue,Bind.bind,Except.bind,Pure.pure,Except.pure]

/-- Numeric arms are tested in source order, including the wildcard. -/
theorem match_nat_selected {arms : List (Option Nat × Expr)} {pattern : Option Nat} {rhs : Expr}
    (value : eval layouts p fuel c e = .ok v)
    (integer : v.asNat = .ok n)
    (selected : arms.find? (fun a => a.1.isNone || a.1 == some n) = some (pattern,rhs)) :
    eval layouts p (fuel+1) c (.matchNat e arms) = eval layouts p fuel c rhs := by
  simp [eval,value,integer,selected,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem boolean_not (value : eval layouts p fuel c e = .ok (.bool b)) :
    eval layouts p (fuel+1) c (.unary .not e) = .ok (.bool (!b)) := by
  simp [eval,value,unaryValue,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem cast_checked (value : eval layouts p fuel c e = .ok v) (integer : v.asInt = .ok n) :
    eval layouts p (fuel+1) c (.cast e k) = checkedInt k n := by
  simp [eval,value,integer,Bind.bind,Except.bind]

theorem checked_int_range : checkedInt k n =
    if k.min ≤ n ∧ n ≤ k.max then
      .ok (.scalar k (.bits k.width (BitVec.ofInt k.width.bits n)))
    else .error (.trap "E_OVERFLOW") := rfl

#print axioms exec_append
#print axioms replay_loop
#print axioms option_size_injective
#print axioms call_effect
end S6.Surface
