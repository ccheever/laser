import S4Shape.Callee.Sync
import S4Shape.Callee.Effects

-- @ref LLP 0002.003#118-s4-the-route — closed administrative and scalar pieces of unchanged-body replay.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open V2.ScanValues (exprBuffers DeclaredBuffer)

theorem sync_todo (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) (pair : Sync writes mutable i c d) (active : List Task)
    (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (first : step lexerS3 c = .next {c with todo := active ++ i.frozen.todo})
    (second : step q d = .next {d with todo := active ++ i.variant.todo}) :
    ∃ u, Nonempty (Prefix q i.av d u) ∧
      Sync writes mutable i {c with todo := active ++ i.frozen.todo} u := by
  obtain ⟨count,reached⟩ := pair.reached
  exact ⟨{d with todo := active ++ i.variant.todo},
    ⟨.single q i.av d _ second (Or.inl rfl) (fun _ _ _ _ _ => rfl)⟩,
    ⟨⟨active,nonempty,rfl,rfl,supported⟩,⟨count+1,reached.trans (.single first)⟩,
      pair.reads,pair.memory,pair.frozenEffect,pair.variantEffect⟩⟩

theorem sync_assignment
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) (pair : Sync writes mutable i c d)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (name : Name) (expr : Expr) (value : Value) (b e : Binding)
    (todoF : c.todo = .stmt (.assign name expr) :: (active ++ i.frozen.todo))
    (todoV : d.todo = .stmt (.assign name expr) :: (active ++ i.variant.todo))
    (source : c.frame.binding name = .ok b) (target : d.frame.binding name = .ok e)
    (typedF : b.decl.ty.accepts value = true) (typedV : e.decl.ty.accepts value = true)
    (allowed : name ∈ fn.params.flatMap paramNames → name ∈ mutable)
    (expressionSupport : ∀ buffer ∈ exprBuffers expr, DeclaredBuffer fn buffer)
    (evaluated : eval c.frame c.state expr = .ok value) :
    ∃ t u, step lexerS3 c = .next t ∧ Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  let t := {c with todo := active ++ i.frozen.todo,state := c.state.setCell b.cell value}
  let u := {d with todo := active ++ i.variant.todo,state := d.state.setCell e.cell value}
  have lengths : ∀ buffer ∈ exprBuffers expr,
      eval c.frame c.state (.len buffer) = eval d.frame d.state (.len buffer) := by
    intro buffer member
    have equal := entry_declared_lengths i.entries buffer (expressionSupport buffer member)
    simpa only [eval,pair.frozenEffect.1,pair.variantEffect.1] using equal
  have evaluatedV : eval d.frame d.state expr = .ok value :=
    (eval_supported_congr _ _ _ _ pair.reads expr lengths).symm.trans evaluated
  have first : step lexerS3 c = .next t := by
    simp only [step,perform,performStmt,todoF,evaluated,Frame.write,source,typedF,
      Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true,t]
  have second : step q d = .next u := by
    simp only [step,perform,performStmt,todoV,evaluatedV,Frame.write,target,typedV,
      Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true,u]
  have distinctF : CellDistinct c.frame := by
    rw [pair.frozenEffect.1]
    exact i.entries.frozenReady.2.2.2.1
  have distinctV : CellDistinct d.frame := by
    rw [pair.variantEffect.1]
    exact i.entries.variantReady.2.2.2.1
  have boundF : b.cell < c.state.nextCell := by
    have member := binding_member source
    rw [pair.frozenEffect.1] at member
    exact Nat.lt_of_lt_of_le (i.entries.frozenReady.2.2.2.2.1 b member).1 pair.frozenEffect.2.2.1
  have boundV : e.cell < d.state.nextCell := by
    have member := binding_member target
    rw [pair.variantEffect.1] at member
    exact Nat.lt_of_lt_of_le (i.entries.variantReady.2.2.2.2.1 e member).1 pair.variantEffect.2.2.1
  have effectF := assignment_effect fn c name b value (writes i.af i.frozen) mutable
    distinctF source boundF pair.frozenEffect.2.2.2.1 allowed
  have effectV := assignment_effect fn d name e value (writes i.af i.frozen) mutable
    distinctV target boundV pair.variantEffect.2.2.2.1 allowed
  obtain ⟨count,reached⟩ := pair.reached
  refine ⟨t,u,first,⟨.single q i.av d u second (Or.inl rfl) (fun _ _ _ _ _ => rfl)⟩,
    ⟨⟨active,nonempty,rfl,rfl,supported⟩,⟨count+1,reached.trans (.single first)⟩,?_,pair.memory,?_,?_⟩⟩
  · exact paired_assignment_reads pair.reads distinctF distinctV source target value
  · exact effect_trans _ _ pair.frozenEffect effectF
  · exact effect_trans _ _ pair.variantEffect effectV

#print axioms sync_todo
#print axioms sync_assignment
end S4Shape.Callee
