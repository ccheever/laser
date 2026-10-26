import S4Shape.V2.Scan.Code
import Validator.Showcase.LexerCore.Effects

/-!
[inferred] A simulation chunk retains the actual source/target small steps,
all prefix-access checks, immutable bytes, and the active return scope.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finite source simulation with separate fuel witnesses.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

/-- Both endpoints are in the scan's own frame; nested calls are permitted
inside the path. This prevents accepting a nested callee's pending return. -/
def Path (p : Program) (a : EntryInput) (c t : Config) : Prop :=
  ∃ n, Steps p n c t ∧ AccessSafe p a n c ∧
    ImmutablePreserved p a c.state.mem t.state.mem ∧
    t.frame = c.frame ∧ t.callers = c.callers

noncomputable def Path.count (h : Path p a c t) : Nat := h.choose

theorem Path.steps (h : Path p a c t) : Steps p h.count c t := h.choose_spec.1

theorem Path.safe (h : Path p a c t) : AccessSafe p a h.count c := h.choose_spec.2.1

theorem Path.immutable (h : Path p a c t) :
    ImmutablePreserved p a c.state.mem t.state.mem := h.choose_spec.2.2.1

theorem Path.frame (h : Path p a c t) : t.frame = c.frame := h.choose_spec.2.2.2.1

theorem Path.callers (h : Path p a c t) : t.callers = c.callers := h.choose_spec.2.2.2.2

theorem Path.refl (p : Program) (a : EntryInput) (c : Config) : Path p a c c :=
  ⟨0,.refl _,trivial,by intro r hr hw addr ha; rfl,rfl,rfl⟩

theorem Path.trans (h : Path p a c t) (k : Path p a t u) : Path p a c u :=
  ⟨h.count+k.count,h.steps.trans k.steps,access_safe_append h.steps h.safe k.safe,
    immutable_trans h.immutable k.immutable,k.frame.trans h.frame,k.callers.trans h.callers⟩

theorem Path.todoStep (p : Program) (a : EntryInput) (c : Config)
    (h : step p c = .next { c with todo := todo }) : Path p a c { c with todo := todo } := by
  refine ⟨1,.single h,?_,by intro r hr hw addr ha; rfl,rfl,rfl⟩
  simp only [AccessSafe,h]
  exact ⟨Or.inl rfl,trivial⟩

theorem Path.of_checked (h : CoreRules.Checked p a stmt c .normal [] t)
    (frame : t.frame = c.frame) :
    Path p a { c with todo := .stmt stmt :: c.todo } t := by
  have callers : t.callers = c.callers := by cases h.segment <;> assumption
  exact ⟨h.count,h.segment.path,h.safe,h.immutable,frame,callers⟩

/-- A scope-local returned segment, with its real pending return expression. -/
def Returned (c : Config) : Prop :=
  ∃ es tail vs, c.todo = .stmt (.ret es) :: tail ∧ evalList c.frame c.state es = .ok vs

theorem paired_runs_of_paths
    (frozen : Path lexerS3 af { c with todo := .stmt LaserFragment.fn_934.body :: c.todo } t)
    (variant : Path shapeProgram av { d with todo := .stmt shapeScan.body :: d.todo } u)
    (frozenReturn : Returned t) (variantReturn : Returned u) :
    Nonempty (PairedRuns LaserFragment.fn_934 shapeScan af av c d) := by
  obtain ⟨es,tail,vs,pending,values⟩ := frozenReturn
  obtain ⟨esV,tailV,vsV,pendingV,valuesV⟩ := variantReturn
  exact ⟨⟨vs,vsV,t,u,frozen.count,variant.count,
    .returned frozen.steps pending frozen.callers values,
    .returned variant.steps pendingV variant.callers valuesV,
    frozen.safe,variant.safe,frozen.immutable,variant.immutable⟩⟩

#print axioms Path.trans
#print axioms paired_runs_of_paths
end S4Shape.V2.ScanProgress
