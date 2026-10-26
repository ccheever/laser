import S4Shape.V2.Prep.Borrows

/-!
[inferred] A parent read-only formal either has no callee alias or is forwarded
to a read-only callee formal. Fresh private cells cannot collide with it.
-- @ref LLP 0002.003#118-s4-the-route — discharge borrowed-call policies through explicit scalar forwarding.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false

def ForwardedReadonly (callerFn fn : Function) (callerMutable calleeMutable : List Name)
    (caller base : Config) : Prop :=
  ∀ name ∈ inoutNames fn, ∃ actual e b,
    base.frame.binding name = .ok e ∧ caller.frame.binding actual = .ok b ∧ e.cell = b.cell ∧
    (actual ∈ callerFn.params.flatMap paramNames → actual ∉ callerMutable → name ∉ calleeMutable)

theorem readonlyPolicy_of_forwarded
    (setup : CallSetup p fn caller base) (lookup : p.function setup.name = .ok fn)
    (live : LiveFrame callerFn caller) (bindings : ∀ b ∈ base.frame.bindings, base.frame.binding b.decl.name = .ok b)
    (formals : ∀ name ∈ callerFn.params.flatMap paramNames, ∃ b, caller.frame.binding name = .ok b)
    (destinations : ∀ name ∈ callerFn.params.flatMap paramNames, name ∉ callerMutable → name ∉ setup.destinations)
    (forwarded : ForwardedReadonly callerFn fn callerMutable calleeMutable caller base) :
    ReadonlyPolicy setup callerFn callerMutable calleeMutable := by
  intro name formal readonly
  obtain ⟨b,binding⟩ := formals name formal
  refine ⟨destinations name formal readonly,b,binding,?_⟩
  by_cases hit : ∃ e ∈ base.frame.bindings, e.cell = b.cell
  · obtain ⟨e,member,same⟩ := hit
    have borrowed : e.decl.name ∈ inoutNames fn := by
      apply Classical.byContradiction
      intro outside
      have lower := setup.private_fresh lookup e member outside
      have upper := (live.bounds b (Hoare.binding_member binding)).1
      omega
    obtain ⟨actual,e',b',callee,parent,equal,policy⟩ := forwarded e.decl.name borrowed
    have sameE : e' = e := Except.ok.inj (callee.symm.trans (bindings e member))
    subst e'
    have sameB := Hoare.cell_injective live.distinct (Hoare.binding_member parent) (Hoare.binding_member binding) (equal.symm.trans same)
    have sameName : actual = name := (Hoare.binding_name parent).symm.trans
      ((congrArg (fun b : Binding => b.decl.name) sameB).trans (Hoare.binding_name binding))
    subst actual
    exact Or.inr ⟨e.decl.name,inout_param _ borrowed,policy formal readonly,e,callee,same⟩
  · exact Or.inl (by intro e member equal; exact hit ⟨e,member,equal⟩)

#print axioms readonlyPolicy_of_forwarded
end S4Shape.Callee
