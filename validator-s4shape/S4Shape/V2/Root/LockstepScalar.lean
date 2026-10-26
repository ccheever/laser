import Validator.Showcase.LexerCore.Rules.Pure
import Validator.Showcase.LexerCore.SplitPath

/-!
[inferred] Lift a checked finite scalar region to an actual root return. The
program is explicit so the same lemma runs each side of a literal replay.
-- @ref LLP 0002.003#118-s4-the-route — evaluate scalar regions without evaluating scanLocals or a whole lexer.
-/
namespace S4Shape.V2.RootProgress.Lockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules

structure ScalarReturn (p : Program) (a : EntryInput) (c : Config) (values : List Value) where
  fuel : Nat
  result : Result
  executed : run p fuel c = result
  returned : result.outcome = .returned values
  safe : AccessSafe p a fuel c
  immutable : ImmutablePreserved p a c.state.mem result.config.state.mem
  memory : result.config.state.mem = c.state.mem
  initialized : result.config.state.initialized = c.state.initialized

/-- Execute the literal scalar region and then its pending return instruction. -/
theorem scalar_return (p : Program) (a : EntryInput) (c : Config)
    (stmt : Stmt) (locals : List Local) (readonly : List Name)
    (env finalEnv : Symbolic.Env) (values : List Value)
    (todo : c.todo = [.stmt stmt]) (callers : c.callers = [])
    (shape : c.frame.bindings.map (·.decl) = locals) (distinct : CellDistinct c.frame)
    (agree : Symbolic.Agrees c.frame c.state env)
    (executed : Symbolic.exec locals readonly Symbolic.noLengths env stmt = .ok (finalEnv,some values))
    (arity : values.length = c.frame.results.length)
    (typed : (c.frame.results.zip values).all (fun (ty,v) => ty.accepts v) = true) :
    Nonempty (ScalarReturn p a c values) := by
  obtain ⟨t,checked,frame,effect,_⟩ := Symbolic.exec_sound p a stmt
    {c with todo := []} shape distinct agree (Symbolic.noLengths_sound _ _) executed
  have scope : t.callers = c.callers := by cases checked.segment <;> assumption
  have restore : {c with todo := [.stmt stmt]} = c := Split.restore_todo todo
  have path : Steps p checked.count c t := by
    simpa only [restore] using checked.segment.path
  have safe : AccessSafe p a checked.count c := by
    simpa only [restore] using checked.safe
  cases segment : checked.segment with
  | returned actualPath pending actualScope evaluated =>
    rename_i rest expressions
    let final := {t with todo := rest}
    have returned : returnValues final values = .ok (.halt (.returned values) final) := by
      simp [returnValues,final,frame,arity,typed,scope,callers,Pure.pure,Except.pure]
    have halt : step p t = .halt (.returned values) final := by
      have h := step_return p final expressions values (.halt (.returned values) final) evaluated returned
      have eq : {final with todo := .stmt (.ret expressions) :: final.todo} = t :=
        Split.restore_todo pending
      exact eq ▸ h
    exact ⟨{
      fuel := checked.count+1
      result := ⟨.returned values,final⟩
      executed := by rw [path.run_eq 1,run,halt]
      returned := rfl
      safe := access_safe_append path safe (by simp only [AccessSafe,halt]; exact Or.inl rfl)
      immutable := checked.immutable
      memory := effect.2.1
      initialized := effect.2.2.1 }⟩

#print axioms scalar_return
end S4Shape.V2.RootProgress.Lockstep
