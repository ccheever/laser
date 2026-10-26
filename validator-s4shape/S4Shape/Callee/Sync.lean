import S4Shape.Callee.Support
import S4Shape.Callee.Family

/-!
[inferred] Concrete unchanged-frame replay relation. Calls are replayed as
whole chunks, so the relation holds in the parent frame before and after a call.
Private cell numbers and nextCell may differ. A shared nonempty task prefix is
kept above each entry's own continuation; continuations need not be equal.
-- @ref LLP 0002.003#118-s4-the-route — reduce unchanged-body congruence to local transition and call-site obligations.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open V2.ScanValues (exprBuffers DeclaredBuffer)

structure Sync (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) (t u : Config) : Prop where
  control : ∃ active, active ≠ [] ∧
    t.todo = active ++ i.frozen.todo ∧ u.todo = active ++ i.variant.todo ∧ TasksSupported fn active
  reached : ∃ count, Steps lexerS3 count
    {i.frozen with todo := .stmt fn.body :: i.frozen.todo} t
  reads : ReadEqual t.frame t.state u.frame u.state
  memory : PublicEqual (Public i.af) t u
  frozenEffect : Effect fn i.frozen t (writes i.af i.frozen) mutable
  variantEffect : Effect fn i.variant u (writes i.af i.frozen) mutable

theorem sync_initial (support : BodySupported fn)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) :
    Sync writes mutable i {i.frozen with todo := .stmt fn.body :: i.frozen.todo}
      {i.variant with todo := .stmt fn.body :: i.variant.todo} := by
  refine ⟨⟨[.stmt fn.body],by simp,rfl,rfl,?_⟩,⟨0,.refl _⟩,?_,i.entries.memory,?_,?_⟩
  · intro task member name named
    have same : task = .stmt fn.body := List.mem_singleton.mp member
    subst task
    exact support name named
  · exact entry_reads_equal (c := i.frozen) (d := i.variant) i.entries
  · exact effect_refl i.entries.frozenReady (writes i.af i.frozen) mutable
  · exact effect_refl i.entries.variantReady (writes i.af i.frozen) mutable

theorem sync_return_aligned (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) : ReturnAligned fn i (Sync writes mutable i) := by
  intro vs t u n segment paired
  obtain ⟨active,nonempty,todoF,todoV,supported⟩ := paired.control
  cases active with
  | nil => exact False.elim (nonempty rfl)
  | cons task tasks =>
    obtain ⟨es,sourceRest,pending,evaluated⟩ :
        ∃ es rest, t.todo = .stmt (.ret es) :: rest ∧ evalList t.frame t.state es = .ok vs := by
      cases segment with
      | returned path pending scope evaluated => exact ⟨_,_,pending,evaluated⟩
    have heads : task = .stmt (.ret es) := (List.cons.inj (todoF.symm.trans pending)).1
    subst task
    refine ⟨⟨es,tasks ++ i.variant.todo,todoV,?_⟩,paired.variantEffect.2.1⟩
    have lengths : ∀ name ∈ es.flatMap exprBuffers,
        eval t.frame t.state (.len name) = eval u.frame u.state (.len name) := by
      intro name member
      have equal := entry_declared_lengths i.entries name (supported (.stmt (.ret es)) (by simp) name member)
      simpa only [eval,paired.frozenEffect.1,paired.variantEffect.1] using equal
    exact (evalList_supported_congr _ _ _ _ paired.reads _ lengths).symm.trans evaluated

theorem sync_body_rows (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (support : BodySupported fn)
    (internal : ∀ i : Invocation q fn fn P,
      InternalReplay lexerS3 q i.av (Sync writes mutable i) (LocalStop i)) :
    BodyRows q fn fn P writes mutable (Sync writes mutable) where
  initial := sync_initial support writes mutable
  internal := internal
  returned := sync_return_aligned writes mutable
  effects := fun _ _ _ _ _ _ pair _ => pair.variantEffect
  bytes := fun _ _ _ _ _ _ pair => pair.memory
  mutableValues := fun _ _ _ _ _ _ pair name _ => pair.reads name

/-- Concrete fallback interface for the requested generic lemma. The two open
semantic sub-rows are ordinary-step preservation of Sync, and prepared/admitted
call sites with resumed Sync and a frozen cut bound. All entry/exit/effect/cell
assembly is proved here, from the original caller precondition.
-/
theorem unchanged_refines_of_sync
    (q : Program) (fn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (frozen : FrozenReturns fn P writes mutable) (support : BodySupported fn)
    (internal : ∀ i : Invocation q fn fn P,
      InternalReplay lexerS3 q i.av (Sync writes mutable i) (LocalStop i))
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (sites : CallSites q ⟨fn,fn,P,writes,mutable⟩ (Sync writes mutable) ι family allowed)
    (callees : ∀ key, allowed key → (family key).Refines q) :
    FunctionRefines q fn fn P writes mutable :=
  refines_of_bodyRows_callSites q ⟨fn,fn,P,writes,mutable⟩ (Sync writes mutable) frozen
    (sync_body_rows writes mutable support internal) ι family allowed sites callees

#print axioms sync_initial
#print axioms sync_return_aligned
#print axioms unchanged_refines_of_sync
end S4Shape.Callee
