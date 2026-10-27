import SInline.SourceCall

/-!
[inferred] This source witness contains entry facts, never an assumed completed
execution. The same literal-body evaluation drives the real source call and
the generic cloned call. Their concrete states remain linked by the chosen
models, including direct inout aliases, rather than by private cell numbers.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — one full call law combines actual source return with snapshot/alpha/CPS construction.
-/
namespace SInline
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic
open S4Shape.Callee

structure SourceWitness {σ : Type} (a : EntryInput) (locals : List Local) (readonly : List Name)
    (lengths : Name → EvalM Value)
    (atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow))
    (body : Stmt) (dst : List Name) (source : Hoare.Symbolic.Env × σ) (values : List Value) where
  program : Program
  fn : Function
  caller : Config
  base : Config
  setup : CallSetup program fn caller base
  lookup : program.function setup.name = .ok fn
  locals_eq : fn.locals = locals
  body_eq : fn.body = body
  destinations_eq : setup.destinations = dst
  Rel : Frame → State → σ → Prop
  realization : Realization program a base.callers locals readonly lengths atom Rel
  shape : base.frame.bindings.map (·.decl) = locals
  distinct : CellDistinct base.frame
  agree : Agrees base.frame base.state source.1
  model : Rel base.frame base.state source.2
  lens : ∀ n, Sound (lengths n) (Showcase.FragmentV1.eval base.frame base.state (.len n))
  returnArity : values.length = fn.results.length
  returnTyped : (fn.results.zip values).all (fun (ty,v) => ty.accepts v) = true
  destinationArity : dst.length = values.length
  destinationsTyped : ∀ pair ∈ dst.zip values, ∃ binding,
    caller.frame.binding pair.1 = .ok binding ∧ binding.decl.ty.accepts pair.2 = true

theorem SourceWitness.execute {σ : Type} {a : EntryInput} {locals : List Local} {readonly : List Name}
    {lengths : Name → EvalM Value}
    {atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow)}
    {body : Stmt} {dst : List Name} {source : Hoare.Symbolic.Env × σ} {values : List Value}
    (w : SourceWitness (σ := σ) a locals readonly lengths atom body dst source values)
    {target : Hoare.Symbolic.Env × σ}
    (run : execTrackedControl atom locals readonly lengths source body = .ok (target,.returned values)) :
    ∃ stopped resumed : Config, Nonempty (Prefix w.program a w.caller resumed) ∧
      resumed.frame = w.caller.frame ∧ resumed.todo = w.setup.rest ∧ resumed.callers = w.caller.callers ∧
      w.Rel stopped.frame stopped.state target.2 ∧ Agrees stopped.frame stopped.state target.1 ∧
      resumed.state.mem = stopped.state.mem ∧ resumed.state.initialized = stopped.state.initialized ∧
      resumed.state.accesses = stopped.state.accesses := by
  exact SourceCall.realized_call w.program a w.fn w.caller w.base w.setup w.lookup readonly lengths atom w.Rel
    (by simpa only [w.locals_eq] using w.realization) source target values
    (by simpa only [w.locals_eq] using w.shape) w.distinct w.agree w.model w.lens
    (by simpa only [w.locals_eq,w.body_eq] using run) w.returnArity w.returnTyped
    (by simpa only [w.destinations_eq] using w.destinationArity)
    (by simpa only [w.destinations_eq] using w.destinationsTyped)

theorem call_substitution_with_source {σ τ : Type}
    {names buffers : Name → Name} {locals targetLocals : List Local}
    {readonly targetReadonly : List Name} {lengths targetLengths : Name → EvalM Value}
    {atom : (Hoare.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.Symbolic.Env × σ) × Flow)}
    {targetAtom : (Hoare.Symbolic.Env × τ) → Stmt → EvalM ((Hoare.Symbolic.Env × τ) × Flow)}
    {R : (Hoare.Symbolic.Env × σ) → (Hoare.Symbolic.Env × τ) → Prop}
    (mapping : Alpha.ExecutionMap names buffers locals targetLocals readonly targetReadonly
      lengths targetLengths atom targetAtom R)
    (body : Stmt) (dst : List Name) (source target : Hoare.Symbolic.Env × σ) (vs : List Value)
    (sourceRun : execTrackedControl atom locals readonly lengths source body = .ok (target,.returned vs))
    (arity : dst.length ≤ 1) (support : Cps.supported dst.length (Alpha.statement names buffers body))
    (noReturn : ∀ env stmt env' values, targetAtom env stmt ≠ .ok (env',.returned values))
    (results : ∀ after, R target after → ∃ env,
      Cps.writeResults targetLocals targetReadonly after.1 dst vs = .ok env)
    (p : Program) (a : EntryInput) (c : Config)
    (witness : SourceWitness a locals readonly lengths atom body dst source vs) (Rel : Frame → State → τ → Prop)
    (realization : Realization p a c.callers targetLocals targetReadonly targetLengths targetAtom Rel)
    (shape : c.frame.bindings.map (·.decl) = targetLocals) (distinct : CellDistinct c.frame)
    (items : List Snapshots.Item)
    (fresh : ∀ i ∈ items, ∀ n ∈ ReadSupport.used i.expression, n ∉ items.map (·.name))
    (unique : (items.map (·.name)).Nodup)
    (values : ∀ i ∈ items, Showcase.FragmentV1.eval c.frame c.state i.expression = .ok i.value)
    (typed : ∀ i ∈ items, ∃ binding, c.frame.binding i.name = .ok binding ∧ binding.decl.ty.accepts i.value = true)
    (entry : ∀ d : Config, d.frame = c.frame →
      (∀ i ∈ items, d.frame.read d.state i.name = .ok i.value) →
      (∀ n, n ∉ items.map (·.name) → d.frame.read d.state n = c.frame.read c.state n) →
      d.state.mem = c.state.mem → d.state.initialized = c.state.initialized →
      d.state.accesses = c.state.accesses → LocalEffect c.frame [] c.state d.state →
      ∃ prepared, R source prepared ∧ Agrees d.frame d.state prepared.1 ∧ Rel d.frame d.state prepared.2 ∧
        ∀ n, Sound (targetLengths n) (Showcase.FragmentV1.eval d.frame d.state (.len n))) :
    ∃ sourceStopped sourceResumed : Config, ∃ after env final,
      Nonempty (Prefix witness.program a witness.caller sourceResumed) ∧
      sourceResumed.frame = witness.caller.frame ∧ sourceResumed.todo = witness.setup.rest ∧
      sourceResumed.callers = witness.caller.callers ∧
      witness.Rel sourceStopped.frame sourceStopped.state target.2 ∧
      Agrees sourceStopped.frame sourceStopped.state target.1 ∧
      sourceResumed.state.mem = sourceStopped.state.mem ∧
      sourceResumed.state.initialized = sourceStopped.state.initialized ∧
      sourceResumed.state.accesses = sourceStopped.state.accesses ∧
      R target after ∧ Cps.writeResults targetLocals targetReadonly after.1 dst vs = .ok env ∧
      Checked p a (callCode items (_root_.returnsTo dst (Alpha.statement names buffers body) .skip))
        c .normal [] final ∧ final.frame = c.frame ∧
      Rel final.frame final.state after.2 ∧ Agrees final.frame final.state env := by
  obtain ⟨sourceStopped,sourceResumed,sourceRun',sourceFrame,sourceTodo,sourceCallers,sourceModel,sourceAgree,
    sourceMemory,sourceInitialized,sourceAccesses⟩ := witness.execute sourceRun
  obtain ⟨after,env,final,related,assigned,checked,frame,model,agree⟩ := call_substitution mapping body dst
    source target vs sourceRun arity support noReturn results p a c Rel realization shape distinct
    items fresh unique values typed entry
  exact ⟨sourceStopped,sourceResumed,after,env,final,sourceRun',sourceFrame,sourceTodo,sourceCallers,
    sourceModel,sourceAgree,sourceMemory,sourceInitialized,sourceAccesses,related,assigned,checked,frame,model,agree⟩

#print axioms call_substitution_with_source
end SInline
