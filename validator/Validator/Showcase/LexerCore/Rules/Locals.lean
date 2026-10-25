import Validator.Showcase.LexerCore.Rules.Paths

/-!
[inferred] Adapted from C1's in-progress generic rules (read 2026-10-25); local copy for later deduplication.
[inferred] Local-cell rules independent of the lexer and its allocation scheme.
Only cell injectivity is required; root identities and cell numbers stay abstract.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit locals and aliased calls.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

variable {f : Frame} {b d : Binding} {s t u : State} {n m : Name} {v : Value}
  {locals : List Local} {decl : Local} {readonly : List Name}

def CellDistinct (f : Frame) : Prop := (f.bindings.map (·.cell)).Pairwise (· ≠ ·)

theorem binding_member (h : f.binding n = .ok b) : b ∈ f.bindings := by
  unfold Frame.binding at h
  cases he : f.bindings.find? (·.decl.name == n) with
  | none => simp [he, Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure] at h
  | some d =>
    simp [he, Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure] at h
    subst d
    exact List.mem_of_find?_eq_some he

theorem binding_name (h : f.binding n = .ok b) : b.decl.name = n := by
  unfold Frame.binding at h
  cases he : f.bindings.find? (·.decl.name == n) with
  | none => simp [he, Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure] at h
  | some d =>
    simp [he, Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure] at h
    subst d
    have hn : (b.decl.name == n) = true := @List.find?_some Binding (fun x : Binding => x.decl.name == n) b f.bindings he
    exact of_decide_eq_true hn

theorem cell_injective (h : CellDistinct f) (hb : b ∈ f.bindings)
    (hd : d ∈ f.bindings) (same : b.cell = d.cell) : b = d := by
  have hh : ∀ (xs : List Binding), (xs.map (·.cell)).Pairwise (· ≠ ·) →
      b ∈ xs → d ∈ xs → b.cell = d.cell → b = d := by
    intro xs
    induction xs with
    | nil => simp
    | cons x xs ih =>
      simp only [List.map_cons, List.pairwise_cons, List.mem_map, forall_exists_index,
        and_imp, forall_apply_eq_imp_iff₂, List.mem_cons]
      intro hx ht
      rintro (rfl | hb) (rfl | hd) he
      · rfl
      · exact False.elim (hx d hd he)
      · exact False.elim (hx b hb he.symm)
      · exact ih ht hb hd he
  exact hh f.bindings h hb hd same

theorem read_setCell_same (h : f.binding n = .ok b) :
    f.read (s.setCell b.cell v) n = .ok v := by
  simp [Frame.read, h, State.setCell, Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure]

theorem read_setCell_other (distinct : CellDistinct f) (h : f.binding n = .ok b)
    (other : m ≠ n) : f.read (s.setCell b.cell v) m = f.read s m := by
  unfold Frame.read
  cases hd : f.binding m with
  | error e => rfl
  | ok d =>
    have ne : d.cell ≠ b.cell := by
      intro he
      have eq := cell_injective distinct (binding_member hd) (binding_member h) he
      have hn := binding_name h
      have hm := binding_name hd
      exact other (hm.symm.trans ((congrArg (·.decl.name) eq).trans hn))
    simp [hd, State.setCell, ne, Bind.bind, Except.bind, Pure.pure, Except.pure]

/-- A local-only update preserves all byte state, the cell allocator, and every
cell outside the active frame. Protected names are also preserved. -/
def LocalEffect (f : Frame) (readonly : List Name) (s t : State) : Prop :=
  t.nextCell = s.nextCell ∧ t.mem = s.mem ∧ t.initialized = s.initialized ∧
  t.accesses = s.accesses ∧
  (∀ cell, (∀ b ∈ f.bindings, b.cell ≠ cell) → t.cells cell = s.cells cell) ∧
  (∀ n ∈ readonly, f.read t n = f.read s n)

theorem LocalEffect.refl (f : Frame) (readonly : List Name) (s : State) :
    LocalEffect f readonly s s := by
  exact ⟨rfl, rfl, rfl, rfl, fun _ _ => rfl, fun _ _ => rfl⟩

theorem LocalEffect.trans (h : LocalEffect f readonly s t)
    (k : LocalEffect f readonly t u) : LocalEffect f readonly s u := by
  exact ⟨k.1.trans h.1, k.2.1.trans h.2.1, k.2.2.1.trans h.2.2.1,
    k.2.2.2.1.trans h.2.2.2.1, fun c hc => (k.2.2.2.2.1 c hc).trans (h.2.2.2.2.1 c hc),
    fun n hn => (k.2.2.2.2.2 n hn).trans (h.2.2.2.2.2 n hn)⟩

theorem localEffect_setCell (distinct : CellDistinct f) (h : f.binding n = .ok b)
    (unprotected : n ∉ readonly) : LocalEffect f readonly s (s.setCell b.cell v) := by
  refine ⟨rfl, rfl, rfl, rfl, ?_, ?_⟩
  · intro cell hc
    have ne := (hc b (binding_member h)).symm
    simp [State.setCell, ne]
  · intro m hm
    exact read_setCell_other distinct h (by intro he; subst m; exact unprotected hm)

theorem binding_of_decl (shape : f.bindings.map (·.decl) = locals)
    (h : locals.find? (·.name == n) = some decl) :
    ∃ b, f.binding n = .ok b ∧ b.decl = decl := by
  rw [← shape, List.find?_map] at h
  cases hb : f.bindings.find? (·.decl.name == n) with
  | none => simp [Function.comp_def, hb] at h
  | some b =>
    have he : b.decl = decl := by simpa [Function.comp_def, hb] using h
    exact ⟨b, by simp [Frame.binding, hb, Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure], he⟩

theorem checked_assign (p : Program) (a : EntryInput) (c : Config)
    (value : eval c.frame c.state e = .ok v)
    (write : c.frame.write c.state dst v = .ok s) :
    Checked p a (.assign dst e) c .normal [] { c with state := s } := by
  have hm : s.mem = c.state.mem ∧ s.accesses = c.state.accesses := by
    unfold Frame.write at write
    cases hb : c.frame.binding dst with
    | error msg => simp [hb, Bind.bind, Except.bind, Pure.pure, Except.pure] at write
    | ok b =>
      simp only [hb, Bind.bind, Except.bind] at write
      split at write
      · simp only [Pure.pure, Except.pure, Except.ok.injEq] at write
        cases write
        exact ⟨rfl, rfl⟩
      · contradiction
  apply checked_step p a c _
  · simp only [step, perform, performStmt, value, Bind.bind, Except.bind, write]; rfl
  · rfl
  · rfl
  · exact Or.inl hm.2
  · rw [hm.1]; exact immutable_refl p a _

#print axioms read_setCell_other
#print axioms checked_assign
end Validator.Showcase.FragmentV1.Hoare.CoreRules
