import Validator.Showcase.FragmentV1Hoare

/-!
[inferred] Adapted from C1's in-progress generic rules (read 2026-10-25); local copy for later deduplication.
[inferred] Scope-local path combinators for helper proofs. Administrative steps
are counted, while the final return instruction remains pending, as `Segment`
requires. These rules do not execute or assume a return into the caller.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structured exits.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

/-- A checked path ending at a scope-local exit. Useful below `Triple`, when
the initial configuration and its continuation are already fixed. -/
def Checked (p : Program) (a : EntryInput) (stmt : Stmt) (c : Config)
    (exit_ : ControlExit) (values : List Value) (t : Config) : Prop :=
  ∃ count, Segment p stmt c exit_ values t count ∧
    AccessSafe p a count { c with todo := .stmt stmt :: c.todo } ∧
    ImmutablePreserved p a c.state.mem t.state.mem

noncomputable def Checked.count (h : Checked p a stmt c exit_ values t) : Nat := h.choose

theorem Checked.segment (h : Checked p a stmt c exit_ values t) :
    Segment p stmt c exit_ values t h.count := h.choose_spec.1

theorem Checked.safe (h : Checked p a stmt c exit_ values t) :
    AccessSafe p a h.count { c with todo := .stmt stmt :: c.todo } := h.choose_spec.2.1

theorem Checked.immutable (h : Checked p a stmt c exit_ values t) :
    ImmutablePreserved p a c.state.mem t.state.mem := h.choose_spec.2.2

/-- Strengthen the precondition and weaken each of the four exit posts. -/
theorem triple_consequence (h : Triple p a pre stmt post)
    (weaken : ∀ c, pre' c → pre c)
    (strengthen : ∀ exit_ vs c, post.at exit_ vs c → post'.at exit_ vs c) :
    Triple p a pre' stmt post' := by
  intro c hc
  obtain ⟨exit_, vs, t, n, path, hp, hs, hm⟩ := h c (weaken c hc)
  exact ⟨exit_, vs, t, n, path, strengthen _ _ _ hp, hs, hm⟩

theorem function_consequence (h : FunctionSummary p a name pre post)
    (weaken : ∀ c, pre' c → pre c)
    (strengthen : ∀ exit_ vs c, post.at exit_ vs c → post'.at exit_ vs c) :
    FunctionSummary p a name pre' post' := by
  intro fn lookup
  exact triple_consequence (h fn lookup) (fun c hc => ⟨hc.1, weaken c hc.2⟩) strengthen

theorem immutable_refl (p : Program) (a : EntryInput) (m : Mem) :
    ImmutablePreserved p a m m := by intro r hr hw addr ha; rfl

theorem Checked.triple (h : ∀ c, pre c → ∃ exit_ vs t,
    Checked p a stmt c exit_ vs t ∧ post.at exit_ vs t) :
    Triple p a pre stmt post := by
  intro c hc
  obtain ⟨exit_, vs, t, h, hp⟩ := h c hc
  exact ⟨exit_, vs, t, h.count, h.segment, hp, h.safe, h.immutable⟩

/-- Prefix a segment by actual checked small steps. The continuation and
caller stack must agree; neither is inferred from equal scalar state. -/
theorem Checked.prefix (h : Checked p a body d exit_ vs t)
    (path : Steps p n { c with todo := .stmt stmt :: c.todo }
      { d with todo := .stmt body :: d.todo })
    (rest : d.todo = c.todo) (scope : d.callers = c.callers)
    (safe : AccessSafe p a n { c with todo := .stmt stmt :: c.todo })
    (immutable : ImmutablePreserved p a c.state.mem d.state.mem) :
    Checked p a stmt c exit_ vs t := by
  refine ⟨n+h.count, ?_, access_safe_append path safe h.safe,
    immutable_trans immutable h.immutable⟩
  cases h.segment with
  | normal hp hr hs => exact .normal (path.trans hp) (hr.trans rest) (hs.trans scope)
  | returned hp hr hs hv => exact .returned (path.trans hp) hr (hs.trans scope) hv
  | breakLoop hp hr hs => exact .breakLoop (path.trans hp) hr (hs.trans scope)
  | continueLoop hp hr hs => exact .continueLoop (path.trans hp) hr (hs.trans scope)

theorem checked_skip (p : Program) (a : EntryInput) (c : Config) :
    Checked p a .skip c .normal [] c := by
  refine ⟨1, .normal (.single (step_skip p c)) rfl rfl, ?_, immutable_refl p a c.state.mem⟩
  exact ⟨Or.inl rfl, trivial⟩

/-- Returning is a zero-step segment, with expression evaluation at the
pending return rather than at function entry. -/
theorem checked_return (p : Program) (a : EntryInput) (c : Config)
    (values : evalList c.frame c.state es = .ok vs) :
    Checked p a (.ret es) c .returned vs { c with todo := .stmt (.ret es) :: c.todo } := by
  exact ⟨0, .returned (.refl _) rfl rfl values, trivial, immutable_refl p a c.state.mem⟩

theorem checked_step (p : Program) (a : EntryInput) (c t : Config)
    (h : step p { c with todo := .stmt stmt :: c.todo } = .next t)
    (rest : t.todo = c.todo) (scope : t.callers = c.callers)
    (safe : SafeTransition p a c.state t.state)
    (immutable : ImmutablePreserved p a c.state.mem t.state.mem) :
    Checked p a stmt c .normal [] t := by
  refine ⟨1, .normal (.single h) rest scope, ?_, immutable⟩
  simp only [AccessSafe, h]
  exact ⟨safe, trivial⟩

/-- Normal sequencing uses the actual continuation of the first statement.+Early exits have a separate rule below. -/
theorem checked_seq (first : Checked p a left { c with todo := .stmt right :: c.todo }
    .normal [] middle)
    (second : Checked p a right { middle with todo := c.todo } exit_ vs t) :
    Checked p a (.seq left right) c exit_ vs t := by
  cases first.segment with
  | normal hp hr hs =>
    have path : Steps p (first.count+1)
        { c with todo := .stmt (.seq left right) :: c.todo }
        { { middle with todo := c.todo } with todo := .stmt right :: c.todo } := by
      have h := Steps.cons (step_seq p c left right) hp
      have he : middle = { middle with todo := .stmt right :: c.todo } := by
        cases middle; simp_all
      simpa only [← he] using h
    apply second.prefix path rfl hs
    · have hsafe : AccessSafe p a (first.count+1)
          { c with todo := .stmt (.seq left right) :: c.todo } := by
        rw [AccessSafe, step_seq]
        exact ⟨Or.inl rfl, first.safe⟩
      exact hsafe
    · exact first.immutable

theorem checked_seq_exit (first : Checked p a left
    { c with todo := .stmt right :: c.todo } exit_ vs t) (early : exit_ ≠ .normal) :
    Checked p a (.seq left right) c exit_ vs t := by
  refine ⟨first.count+1, ?_, ?_, first.immutable⟩
  · cases first.segment with
    | normal => exact False.elim (early rfl)
    | returned hp hr hs hv => exact .returned (.cons (step_seq p c left right) hp) hr hs hv
    | breakLoop hp hr hs => exact .breakLoop (.cons (step_seq p c left right) hp) hr hs
    | continueLoop hp hr hs => exact .continueLoop (.cons (step_seq p c left right) hp) hr hs
  · rw [AccessSafe, step_seq]
    exact ⟨Or.inl rfl, first.safe⟩

/-- Conditional preparation is a real segment; its successful boolean test
selects the branch. No assumption is made about an unselected branch. -/
theorem checked_ite (cond : Expr) (first : Checked p a prep
    { c with todo := .branch cond yes no :: c.todo } .normal [] middle)
    (test : evalBool middle.frame middle.state cond = .ok b)
    (branch : Checked p a (if b then yes else no) { middle with todo := c.todo } exit_ vs t) :
    Checked p a (.ite prep cond yes no) c exit_ vs t := by
  cases first.segment with
  | normal hp hr hs =>
    have hstart : step p { c with todo := .stmt (.ite prep cond yes no) :: c.todo } =
        .next { c with todo := .stmt prep :: .branch cond yes no :: c.todo } := rfl
    have htest : step p middle = .next
        { middle with todo := .stmt (if b then yes else no) :: c.todo } := by
      simp only [step, perform, hr, test]
      rfl
    have path := (Steps.single hstart).trans (hp.trans (Steps.single htest))
    apply branch.prefix path rfl hs
    · apply access_safe_append (.single hstart)
      · exact ⟨Or.inl rfl, trivial⟩
      · apply access_safe_append hp first.safe
        simp only [AccessSafe, htest]
        exact ⟨Or.inl rfl, trivial⟩
    · exact first.immutable

#print axioms checked_seq
#print axioms checked_ite
end Validator.Showcase.FragmentV1.Hoare.CoreRules
