import S6.SurfaceFlow

/-!
[inferred] An executable witness generator for the same finite derivations.
Fuel bounds witness search, not the source semantics or its loop meaning.
-- @ref LLP 0002.003.001#8-the-s6-pilot — compose control and effect evidence per construct.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def execute (layouts : List Layout) (p : Program) :
    Nat → List Stmt → Context → EvalM (Flow × Context)
  | 0, _, _ => .error .exhausted
  | fuel+1, statements, c => do
    match statements with
    | [] => pure (.normal,c)
    | .letMut n e :: ss | .binding _ n _ e :: ss =>
      let v ← eval layouts p fuel c e
      execute layouts p fuel ss (c.set n v)
    | .set pl e :: ss =>
      let target ← place layouts p fuel c pl
      let value ← eval layouts p fuel c e
      let middle ← target.write c value
      execute layouts p fuel ss middle
    | .addAssign pl e :: ss =>
      let target ← place layouts p fuel c pl
      let lhs ← target.read c
      let rhs ← eval layouts p fuel c e
      let value ← checkedBinary .add lhs rhs
      let middle ← target.write c value
      execute layouts p fuel ss middle
    | .subAssign pl e :: ss =>
      let target ← place layouts p fuel c pl
      let lhs ← target.read c
      let rhs ← eval layouts p fuel c e
      let value ← checkedBinary .sub lhs rhs
      let middle ← target.write c value
      execute layouts p fuel ss middle
    | .earlyReturn e :: _ => pure (.returned (← eval layouts p fuel c e),c)
    | .breakLoop :: _ => pure (.breakLoop,c)
    | .continueLoop :: _ => pure (.continueLoop,c)
    | [.result e] => pure (.returned (← eval layouts p fuel c e),c)
    | .result _ :: _ => throw (.invalid "nonfinal tail expression")
    | .branch e yes no :: ss =>
      let b ← lift (← eval layouts p fuel c e).asBool
      execute layouts p fuel ((if b then yes else no) ++ ss) c
    | .elseIf e yes next :: ss => execute layouts p fuel (.branch e yes [next] :: ss) c
    | .annotatedLoop e invariants rank body :: ss =>
      execute layouts p fuel
        (.loop e (invariants.foldr (.binary .andThen) (.num .size 0)) rank body :: ss) c
    | .loop e inv rank body :: ss =>
      if ← lift (← eval layouts p fuel c e).asBool then
        let (flow,middle) ← execute layouts p fuel body c
        match flow with
        | .normal | .continueLoop => execute layouts p fuel (.loop e inv rank body :: ss) middle
        | .breakLoop => execute layouts p fuel ss middle
        | .returned v => pure (.returned v,middle)
      else execute layouts p fuel ss c
    | .invoke name args :: ss =>
      let fn ← lift ((p.find? (·.name == name)).toExcept "unknown source callee")
      let bindings ← capture layouts p fuel c fn.params args
      let (flow,middle) ← execute layouts p fuel fn.body (callEntry c bindings)
      match flow with
      | .normal | .returned .unit => execute layouts p fuel ss (callExit c middle)
      | _ => throw (.invalid "nonunit statement call or escaped loop exit")

private theorem bind_success {m : EvalM α} {f : α → EvalM β}
    (h : m >>= f = .ok b) : ∃ a, m = .ok a ∧ f a = .ok b := by
  cases hm : m with
  | error e => simp [hm,Bind.bind,Except.bind] at h
  | ok a => exact ⟨a,rfl,by simpa [hm,Bind.bind,Except.bind] using h⟩

/-- Every successful search yields an inductive source derivation. In particular,
a nested return carries its actual final heap through both loop boundaries. -/
theorem execute_sound (run : execute layouts p fuel statements c = .ok (flow,final)) :
    Exec layouts p statements c flow final := by
  induction fuel generalizing statements c flow final with
  | zero => cases run
  | succ fuel ih =>
    cases statements with
    | nil => cases run; exact .nil
    | cons stmt ss =>
      cases stmt with
      | letMut n e =>
        obtain ⟨v,hv,hr⟩ := bind_success run
        exact .letMut hv (ih hr)
      | binding m n ty e =>
        obtain ⟨v,hv,hr⟩ := bind_success run
        exact .binding hv (ih hr)
      | set pl e =>
        obtain ⟨dst,hd,hr⟩ := bind_success run
        obtain ⟨v,hv,hr⟩ := bind_success hr
        obtain ⟨middle,hm,hr⟩ := bind_success hr
        exact .set hd hv hm (ih hr)
      | addAssign pl e =>
        obtain ⟨dst,hd,hr⟩ := bind_success run
        obtain ⟨x,hx,hr⟩ := bind_success hr
        obtain ⟨y,hy,hr⟩ := bind_success hr
        obtain ⟨v,hv,hr⟩ := bind_success hr
        obtain ⟨middle,hm,hr⟩ := bind_success hr
        exact .addAssign hd hx hy hv hm (ih hr)
      | subAssign pl e =>
        obtain ⟨dst,hd,hr⟩ := bind_success run
        obtain ⟨x,hx,hr⟩ := bind_success hr
        obtain ⟨y,hy,hr⟩ := bind_success hr
        obtain ⟨v,hv,hr⟩ := bind_success hr
        obtain ⟨middle,hm,hr⟩ := bind_success hr
        exact .subAssign hd hx hy hv hm (ih hr)
      | earlyReturn e =>
        obtain ⟨v,hv,hr⟩ := bind_success run
        cases hr
        exact .earlyReturn hv
      | breakLoop => cases run; exact .breakLoop
      | continueLoop => cases run; exact .continueLoop
      | result e =>
        cases ss with
        | nil =>
          obtain ⟨v,hv,hr⟩ := bind_success run
          cases hr
          exact .result hv
        | cons _ _ => cases run
      | branch e yes no =>
        obtain ⟨v,hv,hr⟩ := bind_success run
        obtain ⟨b,hb,hr⟩ := bind_success hr
        have test : eval layouts p fuel c e = .ok (.bool b) := by
          cases v <;> simp [lift,Except.mapError,Val.asBool] at hb
          next _ => cases hb; exact hv
        exact .branch test (ih hr)
      | elseIf e yes next => exact .elseIf (ih run)
      | annotatedLoop e invariants rank body => exact .annotatedLoop (ih run)
      | loop e inv rank body =>
        obtain ⟨v,hv,hr⟩ := bind_success run
        obtain ⟨b,hb,hr⟩ := bind_success hr
        have test : eval layouts p fuel c e = .ok (.bool b) := by
          cases v <;> simp [lift,Except.mapError,Val.asBool] at hb
          next _ => cases hb; exact hv
        cases b with
        | false => exact .loopFalse test (ih hr)
        | true =>
          obtain ⟨⟨mode,middle⟩,hm,hr⟩ := bind_success hr
          cases mode with
          | normal => exact .loopTrue test (ih hm) (ih hr)
          | continueLoop => exact .loopContinue test (ih hm) (ih hr)
          | breakLoop => exact .loopBreak test (ih hm) (ih hr)
          | returned value => cases hr; exact .loopReturn test (ih hm)
      | invoke name args =>
        obtain ⟨fn,hfn,hr⟩ := bind_success run
        have lookup : p.find? (·.name == name) = some fn := by
          cases he : p.find? (·.name == name) <;> simp_all [lift,Except.mapError,Option.toExcept]
        obtain ⟨bindings,hargs,hr⟩ := bind_success hr
        obtain ⟨⟨mode,middle⟩,hm,hr⟩ := bind_success hr
        cases mode with
        | normal => exact .invoke lookup hargs (ih hm) (ih hr)
        | returned value =>
          cases value <;> try cases hr
          exact .invokeReturn lookup hargs (ih hm) (ih hr)
        | breakLoop | continueLoop => cases hr

#print axioms execute_sound
end S6.Surface
