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

theorem consequence (h : Triple p a pre stmt post)
    (weaken : ∀ c, pre' c → pre c)
    (strengthen : ∀ exit_ vs c, post.at exit_ vs c → post'.at exit_ vs c) :
    Triple p a pre' stmt post' := by
  intro c hc
  obtain ⟨exit_, vs, t, n, segment, hq, hs, hm⟩ := h c (weaken c hc)
  exact ⟨exit_, vs, t, n, segment, strengthen _ _ _ hq, hs, hm⟩

/-- An atomic statement consumes its task and preserves its enclosing scope. -/
theorem atomic_rule (next : Config → Config)
    (exec : ∀ c, pre c → step p { c with todo := .stmt stmt :: c.todo } = .next (next c))
    (rest : ∀ c, pre c → (next c).todo = c.todo)
    (scope : ∀ c, pre c → (next c).callers = c.callers)
    (safe : ∀ c, pre c → SafeTransition p a c.state (next c).state)
    (immutable : ∀ c, pre c → ImmutablePreserved p a c.state.mem (next c).state.mem)
    (postcondition : ∀ c, pre c → post.normal (next c)) : Triple p a pre stmt post := by
  intro c hc
  refine ⟨.normal, [], next c, 1,
    .normal (Steps.single (exec c hc)) (rest c hc) (scope c hc), postcondition c hc, ?_, immutable c hc⟩
  simp only [AccessSafe, exec c hc]
  exact ⟨safe c hc, trivial⟩

theorem write_frame (f : Frame) (s t : State) (dst : Name) (v : Value)
    (h : f.write s dst v = .ok t) :
    t.mem = s.mem ∧ t.initialized = s.initialized ∧ t.accesses = s.accesses := by
  unfold Frame.write at h
  cases hb : f.binding dst <;> simp [hb, Bind.bind, Except.bind, Pure.pure, Except.pure] at h
  split at h <;> simp_all [State.setCell]
  cases h
  exact ⟨rfl, rfl, rfl⟩

theorem assignment_rule (p : Program) (a : EntryInput) (dst : Name) (expr : Expr)
    (pre : Assertion) (post : Posts)
    (assign : ∀ c, pre c → ∃ v s, eval c.frame c.state expr = .ok v ∧
      c.frame.write c.state dst v = .ok s ∧ post.normal { c with state := s }) :
    Triple p a pre (.assign dst expr) post := by
  intro c hc
  obtain ⟨v, s, he, hw, hq⟩ := assign c hc
  have hs : step p { c with todo := .stmt (.assign dst expr) :: c.todo } =
      .next { c with state := s } := by
    simp [Bind.bind, Except.bind, Pure.pure, Except.pure, step, perform, performStmt, he, hw]
  have frame := write_frame c.frame c.state s dst v hw
  refine ⟨.normal, [], { c with state := s }, 1, .normal (Steps.single hs) rfl rfl, hq, ?_, ?_⟩
  · simp only [AccessSafe, hs]
    exact ⟨Or.inl frame.2.2, trivial⟩
  · intro r hr hw addr ha
    exact congrFun frame.1 addr

theorem guard_rule (p : Program) (a : EntryInput) (pre : Assertion)
    (expr : Expr) (site : Site) (code : String)
    (truth : ∀ c, pre c → evalBool c.frame c.state expr = .ok true) :
    Triple p a pre (.guard expr site code)
      ⟨pre, fun _ _ => False, fun _ => False, fun _ => False⟩ := by
  apply atomic_rule (fun c => c)
  · intro c hc; simp [Bind.bind, Except.bind, Pure.pure, Except.pure, step, perform, performStmt, truth c hc]
  · intros; rfl
  · intros; rfl
  · intros; exact Or.inl rfl
  · intros c hc r hr hw addr ha; rfl
  · exact fun _ h => h

theorem fact_rule (p : Program) (a : EntryInput) (pre : Assertion) (fact : Fact)
    (truth : ∀ c, pre c → evalBool c.frame c.state fact.proposition = .ok true) :
    Triple p a pre (.fact fact) ⟨pre, fun _ _ => False, fun _ => False, fun _ => False⟩ := by
  apply atomic_rule (fun c => c)
  · intro c hc; simp [Bind.bind, Except.bind, Pure.pure, Except.pure, step, perform, performStmt, truth c hc]
  · intros; rfl
  · intros; rfl
  · intros; exact Or.inl rfl
  · intros c hc r hr hw addr ha; rfl
  · exact fun _ h => h

theorem checkAccess_rule (p : Program) (a : EntryInput) (pre : Assertion)
    (buf : Name) (idx : Expr) (fields : List Name) (write : Bool) (check : Check)
    (nonempty : fields ≠ [])
    (valid : ∀ c, pre c → ∃ addresses,
      fields.mapM (fun field => accessAddress p c.frame c.state buf idx field write) = .ok addresses ∧
      addresses.all (fun (_, _, _, ok) => ok) = true) :
    Triple p a pre (.checkAccess buf idx fields write check)
      ⟨pre, fun _ _ => False, fun _ => False, fun _ => False⟩ := by
  apply atomic_rule (fun c => c)
  · intro c hc
    obtain ⟨addresses, he, ht⟩ := valid c hc
    have hn : fields.isEmpty = false := List.isEmpty_eq_false_iff.mpr nonempty
    simp [Bind.bind, Except.bind, Pure.pure, Except.pure, step, perform, performStmt, hn, he, ht]
  · intros; rfl
  · intros; rfl
  · intros; exact Or.inl rfl
  · intros c hc r hr hw addr ha; rfl
  · exact fun _ h => h

/-- The access proposition is discharged at the load's original state. -/
theorem load_rule (p : Program) (a : EntryInput) (pre : Assertion) (post : Posts)
    (dst buf : Name) (idx : Expr) (field : Name) (check : Check)
    (valid : ∀ c, pre c → ∃ b fld addr s,
      accessAddress p c.frame c.state buf idx field false = .ok (b, fld, addr, true) ∧
      c.frame.write c.state dst (fld.ty.read c.state.mem addr) = .ok s ∧
      AccessAllowed p a c.state ⟨b.region, b.role, false, addr, fld.ty.bytes, check.site⟩ ∧
      post.normal { c with state := recordAccess s b fld addr false check.site }) :
    Triple p a pre (.load dst buf idx field check) post := by
  intro c hc
  obtain ⟨b, fld, addr, s, ha, hw, allowed, hq⟩ := valid c hc
  have hs : step p { c with todo := .stmt (.load dst buf idx field check) :: c.todo } =
      .next { c with state := recordAccess s b fld addr false check.site } := by
    simp [Bind.bind, Except.bind, Pure.pure, Except.pure, step, perform, performStmt, ha, hw]
  have frame := write_frame c.frame c.state s dst _ hw
  refine ⟨.normal, [], _, 1, .normal (Steps.single hs) rfl rfl, hq, ?_, ?_⟩
  · simp only [AccessSafe, hs]
    exact ⟨Or.inr ⟨_, by simp [recordAccess, frame.2.2], allowed⟩, trivial⟩
  · intro r hr hw addr ha
    exact congrFun frame.1 addr

/-- Store callers prove the byte frame as well as the permission proposition;
this permits contracts with a read-only image view and overlapping pools. -/
theorem store_rule (p : Program) (a : EntryInput) (pre : Assertion) (post : Posts)
    (buf : Name) (idx : Expr) (field : Name) (expr : Expr) (check : Check)
    (valid : ∀ c, pre c → ∃ b fld addr v,
      accessAddress p c.frame c.state buf idx field true = .ok (b, fld, addr, true) ∧
      eval c.frame c.state expr = .ok v ∧ fld.ty.accepts v = true ∧
      AccessAllowed p a c.state ⟨b.region, b.role, true, addr, fld.ty.bytes, check.site⟩ ∧
      ImmutablePreserved p a c.state.mem (v.write c.state.mem addr) ∧
      post.normal { c with
        state := recordAccess
          (State.markInitialized { c.state with mem := v.write c.state.mem addr } addr fld.ty.bytes)
          b fld addr true check.site }) :
    Triple p a pre (.store buf idx field expr check) post := by
  intro c hc
  obtain ⟨b, fld, addr, v, ha, hv, ht, allowed, immutable, hq⟩ := valid c hc
  have hs : step p { c with todo := .stmt (.store buf idx field expr check) :: c.todo } =
      .next { c with
        state := recordAccess
          (State.markInitialized { c.state with mem := v.write c.state.mem addr } addr fld.ty.bytes)
          b fld addr true check.site } := by
    simp [Bind.bind, Except.bind, Pure.pure, Except.pure, step, perform, performStmt, ha, hv, ht]
  refine ⟨.normal, [], _, 1, .normal (Steps.single hs) rfl rfl, hq, ?_, immutable⟩
  · simp only [AccessSafe, hs]
    exact ⟨Or.inr ⟨_, rfl, allowed⟩, trivial⟩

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

/-- Same configurations and the same transitions; entry adaptation may still
change the unused private descriptor before applying a summary. -/
private theorem steps_lexerS3 (h : Steps LaserFragment.program n c t) : Steps lexerS3 n c t := by
  induction h with
  | refl c => exact .refl c
  | cons next _ ih => exact .cons ((lexerS3_step _).trans next) ih

private theorem segment_lexerS3 (h : Segment LaserFragment.program stmt c exit_ vs t n) :
    Segment lexerS3 stmt c exit_ vs t n := by
  cases h with
  | normal path rest scope => exact .normal (steps_lexerS3 path) rest scope
  | returned path pending scope values => exact .returned (steps_lexerS3 path) pending scope values
  | breakLoop path pending scope => exact .breakLoop (steps_lexerS3 path) pending scope
  | continueLoop path pending scope => exact .continueLoop (steps_lexerS3 path) pending scope

/-- InputContract supplies the extended private frame's nonwrap law via
privateFrameRegion_noWrap. Its disjointness is not needed for this transport:
all immutable regions are unchanged and the frame is writable. -/
theorem lexerS3_transport (a : EntryInput) (pre : Assertion) (post : Posts)
    (h : RunTriple LaserFragment.program a pre post)
    (frameValid : ∀ c, pre c → (privateFrameRegion lexerS3 a).NoWrap) :
    RunTriple lexerS3 a pre post := by
  intro c hc
  obtain ⟨fuel, result, run, post, safe, immutable⟩ := h c hc
  exact ⟨fuel, result, (lexerS3_run fuel c).trans run, post,
    accessSafe_withFrameBytes _ 25904 (by change 0 ≤ 25904; decide) (frameValid c hc) safe,
    immutablePreserved_withFrameBytes _ 25904 immutable⟩

/-- Four-exit counterpart for scope-local helper summaries. Predicates must
ignore the private descriptor when adapting an entry configuration. -/
theorem lexerS3_triple_transport (a : EntryInput) (pre : Assertion) (stmt : Stmt) (post : Posts)
    (h : Triple LaserFragment.program a pre stmt post)
    (frameValid : ∀ c, pre c → (privateFrameRegion lexerS3 a).NoWrap) :
    Triple lexerS3 a pre stmt post := by
  intro c hc
  obtain ⟨exit_, vs, t, n, segment, post, safe, immutable⟩ := h c hc
  exact ⟨exit_, vs, t, n, segment_lexerS3 segment, post,
    accessSafe_withFrameBytes _ 25904 (by change 0 ≤ 25904; decide) (frameValid c hc) safe,
    immutablePreserved_withFrameBytes _ 25904 immutable⟩

#print axioms call_summary_rule
#print axioms loop_rule
#print axioms skip_rule
#print axioms call_rule
#print axioms run_prefix
#print axioms assignment_rule
#print axioms guard_rule
#print axioms fact_rule
#print axioms checkAccess_rule
#print axioms load_rule
#print axioms store_rule
#print axioms lexerS3_transport
#print axioms lexerS3_triple_transport
end Hoare
end Validator.Showcase.FragmentV1
