import S4Shape.Callee.Assembly

/-!
[inferred] Consume the existing FunctionRefines form at a prepared call site.
Preparation/admission and resumed-state alignment remain local obligations.
Neither callee is assumed to have the same body or the same step count.
-- @ref LLP 0002.003#118-s4-the-route — substitute refined callees in real frozen paths and retain the exact caller continuation.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem cancel_prefix (prefix_ : Steps p k c middle) (path : Steps p n c t)
    (bound : k ≤ n) : Steps p (n-k) middle t := by
  induction prefix_ generalizing n with
  | refl c => simpa using path
  | @cons c next k middle first rest ih =>
    cases path with
    | refl => omega
    | @cons c next' n t first' tail =>
      have equal : next' = next := Transition.next.inj (first'.symm.trans first)
      subst next'
      simpa using ih tail (by omega)

structure CallSetup (p : Program) (fn : Function) (caller base : Config) where
  destinations : List Name
  name : Name
  arguments : List CallArg
  site : Site
  rest : List Task
  todo : caller.todo = .stmt (.call destinations name arguments site) :: rest
  empty : base.todo = []
  prepared : prepareCall p {caller with todo := rest} destinations name arguments =
    .ok {base with todo := [.stmt fn.body]}

structure PreparedPair (q : Program) (fn vn : Function) (P : EntryInput → Config → Prop)
    (c d : Config) where
  entry : Invocation q fn vn P
  frozen : CallSetup lexerS3 fn c entry.frozen
  variant : CallSetup q vn d entry.variant

/-- A next-only prefix cannot run past an actual halt. Unlike a local Segment
return, the root boundary supplies this fact without a scope-confinement row. -/
theorem prefix_bound_of_halt (path : Steps p n c boundary)
    (halt : step p boundary = .halt outcome final) (prefix_ : Steps p k c resumed) : k ≤ n := by
  induction path generalizing k with
  | refl c =>
    cases prefix_ with
    | refl => omega
    | cons first rest => rw [halt] at first; cases first
  | @cons c middle n boundary first rest ih =>
    cases prefix_ with
    | refl => omega
    | @cons c middle' k resumed first' tail =>
      have same : middle' = middle := Transition.next.inj (first'.symm.trans first)
      subst middle'
      have bound := ih halt tail
      omega

theorem call_steps (setup : CallSetup p fn caller base)
    (segment : Segment p fn.body base .returned vs t n)
    (returned : returnValues t vs = .ok (.next resumed)) :
    Steps p (n+2) caller resumed := by
  have first : step p caller = .next {base with todo := [.stmt fn.body]} := by
    have h := step_call p {caller with todo := setup.rest} _
      setup.destinations setup.name setup.arguments setup.site setup.prepared
    have todo := setup.todo
    have restored : {caller with todo := (.stmt
        (.call setup.destinations setup.name setup.arguments setup.site) :: setup.rest)} = caller := by
      cases caller
      simp_all
    exact restored ▸ h
  have middle : Steps p n {base with todo := [.stmt fn.body]} t := by
    simpa only [setup.empty] using segment.path
  cases segment with
  | returned path pending scope evaluated =>
    have last : step p t = .next resumed := step_pending_return ⟨_,_,pending,evaluated⟩ returned
    simpa only [Nat.add_assoc,Nat.add_comm,Nat.add_left_comm] using
      (Steps.single first).trans (middle.trans (.single last))

theorem call_prefix (setup : CallSetup p fn caller base)
    (segment : Segment p fn.body base .returned vs t n)
    (safe : AccessSafe p a n {base with todo := .stmt fn.body :: base.todo})
    (immutable : ImmutablePreserved p a base.state.mem t.state.mem)
    (returned : returnValues t vs = .ok (.next resumed)) :
    Nonempty (Prefix p a caller resumed) := by
  have emptyBase : {base with todo := []} = base := by
    have empty := setup.empty
    cases base
    simp_all
  apply call_segment_prefix p a caller {base with todo := [.stmt fn.body]} t resumed
    setup.destinations setup.name setup.arguments setup.site setup.rest fn.body vs n
    setup.todo setup.prepared rfl
  · simpa only [emptyBase] using segment
  · simpa only [setup.empty] using safe
  · exact immutable
  · exact returned

/-- The exact residual after callee substitution: check both returns, preserve
the caller relation, and show that the chosen frozen call finishes inside the
current frozen prefix. It is smaller than CallsReplay: it contains no target
execution, safety, immutability or call-decomposition hypothesis. -/
def ResumeAligned (setup : PreparedPair q fn vn P c d)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (R : Config → Config → Prop) (budget : Nat) : Prop :=
  ∀ vs t u n k,
    Segment lexerS3 fn.body setup.entry.frozen .returned vs t n →
    Segment q vn.body setup.entry.variant .returned vs u k →
    ExitPair fn vn (Public setup.entry.af) (writes setup.entry.af setup.entry.frozen)
      mutable setup.entry.frozen setup.entry.variant setup.entry.entries t u →
    ∃ resumedF resumedV,
      returnValues t vs = .ok (.next resumedF) ∧
      returnValues u vs = .ok (.next resumedV) ∧ R resumedF resumedV ∧ n+2 ≤ budget

def ResumeData (setup : PreparedPair q fn vn P c d)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (R : Config → Config → Prop) : Prop :=
  ∀ vs t u n k,
    Segment lexerS3 fn.body setup.entry.frozen .returned vs t n →
    Segment q vn.body setup.entry.variant .returned vs u k →
    ExitPair fn vn (Public setup.entry.af) (writes setup.entry.af setup.entry.frozen)
      mutable setup.entry.frozen setup.entry.variant setup.entry.entries t u →
    ∃ resumedF resumedV,
      returnValues t vs = .ok (.next resumedF) ∧
      returnValues u vs = .ok (.next resumedV) ∧ R resumedF resumedV

theorem resumeAligned_of_halt (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (setup : PreparedPair q fn vn P c d) (path : Steps lexerS3 budget c boundary)
    (halt : step lexerS3 boundary = .halt outcome final)
    (resume : ResumeData setup writes mutable R) : ResumeAligned setup writes mutable R budget := by
  intro vs t u n k frozen variant exit_
  obtain ⟨resumedF,resumedV,returnedF,returnedV,related⟩ := resume vs t u n k frozen variant exit_
  exact ⟨resumedF,resumedV,returnedF,returnedV,related,
    prefix_bound_of_halt path halt (call_steps setup.frozen frozen returnedF)⟩

/-- Both prefixes are actual safe call executions. The source cut is recovered
by deterministic prefix cancellation against the supplied frozen path. -/
theorem call_cut_of_refines
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (refines : FunctionRefines q fn vn P writes mutable)
    (setup : PreparedPair q fn vn P c d)
    (path : Steps lexerS3 budget c final)
    (resume : ResumeAligned setup writes mutable R budget) :
    Nonempty (Cut lexerS3 q setup.entry.av R c d final budget) := by
  let i := setup.entry
  obtain ⟨vs,t,u,n,k,frozen,variant,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  obtain ⟨resumedF,resumedV,returnedF,returnedV,paired,bounded⟩ :=
    resume vs t u n k frozen variant exit_
  have frozenPrefix := call_steps setup.frozen frozen returnedF
  obtain ⟨variantPrefix⟩ := call_prefix setup.variant variant safeV immutableV returnedV
  exact ⟨⟨n+2,by omega,bounded,resumedF,resumedV,frozenPrefix,
    cancel_prefix frozenPrefix path bounded,variantPrefix,paired⟩⟩

theorem call_cut_of_refines_to_halt
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (refines : FunctionRefines q fn vn P writes mutable)
    (setup : PreparedPair q fn vn P c d) (path : Steps lexerS3 budget c boundary)
    (halt : step lexerS3 boundary = .halt outcome final)
    (resume : ResumeData setup writes mutable R) :
    Nonempty (Cut lexerS3 q setup.entry.av R c d boundary budget) :=
  call_cut_of_refines writes mutable refines setup path
    (resumeAligned_of_halt writes mutable setup path halt resume)

#print axioms cancel_prefix
#print axioms call_steps
#print axioms call_prefix
#print axioms call_cut_of_refines
#print axioms prefix_bound_of_halt
#print axioms call_cut_of_refines_to_halt
end S4Shape.Callee
