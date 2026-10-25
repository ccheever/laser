import Validator.Showcase.FragmentV1Lemmas
import Validator.Showcase.LexerS3

/-!
[inferred] (orchestrator) Proof predicates over the existing small-step machine.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — four structured exits, checked annotations.
-/
namespace Validator.Showcase.FragmentV1
namespace Hoare

abbrev Assertion := Config → Prop

structure Posts where
  normal : Assertion
  returned : List Value → Assertion
  breakLoop : Assertion
  continueLoop : Assertion

def Posts.at (q : Posts) (exit_ : ControlExit) (values : List Value) : Assertion :=
  match exit_ with
  | .normal => q.normal
  | .returned => q.returned values
  | .breakLoop => q.breakLoop
  | .continueLoop => q.continueLoop

def Posts.outcome (q : Posts) (out : Outcome) (c : Config) : Prop :=
  match out with
  | .normal => q.normal c
  | .returned vs => q.returned vs c
  | _ => False

/-- Diagnostics and exhaustion never satisfy a successful triple. -/
def RunTriple (p : Program) (a : EntryInput) (pre : Assertion) (post : Posts) : Prop :=
  ∀ c, pre c → ∃ fuel result, run p fuel c = result ∧ post.outcome result.outcome result.config ∧
    AccessSafe p a fuel c ∧ ImmutablePreserved p a c.state.mem result.config.state.mem

def StepTriple (p : Program) (a : EntryInput) (pre : Assertion) (post : Posts) : Prop :=
  ∀ c, pre c → match step p c with
    | .next t => post.normal t ∧ SafeTransition p a c.state t.state
    | .halt out t => post.outcome out t ∧ SafeTransition p a c.state t.state

/-- A segment stops at a scope-local control transfer, before executing it.
This retains return expressions and loop annotations at their real timing.
Nested callees cannot satisfy the enclosing segment's exit. -/
inductive Segment (p : Program) (stmt : Stmt) (c : Config) :
    ControlExit → List Value → Config → Nat → Prop where
  | normal (path : Steps p n { c with todo := .stmt stmt :: c.todo } t)
      (rest : t.todo = c.todo) (scope : t.callers = c.callers) : Segment p stmt c .normal [] t n
  | returned (path : Steps p n { c with todo := .stmt stmt :: c.todo } t)
      (pending : t.todo = .stmt (.ret es) :: rest) (scope : t.callers = c.callers)
      (values : evalList t.frame t.state es = .ok vs) : Segment p stmt c .returned vs t n
  | breakLoop (path : Steps p n { c with todo := .stmt stmt :: c.todo } t)
      (pending : t.todo = .stmt .breakLoop :: rest) (scope : t.callers = c.callers) :
      Segment p stmt c .breakLoop [] t n
  | continueLoop (path : Steps p n { c with todo := .stmt stmt :: c.todo } t)
      (pending : t.todo = .stmt .continueLoop :: rest) (scope : t.callers = c.callers) :
      Segment p stmt c .continueLoop [] t n

theorem Segment.path (h : Segment p stmt c exit_ values t n) :
    Steps p n { c with todo := .stmt stmt :: c.todo } t := by
  cases h <;> assumption

def Triple (p : Program) (a : EntryInput) (pre : Assertion) (stmt : Stmt) (post : Posts) : Prop :=
  ∀ c, pre c → ∃ exit_ values t n, Segment p stmt c exit_ values t n ∧
    post.at exit_ values t ∧ AccessSafe p a n { c with todo := .stmt stmt :: c.todo } ∧
    ImmutablePreserved p a c.state.mem t.state.mem

/-- Root summary includes the final return transition and observation checks. -/
def RootSummary (p : Program) (a : EntryInput) (name : Name)
    (pre : Assertion) (post : Posts) : Prop :=
  RunTriple p a (fun c => c.frame.function = name ∧ c.callers = [] ∧ pre c) post

/-- Helper summaries are scope-local and remain usable with live callers. -/
def FunctionSummary (p : Program) (a : EntryInput) (name : Name)
    (pre : Assertion) (post : Posts) : Prop :=
  ∀ fn, p.function name = .ok fn →
    Triple p a (fun c => c.frame.function = name ∧ pre c) fn.body post

theorem run_consequence (h : RunTriple p a pre post)
    (weaken : ∀ c, pre' c → pre c)
    (strengthen : ∀ out c, post.outcome out c → post'.outcome out c) :
    RunTriple p a pre' post' := by
  intro c hc
  obtain ⟨fuel, result, hr, hq, hs, hm⟩ := h c (weaken c hc)
  exact ⟨fuel, result, hr, strengthen _ _ hq, hs, hm⟩

theorem skip_rule (p : Program) (a : EntryInput) (pre : Assertion) :
    Triple p a pre .skip (Posts.mk pre (fun _ _ => False) (fun _ => False) (fun _ => False)) := by
  intro c hc
  refine ⟨.normal, [], c, 1, .normal (Steps.single (step_skip p c)) rfl rfl, hc, ?_, ?_⟩
  · change SafeTransition p a c.state c.state ∧ True
    exact ⟨Or.inl rfl, trivial⟩
  · intro r hr hw addr ha; rfl

/-- Instantiate a helper summary inside its actual prepared caller context,
then execute its checked return transition to resume that caller. -/
theorem call_summary_rule (p : Program) (a : EntryInput) (caller callee : Config)
    (fn : Function) (dst : List Name) (name : Name) (args : List CallArg) (site : Site)
    (pre : Assertion) (returned : List Value → Assertion) (post : Assertion)
    (prepared : prepareCall p caller dst name args =
      .ok { callee with todo := .stmt fn.body :: callee.todo })
    (summary : Triple p a pre fn.body (Posts.mk (fun _ => False) returned (fun _ => False) (fun _ => False)))
    (admitted : pre callee)
    (entrySafe : SafeTransition p a caller.state callee.state)
    (entryImmutable : ImmutablePreserved p a caller.state.mem callee.state.mem)
    (finish : ∀ vs t, returned vs t → ∃ resumed, step p t = .next resumed ∧
      SafeTransition p a t.state resumed.state ∧
      ImmutablePreserved p a t.state.mem resumed.state.mem ∧ post resumed) :
    ∃ n resumed, Steps p n
      { caller with todo := .stmt (.call dst name args site) :: caller.todo } resumed ∧
      AccessSafe p a n { caller with todo := .stmt (.call dst name args site) :: caller.todo } ∧
      ImmutablePreserved p a caller.state.mem resumed.state.mem ∧ post resumed := by
  obtain ⟨exit_, vs, t, n, segment, hq, hs, hm⟩ := summary callee admitted
  cases exit_ <;> simp only [Posts.at] at hq
  case returned =>
    obtain ⟨resumed, hstep, hsafe, himmutable, hpost⟩ := finish vs t hq
    have first := Steps.single (step_call p caller _ dst name args site prepared)
    have last := Steps.single hstep
    have middle := segment.path
    have safeLast : AccessSafe p a 1 t := by
      simp only [AccessSafe, hstep]
      exact ⟨hsafe, trivial⟩
    have safeMiddle := access_safe_append middle hs safeLast
    have safeFirst : AccessSafe p a 1
        { caller with todo := .stmt (.call dst name args site) :: caller.todo } := by
      simp only [AccessSafe, step_call p caller _ dst name args site prepared]
      exact ⟨entrySafe, trivial⟩
    exact ⟨1+(n+1), resumed, first.trans (middle.trans last),
      access_safe_append first safeFirst safeMiddle,
      immutable_trans entryImmutable (immutable_trans hm himmutable), hpost⟩

/-- A finite safe prefix can include calls or all the administrative loop steps. -/
theorem run_prefix (next : Config → Config) (n : Nat)
    (path : ∀ c, pre c → Steps p n c (next c))
    (safe : ∀ c, pre c → AccessSafe p a n c)
    (immutable : ∀ c, pre c → ImmutablePreserved p a c.state.mem (next c).state.mem)
    (body : RunTriple p a (fun t => ∃ c, pre c ∧ t = next c) post) :
    RunTriple p a pre post := by
  intro c hc
  obtain ⟨fuel, result, hr, hq, hs, hm⟩ := body (next c) ⟨c, hc, rfl⟩
  exact ⟨n+fuel, result, ((path c hc).run_eq fuel).trans hr, hq,
    access_safe_append (path c hc) (safe c hc) hs, immutable_trans (immutable c hc) hm⟩

/-- The prepared callee relation includes actual aliases, not copy-in/out. -/
theorem call_rule (caller callee : Config) (dst : List Name) (name : Name)
    (args : List CallArg) (site : Site)
    (prepared : prepareCall p caller dst name args = .ok callee)
    (summary : RunTriple p a (fun c => c = callee) post)
    (safe : SafeTransition p a caller.state callee.state)
    (immutable : ImmutablePreserved p a caller.state.mem callee.state.mem) :
    ∃ fuel result,
      run p fuel { caller with todo := .stmt (.call dst name args site) :: caller.todo } = result ∧
      post.outcome result.outcome result.config ∧
      AccessSafe p a fuel { caller with todo := .stmt (.call dst name args site) :: caller.todo } ∧
      ImmutablePreserved p a caller.state.mem result.config.state.mem := by
  obtain ⟨fuel, result, hr, hq, hs, hm⟩ := summary callee rfl
  refine ⟨fuel+1, result, ?_, hq, ?_, immutable_trans immutable hm⟩
  · simpa [run, step_call p caller callee dst name args site prepared] using hr
  · simp only [AccessSafe, step_call p caller callee dst name args site prepared]
    exact ⟨safe, hs⟩

/-- Progress includes all invariant/rank checks and every normal/early exit.
The rank is a proof-side invariant; annotations are never axioms. -/
theorem loop_rule (p : Program) (a : EntryInput) (post : Posts) (header : α → Config) (inv : α → Prop) (rank : α → Nat)
    (progress : ∀ x, inv x →
      (∃ fuel result, run p fuel (header x) = result ∧ post.outcome result.outcome result.config ∧
        AccessSafe p a fuel (header x) ∧
        ImmutablePreserved p a (header x).state.mem result.config.state.mem) ∨
      ∃ y n, Steps p n (header x) (header y) ∧ AccessSafe p a n (header x) ∧
        ImmutablePreserved p a (header x).state.mem (header y).state.mem ∧ inv y ∧ rank y < rank x) :
    ∀ x, inv x → ∃ fuel result, run p fuel (header x) = result ∧
      post.outcome result.outcome result.config ∧ AccessSafe p a fuel (header x) ∧
      ImmutablePreserved p a (header x).state.mem result.config.state.mem := by
  suffices ∀ n x, rank x = n → inv x → ∃ fuel result,
      run p fuel (header x) = result ∧ post.outcome result.outcome result.config ∧
      AccessSafe p a fuel (header x) ∧
      ImmutablePreserved p a (header x).state.mem result.config.state.mem by
    intro x hx
    exact this (rank x) x rfl hx
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro x hx hinv
    rcases progress x hinv with done_ | ⟨y, k, path, safe, immutable, hy, decrease⟩
    · exact done_
    · obtain ⟨fuel, result, hr, hq, hs, hm⟩ :=
        ih (rank y) (by omega) y rfl hy
      exact ⟨k+fuel, result, (path.run_eq fuel).trans hr, hq,
        access_safe_append path safe hs, immutable_trans immutable hm⟩

/-- The frame-region extension requires disjointness and no source-visible use. -/
theorem lexerS3_transport (a : EntryInput) (pre : Assertion) (post : Posts)
    (h : RunTriple LaserFragment.program a pre post)
    (frameDisjoint : ∀ c, pre c → ∀ r ∈ entryRegions LaserFragment.program a,
      r.role ≠ .frames →
      (Region.mk lexerS3.entry.frameArea .frames a.frames 25904 8 true).Disjoint r) :
    RunTriple lexerS3 a pre post := by
  sorry

/-- Four-exit counterpart for scope-local helper summaries. Predicates must
ignore the private descriptor when adapting an entry configuration. -/
theorem lexerS3_triple_transport (a : EntryInput) (pre : Assertion) (stmt : Stmt) (post : Posts)
    (h : Triple LaserFragment.program a pre stmt post)
    (frameDisjoint : ∀ c, pre c → ∀ r ∈ entryRegions LaserFragment.program a,
      r.role ≠ .frames →
      (Region.mk lexerS3.entry.frameArea .frames a.frames 25904 8 true).Disjoint r) :
    Triple lexerS3 a pre stmt post := by
  sorry

#print axioms call_summary_rule
#print axioms loop_rule
#print axioms skip_rule
#print axioms call_rule
#print axioms run_prefix
end Hoare
end Validator.Showcase.FragmentV1
