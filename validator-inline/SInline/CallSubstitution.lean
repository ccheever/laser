import SInline.Substitution
import SInline.Snapshots

/-!
[inferred] A call replacement has an argument prefix and a callee-local body.
The entry map contains the value snapshots and direct alias map. Alpha
conversion and return elimination are proved structurally in Substitution;
this rule supplies their actual caller continuation, once for every site.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose the call construct without a per-site control proof.
-/
namespace SInline
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

def callCode (items : List Snapshots.Item) (body : Stmt) : Stmt :=
  Snapshots.codeWith items (.seq body .skip)

theorem call_substitution {σ τ : Type}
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
    (p : Program) (a : EntryInput) (c : Config) (Rel : Frame → State → τ → Prop)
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
    ∃ after env final,
      R target after ∧ Cps.writeResults targetLocals targetReadonly after.1 dst vs = .ok env ∧
      Checked p a (callCode items (_root_.returnsTo dst (Alpha.statement names buffers body) .skip))
        c .normal [] final ∧ final.frame = c.frame ∧
      Rel final.frame final.state after.2 ∧ Agrees final.frame final.state env := by
  let cloned := _root_.returnsTo dst (Alpha.statement names buffers body) .skip
  let tail := Stmt.seq cloned .skip
  obtain ⟨d,prefix_,safe,frame,rest,scope,assigned,kept,memory,initialized,accesses,effect⟩ :=
    Snapshots.setup_prefix p a c c items (items.map (·.name)) tail
      (fun i hi => List.mem_map.mpr ⟨i,hi,rfl⟩) rfl distinct (fun _ _ => rfl)
      fresh unique values typed
  obtain ⟨prepared,paired,agree,model,lens⟩ := entry d frame assigned kept memory initialized accesses effect
  have realization' : Realization p a d.callers targetLocals targetReadonly targetLengths targetAtom Rel :=
    scope.symm ▸ realization
  obtain ⟨after,env,t,related,result,checked,frame',model',agree'⟩ :=
    body_substitution mapping body dst source target prepared vs paired sourceRun arity support noReturn results
      p a {d with todo := .stmt .skip::d.todo} Rel realization'
      (frame ▸ shape) (frame ▸ distinct) agree model lens
  let final : Config := {t with todo := d.todo}
  have checkedTail : Checked p a tail d .normal [] final :=
    checked_seq checked (checked_skip p a final)
  have immutable : ImmutablePreserved p a c.state.mem d.state.mem := by
    rw [memory]
    exact immutable_refl p a c.state.mem
  have path : Steps p (2*items.length)
      {c with todo := .stmt (callCode items cloned)::c.todo}
      {d with todo := .stmt tail::d.todo} := by simpa only [callCode,tail,rest] using prefix_
  exact ⟨after,env,final,related,result,checkedTail.prefix path rest scope safe immutable,
    frame'.trans frame,model',agree'⟩

#print axioms call_substitution
end SInline
