import SInline.Expression

/-!
[inferred] Only live source cells require an injective image. A cloned private
home may be reused after its old source cell leaves the live domain. Source
undefined cells impose no value requirement on a reused target home.
-- @ref LLP 0002.003#118-s4-the-route — preserve caller cells and direct inout aliases across different private frames.
-/
namespace SInline.Alpha
open Validator Showcase.FragmentV1 Hoare.Symbolic

structure CellRelation (live : Nat → Prop) (rename : Nat → Nat) (s t : State) : Prop where
  injective : ∀ i j, live i → live j → rename i = rename j → i = j
  values : ∀ i v, live i → s.cells i = some v → t.cells (rename i) = some v

structure Bindings (live : Nat → Prop) (rename : Nat → Nat)
    (names : Name → Name) (f g : Frame) : Prop where
  mapped : ∀ n b, f.binding n = .ok b → live b.cell ∧
    ∃ d, g.binding (names n) = .ok d ∧ d.cell = rename b.cell ∧ d.decl.ty = b.decl.ty

theorem CellRelation.setCell (h : CellRelation live rename s t) (inside : live cell) :
    CellRelation live rename (s.setCell cell v) (t.setCell (rename cell) v) := by
  refine ⟨h.injective, ?_⟩
  intro i w hi value
  by_cases same : i = cell
  · subst i
    simp only [State.setCell, ↓reduceIte, Option.some.injEq] at value
    subst w
    simp only [State.setCell, ↓reduceIte]
  · have distinct : rename i ≠ rename cell := by
      intro eq
      exact same (h.injective _ _ hi inside eq)
    simp only [State.setCell, same, ↓reduceIte] at value
    simp only [State.setCell, distinct, ↓reduceIte]
    exact h.values i w hi value

theorem Bindings.read (bindings : Bindings live rename names f g)
    (cells : CellRelation live rename s t) (n : Name) :
    Sound (f.read s n) (g.read t (names n)) := by
  intro v value
  unfold Frame.read at value
  obtain ⟨b, bound, value⟩ := bind_ok.mp value
  obtain ⟨inside, d, target, cell, _⟩ := bindings.mapped n b bound
  have stored : s.cells b.cell = some v := by
    cases h : s.cells b.cell <;> simp_all [Option.toExcept]
  simp only [Frame.read, target, cell, Bind.bind, Except.bind,
    cells.values _ _ inside stored, Option.toExcept]

theorem Bindings.write (bindings : Bindings live rename names f g)
    (cells : CellRelation live rename s t) (written : f.write s n v = .ok s') :
    ∃ t', g.write t (names n) v = .ok t' ∧ CellRelation live rename s' t' ∧
      t'.mem = t.mem ∧ t'.initialized = t.initialized ∧ t'.accesses = t.accesses := by
  unfold Frame.write at written
  obtain ⟨b, bound, written⟩ := bind_ok.mp written
  obtain ⟨inside, d, target, cell, ty⟩ := bindings.mapped n b bound
  have accepted : b.decl.ty.accepts v = true := by
    by_cases h : b.decl.ty.accepts v = true
    · exact h
    · simp [h] at written
  have state : s' = s.setCell b.cell v := by
    simpa only [accepted, ↓reduceIte, Pure.pure, Except.pure, Except.ok.injEq] using written.symm
  subst s'
  refine ⟨t.setCell (rename b.cell) v, ?_, cells.setCell inside, rfl, rfl, rfl⟩
  simp only [Frame.write, target, ty, cell, accepted, ↓reduceIte, Bind.bind, Except.bind]
  rfl

/-- Inout aliases are part of the cell map: two source names with the same
cell map to the same target cell, including when their spellings differ. -/
theorem Bindings.alias (bindings : Bindings live rename names f g)
    (left : f.binding n = .ok b) (right : f.binding m = .ok c)
    (alias : b.cell = c.cell) :
    ∃ d e, g.binding (names n) = .ok d ∧ g.binding (names m) = .ok e ∧ d.cell = e.cell := by
  obtain ⟨_, d, hd, cd, _⟩ := bindings.mapped n b left
  obtain ⟨_, e, he, ce, _⟩ := bindings.mapped m c right
  exact ⟨d,e,hd,he,cd.trans ((congrArg rename alias).trans ce.symm)⟩

#print axioms Bindings.read
#print axioms Bindings.write
#print axioms Bindings.alias
end SInline.Alpha
