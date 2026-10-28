import S6.ScanLine.CursorScope

/-!
[inferred] Extensional local effects compose without recording a branch history.
-- @ref LLP 0002.003.001#8-the-s6-pilot — transport every shared observation through cursor-only loops.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
variable {s t u : Scope} {frame : Frame} {ir : State}

structure LocalEffect (writes : List String) (s t : Scope) : Prop where
  heap : t.context.heap = s.context.heap
  buffers : t.context.buffers = s.context.buffers
  reservations : t.context.reservations = s.context.reservations
  loans : t.loans = s.loans
  readonly : ∀ name, name ∉ writes → t.readonly.contains name = s.readonly.contains name
  reads : ∀ name, name ∉ writes → t.context.read name = s.context.read name

namespace LocalEffect
theorem refl : LocalEffect writes s s := ⟨rfl,rfl,rfl,rfl,fun _ _ => rfl,fun _ _ => rfl⟩

theorem trans (first : LocalEffect writes s t) (last : LocalEffect writes t u) :
    LocalEffect writes s u :=
  ⟨last.heap.trans first.heap,last.buffers.trans first.buffers,
    last.reservations.trans first.reservations,last.loans.trans first.loans,
    (fun n hn => (last.readonly n hn).trans (first.readonly n hn)),
    fun n hn => (last.reads n hn).trans (first.reads n hn)⟩

theorem put (member : name ∈ writes) : LocalEffect writes s (S6.ScanLine.put s name value) := by
  refine ⟨rfl,rfl,rfl,rfl,fun _ _ => rfl,?_⟩
  intro other absent
  exact read_set_other _ _ _ _ (fun same => absent (same ▸ member))

theorem bind (member : name ∈ writes) : LocalEffect writes s (S6.ScanLine.bind s name mutable_ value) := by
  refine ⟨rfl,rfl,rfl,rfl,?_,?_⟩
  · intro other absent
    have different : other ≠ name := fun same => absent (same ▸ member)
    cases mutable_ <;> simp [S6.ScanLine.bind,different,Ne.symm different]
  · intro other absent
    exact read_set_other _ _ _ _ (fun same => absent (same ▸ member))

theorem widen (effect : LocalEffect small s t) (subset : ∀ name ∈ small, name ∈ large) :
    LocalEffect large s t :=
  ⟨effect.heap,effect.buffers,effect.reservations,effect.loans,
    fun n hn => effect.readonly n (fun member => hn (subset n member)),
    fun n hn => effect.reads n (fun member => hn (subset n member))⟩

theorem machineRead (effect : LocalEffect writes s t) (absent : name ∉ writes) :
    Surface.machineRead t.context t.loans name = Surface.machineRead s.context s.loans name := by
  simp only [Surface.machineRead,effect.loans,effect.reads name absent]

theorem allowed (effect : LocalEffect writes s t) (absent : name ∉ writes)
    (writable : (s.readonly.contains name || s.loans.contains name) = false) :
    (t.readonly.contains name || t.loans.contains name) = false := by
  rw [effect.readonly name absent,effect.loans]
  exact writable

theorem shared_scan (effect : LocalEffect writes s t)
    (state : "s" ∉ writes) (column : "bad_col" ∉ writes)
    (shared : SharedStateAgree scanLineFn frame ir s.context) :
    SharedStateAgree scanLineFn frame ir t.context := by
  refine ⟨by simpa only [effect.heap] using shared.1,
    by simpa only [effect.heap] using shared.2.1,?_⟩
  intro param member names inout_ name named
  obtain ⟨v,read,irRead⟩ := shared.2.2 param member names inout_ name named
  refine ⟨v,?_,irRead⟩
  dsimp only [scalarizedValue] at read ⊢
  rw [effect.reads]
  · exact read
  · rcases scan_inout_roots member inout_ named with root | root
    · simpa only [root] using state
    · simpa only [root] using column
end LocalEffect

end S6.ScanLine
