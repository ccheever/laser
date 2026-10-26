import S4Shape.V2.RootMemory.ByteLockstep
import Validator.Showcase.LexerCore.Rules.LocalRestrict

-- @ref LLP 0002.003#118-s4-the-route — lift a finite literal scalar suffix to its actual root return and full effect.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxHeartbeats 1000000

theorem pure_return_suffix (p : Program) (a : EntryInput) (fn : Function)
    (c : Config) (stmt : Stmt) (env finalEnv : Symbolic.Env) (readonly : List Name)
    (values : List Value) (live : LiveFrame fn c)
    (preserveParams : ∀ name ∈ fn.params.flatMap paramNames, name ∈ readonly)
    (agree : Symbolic.Agrees c.frame c.state env)
    (executed : Symbolic.exec fn.locals readonly Symbolic.noLengths env stmt =
      .ok (finalEnv,some values))
    (todo : c.todo = [.stmt stmt]) (callers : c.callers = [])
    (arity : values.length = fn.results.length)
    (typed : (fn.results.zip values).all (fun (ty,v) => ty.accepts v) = true) :
    ∃ fuel result, run p fuel c = result ∧ result.outcome = .returned values ∧
      AccessSafe p a fuel c ∧ ImmutablePreserved p a c.state.mem result.config.state.mem ∧
      Effect fn c result.config (fun _ => False) [] := by
  let d := {c with todo := []}
  obtain ⟨t,checked,frame,localEffect,agree'⟩ := Symbolic.exec_sound p a stmt d live.shape
    live.distinct agree (Symbolic.noLengths_sound c.frame c.state) executed
  have tcallers : t.callers = c.callers := by cases checked.segment <;> assumption
  have effect : Effect fn c t (fun _ => False) [] :=
    effect_of_local live frame tcallers (localEffect.restrict preserveParams)
  have restore : {d with todo := [.stmt stmt]} = c := by
    cases c
    simp_all [d]
  have path : Steps p checked.count c t := restore ▸ checked.segment.path
  have safe : AccessSafe p a checked.count c := restore ▸ checked.safe
  cases segment : checked.segment with
  | returned segmentPath pending scope evaluated =>
    rename_i rest es
    let final := {t with todo := rest}
    have results : t.frame.results = fn.results := frame ▸ live.results
    have returns : returnValues final values = .ok (.halt (.returned values) final) := by
      simp [returnValues,final,results,arity,typed,tcallers,callers,Pure.pure,Except.pure]
    have halt : step p t = .halt (.returned values) final := by
      have h := step_return p final es values (.halt (.returned values) final) evaluated returns
      have restore : {final with todo := .stmt (.ret es) :: final.todo} = t :=
        Split.restore_todo pending
      exact restore ▸ h
    refine ⟨checked.count+1,⟨.returned values,final⟩,?_,rfl,?_,checked.immutable,effect⟩
    · rw [path.run_eq 1,run,halt]
    · apply access_safe_append path safe
      simp only [AccessSafe,halt]
      exact Or.inl rfl

#print axioms pure_return_suffix
end S4Shape.V2.RootMemory
