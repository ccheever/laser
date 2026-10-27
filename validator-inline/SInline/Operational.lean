import SInline.Cells
import SInline.Stores
import SInline.ReadSupport
import Validator.Showcase.FragmentV1Rules.Locals

/-!
[inferred] Ordinary caller transitions need agreement on successful named
reads, not on discarded private callee allocations or stale cloned homes.
-- @ref LLP 0002.003#118-s4-the-route — carry caller values through differing private allocation histories.
-/
namespace SInline.Operational
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

def Reads (names : Name → Name) (f : Frame) (s : State) (g : Frame) (t : State) : Prop :=
  ∀ n, Sound (f.read s n) (g.read t (names n))

structure PublicState (s t : State) : Prop where
  memory : s.mem = t.mem
  initialized : s.initialized = t.initialized

structure Declarations (names : Name → Name) (f g : Frame) : Prop where
  mapped : ∀ n binding, f.binding n = .ok binding →
    ∃ target, g.binding (names n) = .ok target ∧ target.decl.ty = binding.decl.ty

theorem read_write (names : Name → Name) (injective : Function.Injective names)
    (f g : Frame) (s t : State) (reads : Reads names f s g t)
    (distinctSource : CellDistinct f) (distinctTarget : CellDistinct g)
    (source : f.binding n = .ok binding) (target : g.binding (names n) = .ok targetBinding) :
    Reads names f (s.setCell binding.cell value) g (t.setCell targetBinding.cell value) := by
  intro query result evaluated
  by_cases same : query = n
  · subst query
    rw [read_setCell_same source] at evaluated
    cases evaluated
    exact read_setCell_same target
  · rw [read_setCell_other distinctSource source same] at evaluated
    rw [read_setCell_other distinctTarget target (fun equal => same (injective equal))]
    exact reads query result evaluated

theorem write (names : Name → Name) (injective : Function.Injective names)
    (f g : Frame) (s t sourceAfter : State) (reads : Reads names f s g t)
    (publicState : PublicState s t) (declarations : Declarations names f g)
    (distinctSource : CellDistinct f) (distinctTarget : CellDistinct g)
    (written : f.write s n value = .ok sourceAfter) :
    ∃ targetAfter, g.write t (names n) value = .ok targetAfter ∧
      Reads names f sourceAfter g targetAfter ∧ PublicState sourceAfter targetAfter := by
  unfold Frame.write at written
  obtain ⟨binding,found,step1⟩ := bind_ok.mp written
  obtain ⟨targetBinding,targetFound,ty⟩ := declarations.mapped n binding found
  by_cases accepted : binding.decl.ty.accepts value = true
  · simp only [accepted,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq] at step1
    subst sourceAfter
    refine ⟨t.setCell targetBinding.cell value,?_,read_write names injective f g s t reads
      distinctSource distinctTarget found targetFound,⟨publicState.memory,publicState.initialized⟩⟩
    simp only [Frame.write,targetFound,ty,accepted,↓reduceIte,Bind.bind,Except.bind]
    rfl
  · simp only [accepted,↓reduceIte] at step1; contradiction

theorem assignment (names buffers : Name → Name) (injective : Function.Injective names)
    (f g : Frame) (s t sourceAfter : State) (reads : Reads names f s g t)
    (publicState : PublicState s t) (declarations : Declarations names f g)
    (distinctSource : CellDistinct f) (distinctTarget : CellDistinct g)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval f s (.len n))
      (Showcase.FragmentV1.eval g t (.len (buffers n))))
    (evaluated : Showcase.FragmentV1.eval f s expression = .ok value)
    (written : f.write s n value = .ok sourceAfter) :
    ∃ targetAfter, Showcase.FragmentV1.eval g t (Alpha.expr names buffers expression) = .ok value ∧
      g.write t (names n) value = .ok targetAfter ∧ Reads names f sourceAfter g targetAfter ∧
      PublicState sourceAfter targetAfter := by
  obtain ⟨targetAfter,written',reads',public'⟩ := write names injective f g s t sourceAfter reads publicState
    declarations distinctSource distinctTarget written
  exact ⟨targetAfter,Alpha.eval_preserved reads lengths expression value evaluated,written',reads',public'⟩

theorem public_store (paired : PublicState s t) :
    PublicState (Hoare.storedState s buffer field address value site)
      (Hoare.storedState t buffer field address value site) := by
  constructor
  · simp only [Hoare.storedState,recordAccess,State.markInitialized,paired.memory]
  · simp only [Hoare.storedState,recordAccess,State.markInitialized,paired.initialized]

#print axioms assignment
end SInline.Operational
