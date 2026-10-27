import SInline.CallSubstitution
import S4Shape.Callee.Calls

/-!
[inferred] The source half of call substitution includes the real prepare/return
transitions. Typed result destinations and the saved caller stack are checked
separately from a scope-local body, so an early return cannot pop the caller.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the actual caller continuation and direct alias mutations.
-/
namespace SInline.SourceCall
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic
open S4Shape.Callee
open Lower.FragmentV1.Simulation.Frames

theorem assignValues_total (frame : Frame) (state : State) (destinations : List Name) (values : List Value)
    (arity : destinations.length = values.length)
    (typed : ∀ pair ∈ destinations.zip values, ∃ binding,
      frame.binding pair.1 = .ok binding ∧ binding.decl.ty.accepts pair.2 = true) :
    ∃ after, assignValues frame state destinations values = .ok after := by
  induction destinations generalizing state values with
  | nil =>
    cases values with
    | nil => exact ⟨state,rfl⟩
    | cons => simp at arity
  | cons name rest ih =>
    cases values with
    | nil => simp at arity
    | cons value values =>
      obtain ⟨binding,found,accepted⟩ := typed (name,value) (by simp)
      have written : frame.write state name value = .ok (state.setCell binding.cell value) := by
        simp only [Frame.write,found,accepted,↓reduceIte,Bind.bind,Except.bind]
        rfl
      obtain ⟨after,executed⟩ := ih (state.setCell binding.cell value) values
        (by simpa only [List.length_cons,Nat.add_right_cancel_iff] using arity)
        (fun pair member => typed pair (by simp [member]))
      exact ⟨after,by simp only [assignValues,written,Bind.bind,Except.bind]; exact executed⟩

theorem realized_call {σ : Type} (p : Program) (a : EntryInput) (fn : Function) (caller base : Config)
    (setup : CallSetup p fn caller base) (lookup : p.function setup.name = .ok fn)
    (readonly : List Name) (lengths : Name → EvalM Value)
    (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow))
    (Rel : Frame → State → σ → Prop)
    (realization : Realization p a base.callers fn.locals readonly lengths atom Rel)
    (env env' : Hoare.Symbolic.Env × σ) (values : List Value)
    (shape : base.frame.bindings.map (·.decl) = fn.locals) (distinct : CellDistinct base.frame)
    (agree : Agrees base.frame base.state env.1) (model : Rel base.frame base.state env.2)
    (lens : ∀ n, Sound (lengths n) (Showcase.FragmentV1.eval base.frame base.state (.len n)))
    (executed : execTrackedControl atom fn.locals readonly lengths env fn.body = .ok (env',.returned values))
    (returnArity : values.length = fn.results.length)
    (returnTyped : (fn.results.zip values).all (fun (ty,v) => ty.accepts v) = true)
    (destinationArity : setup.destinations.length = values.length)
    (destinationsTyped : ∀ pair ∈ setup.destinations.zip values, ∃ binding,
      caller.frame.binding pair.1 = .ok binding ∧ binding.decl.ty.accepts pair.2 = true) :
    ∃ stopped resumed : Config, Nonempty (Prefix p a caller resumed) ∧
      resumed.frame = caller.frame ∧ resumed.todo = setup.rest ∧ resumed.callers = caller.callers ∧
      Rel stopped.frame stopped.state env'.2 ∧ Agrees stopped.frame stopped.state env'.1 ∧
      resumed.state.mem = stopped.state.mem ∧ resumed.state.initialized = stopped.state.initialized ∧
      resumed.state.accesses = stopped.state.accesses := by
  obtain ⟨stopped,checked,frame,model',agree',_stack⟩ := execTrackedControl_scoped_sound p a base.callers atom Rel
    realization.localUpdate realization.atomic fn.body base shape distinct agree model rfl lens executed
  obtain ⟨_mem,_init,_log,actual,looked,_next,_function,results,_todo,callers⟩ :=
    prepareCall_preserves p {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
      setup.destinations setup.name setup.arguments setup.prepared
  rw [lookup] at looked
  cases looked
  have callers' : stopped.callers = ⟨caller.frame,setup.rest,setup.destinations⟩::caller.callers :=
    (checked_callers checked).trans callers
  obtain ⟨after,assigned⟩ := assignValues_total caller.frame stopped.state setup.destinations values
    destinationArity destinationsTyped
  let resumed : Config := ⟨after,caller.frame,setup.rest,caller.callers⟩
  have returned : returnValues stopped values = .ok (.next resumed) := by
    have step_ := return_frame stopped.frame ⟨caller.frame,setup.rest,setup.destinations⟩ caller.callers
      stopped.state after stopped.todo values
      (by rw [frame,results]; exact returnArity)
      (by rw [frame,results]; exact returnTyped) assigned
    change returnValues {stopped with callers := ⟨caller.frame,setup.rest,setup.destinations⟩::caller.callers} values = _ at step_
    rw [←callers'] at step_
    exact step_
  have preserved := assignValues_preserves caller.frame stopped.state after setup.destinations values assigned
  exact ⟨stopped,resumed,call_prefix setup checked.segment checked.safe checked.immutable returned,
    rfl,rfl,rfl,model',agree',preserved.1,preserved.2.1,preserved.2.2.1⟩

#print axioms realized_call
end SInline.SourceCall
