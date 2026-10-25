import Validator.Showcase.FragmentV1Relation

/-!
[inferred] Reusable finite-path laws, including calls and nested loop exits.
Proofs do not assume loop-free bodies or equality of machine/IR budgets.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compositional refinement interfaces.
-/
namespace Validator.Showcase.FragmentV1

inductive Steps (p : Program) : Nat → Config → Config → Prop where
  | refl (c) : Steps p 0 c c
  | cons (h : step p c = .next t) (rest : Steps p n t u) : Steps p (n+1) c u

namespace Steps

theorem single (h : step p c = .next t) : Steps p 1 c t := .cons h (.refl t)

theorem trans (a : Steps p n c t) (b : Steps p m t u) : Steps p (n+m) c u := by
  induction a with
  | refl => simpa using b
  | cons h _ ih => simpa [Nat.add_assoc, Nat.add_comm, Nat.add_left_comm] using Steps.cons h (ih b)

/-- Finite paths resume with any budget, including zero. -/
theorem run_eq (h : Steps p n c t) (fuel : Nat) : run p (n+fuel) c = run p fuel t := by
  induction h with
  | refl => simp
  | cons h _ ih =>
    rw [Nat.add_right_comm, run, h]
    exact ih
end Steps

/-- Safety composes along the same finite prefix without comparing traces. -/
theorem access_safe_append (path : Steps p n c t)
    (prefix_ : AccessSafe p a n c) (suffix_ : AccessSafe p a fuel t) :
    AccessSafe p a (n+fuel) c := by
  induction path with
  | refl => simpa using suffix_
  | cons next _ ih =>
    simp only [AccessSafe, next] at prefix_
    simp only [Nat.succ_add, AccessSafe, next]
    exact ⟨prefix_.1, ih prefix_.2 suffix_⟩

theorem immutable_trans (first : ImmutablePreserved p a before middle)
    (second : ImmutablePreserved p a middle after) : ImmutablePreserved p a before after := by
  intro region member readonly addr inside
  exact (second region member readonly addr inside).trans (first region member readonly addr inside)

/-- Any completed outcome, including a diagnostic, is stable at larger fuel. -/
theorem fuel_add (p : Program) (fuel : Nat) (c : Config)
    (complete : (run p fuel c).outcome ≠ .exhausted) (extra : Nat) :
    run p (fuel+extra) c = run p fuel c := by
  induction fuel generalizing c with
  | zero => exact False.elim (complete rfl)
  | succ fuel ih =>
    cases h : step p c with
    | next t =>
      simp only [Nat.succ_add, run, h] at complete ⊢
      exact ih t complete
    | halt out t => simp [Nat.add_right_comm, run, h]

theorem fuel_monotone (p : Program) (small large : Nat) (c : Config)
    (bound : small ≤ large) (complete : (run p small c).outcome ≠ .exhausted) :
    run p large c = run p small c := by
  obtain ⟨extra, rfl⟩ := Nat.exists_eq_add_of_le bound
  exact fuel_add p small c complete extra

/-- Exact finite-prefix characterization of a non-exhausted execution. -/
theorem completed_path (p : Program) (fuel : Nat) (c : Config)
    (h : (run p fuel c).outcome ≠ .exhausted) :
    ∃ n t out final, n < fuel ∧ Steps p n c t ∧ step p t = .halt out final ∧
      run p fuel c = ⟨out, final⟩ := by
  induction fuel generalizing c with
  | zero => exact False.elim (h rfl)
  | succ fuel ih =>
    cases hs : step p c with
    | halt out final => exact ⟨0, c, out, final, by omega, .refl c, hs, by simp [run, hs]⟩
    | next t =>
      obtain ⟨n, u, out, final, hn, path, halt, eq⟩ := ih t (by simpa [run, hs] using h)
      exact ⟨n+1, u, out, final, by omega, .cons hs path, halt, by simpa [run, hs] using eq⟩

@[simp] theorem step_skip (p : Program) (c : Config) :
    step p { c with todo := .stmt .skip :: c.todo } = .next c := by
  rfl

@[simp] theorem step_seq (p : Program) (c : Config) (a b : Stmt) :
    step p { c with todo := .stmt (.seq a b) :: c.todo } =
      .next { c with todo := .stmt a :: .stmt b :: c.todo } := by rfl

@[simp] theorem step_while (p : Program) (c : Config) (prep body : Stmt) (cond : Expr) (ann : LoopAnn) :
    step p { c with todo := .stmt (.while prep cond ann body) :: c.todo } =
      .next { c with todo := .loopHead prep cond ann body none :: c.todo } := by rfl

/-- Sequencing requires the first segment's actual continuation, so early exits
cannot be silently treated as normal completion. -/
theorem sequencing (p : Program) (c middle : Config) (a b : Stmt) (n fuel : Nat)
    (first : Steps p n { c with todo := .stmt a :: .stmt b :: c.todo } middle) :
    run p (n+fuel+1) { c with todo := .stmt (.seq a b) :: c.todo } = run p fuel middle := by
  have path := Steps.cons (step_seq p c a b) first
  simpa [Nat.add_assoc, Nat.add_comm, Nat.add_left_comm] using path.run_eq fuel

/-- Call entry has one explicit transition; the prepared frame contains aliases. -/
theorem step_call (p : Program) (c callee : Config) (dst : List Name) (name : Name)
    (args : List CallArg) (site : Site) (h : prepareCall p c dst name args = .ok callee) :
    step p { c with todo := .stmt (.call dst name args site) :: c.todo } = .next callee := by
  simp only [step, perform, performStmt, h]
  rfl

theorem step_return (p : Program) (c : Config) (es : List Expr) (vs : List Value)
    (t : Transition) (values : evalList c.frame c.state es = .ok vs)
    (returned : returnValues c vs = .ok t) :
    step p { c with todo := .stmt (.ret es) :: c.todo } = t := by
  simp only [step, perform, performStmt, values]
  change (match returnValues c vs with
    | .ok transition => transition
    | .error message => .halt (.malformed message) { c with todo := .stmt (.ret es) :: c.todo }) = t
  rw [returned]

/-- Callee body may contain nested loops/calls and may return early. The explicit
return transition restores the saved caller frame and writes only destinations. -/
theorem call_composition (p : Program) (caller callee beforeReturn resumed : Config)
    (dst : List Name) (name : Name) (args : List CallArg) (site : Site)
    (es : List Expr) (vs : List Value) (n fuel : Nat)
    (entry : prepareCall p caller dst name args = .ok callee)
    (body : Steps p n callee { beforeReturn with todo := .stmt (.ret es) :: beforeReturn.todo })
    (values : evalList beforeReturn.frame beforeReturn.state es = .ok vs)
    (returned : returnValues beforeReturn vs = .ok (.next resumed)) :
    run p (n+fuel+2) { caller with todo := .stmt (.call dst name args site) :: caller.todo } =
      run p fuel resumed := by
  have path := (Steps.single (step_call p caller callee dst name args site entry)).trans
    (body.trans (Steps.single (step_return p beforeReturn es vs (.next resumed) values returned)))
  simpa [Nat.add_assoc, Nat.add_comm, Nat.add_left_comm] using path.run_eq fuel

/-- Loop markers are scoped inside a function frame. -/
def NotLoopMarker : Task → Prop
  | .loopNext _ _ _ _ _ => False
  | _ => True

theorem loopExit_prefix (prefix_ rest : List Task) (mode : Bool)
    (h : ∀ t ∈ prefix_, NotLoopMarker t) : loopExit mode (prefix_ ++ rest) = loopExit mode rest := by
  induction prefix_ with
  | nil => rfl
  | cons task tasks ih =>
    have ht := h task (by simp)
    have hs : ∀ t ∈ tasks, NotLoopMarker t := by intro t hm; exact h t (by simp [hm])
    cases task <;> simp_all [NotLoopMarker, loopExit]

theorem break_nearest (prefix_ rest : List Task) (prep body : Stmt) (cond : Expr)
    (ann : LoopAnn) (rank : List Nat) (h : ∀ t ∈ prefix_, NotLoopMarker t) :
    loopExit false (prefix_ ++ .loopNext prep cond ann body rank :: rest) = .ok (.loopBreak ann :: rest) := by
  rw [loopExit_prefix prefix_ _ false h]
  rfl

theorem continue_nearest (prefix_ rest : List Task) (prep body : Stmt) (cond : Expr)
    (ann : LoopAnn) (rank : List Nat) (h : ∀ t ∈ prefix_, NotLoopMarker t) :
    loopExit true (prefix_ ++ .loopNext prep cond ann body rank :: rest) =
      .ok (.loopHead prep cond ann body (some rank) :: rest) := by
  rw [loopExit_prefix prefix_ _ true h]
  rfl

/-- A nested break removes the inner marker and leaves the outer marker intact. -/
theorem nested_break (innerPrep innerBody outerPrep outerBody : Stmt)
    (innerCond outerCond : Expr) (innerAnn outerAnn : LoopAnn) (innerRank outerRank : List Nat)
    (rest : List Task) :
    loopExit false (.loopNext innerPrep innerCond innerAnn innerBody innerRank ::
      .loopNext outerPrep outerCond outerAnn outerBody outerRank :: rest) =
      .ok (.loopBreak innerAnn :: .loopNext outerPrep outerCond outerAnn outerBody outerRank :: rest) := by rfl

/-- This finite witness includes nested-loop execution rather than imposing loopFree. -/
def Completes (p : Program) (c : Config) : Prop :=
  ∃ fuel result, run p fuel c = result ∧
    (result.outcome = .normal ∨ ∃ values, result.outcome = .returned values)

theorem completes_prefix (h : Steps p n c t) (done_ : Completes p t) : Completes p c := by
  obtain ⟨fuel, result, eq, good⟩ := done_
  exact ⟨n+fuel, result, (h.run_eq fuel).trans eq, good⟩

/-- Nested-loop/call rule: each whole iteration may use its own finite path
budget, provided it either completes normally/returns or decreases the rank.
Annotations and universal source invariants must be proved in the progress
premise; successful tests cannot supply it. -/
theorem nested_loop_rule (p : Program) (header : α → Config)
    (inv : α → Prop) (rank : α → Nat)
    (progress : ∀ a, inv a → Completes p (header a) ∨
      ∃ b n, Steps p n (header a) (header b) ∧ inv b ∧ rank b < rank a) :
    ∀ a, inv a → Completes p (header a) := by
  suffices ∀ n a, rank a = n → inv a → Completes p (header a) by
    intro a h
    exact this (rank a) a rfl h
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro a hr hi
    rcases progress a hi with done_ | ⟨b, count, path, hb, smaller⟩
    · exact done_
    · exact completes_prefix path (ih (rank b) (by omega) b rfl hb)

/-- A machine adapter proves this for its encoded runner before using composition. -/
def MachineModel.Composes (m : MachineModel σ) : Prop :=
  ∀ n k s t u, m.run n s = some t → m.run k t = some u → m.run (n+k) s = some u

def PrefixSimulation (p : Program) (m : MachineModel σ)
    (irBefore irAfter : Config) (before after : σ) : Prop :=
  ∃ irSteps machineSteps, Steps p irSteps irBefore irAfter ∧ m.run machineSteps before = some after

theorem simulation_sequence (compose : m.Composes)
    (first : PrefixSimulation p m a b s t) (second : PrefixSimulation p m b c t u) :
    PrefixSimulation p m a c s u := by
  obtain ⟨i, j, hi, hj⟩ := first
  obtain ⟨k, l, hk, hl⟩ := second
  exact ⟨i+k, j+l, hi.trans hk, compose j l s t u hj hl⟩

/-- Static block lengths and explicit exit targets are metadata for S3 adapters;
these are natural byte offsets, so nonwrap remains an independent obligation. -/
inductive ControlExit where
  | normal | returned | breakLoop | continueLoop
  deriving Repr, DecidableEq

structure CodeBoundary where
  startByte : Nat
  wordLength : Nat
  returnByte : Nat
  breakByte : Nat
  continueByte : Nat
  deriving Repr

def CodeBoundary.exit (b : CodeBoundary) : ControlExit → Nat
  | .normal => b.startByte + 4*b.wordLength
  | .returned => b.returnByte
  | .breakLoop => b.breakByte
  | .continueLoop => b.continueByte

theorem static_sequence_length (base first second : Nat) :
    (base + 4*first) + 4*second = base + 4*(first+second) := by omega

/-- Encoded layout is fixed before a block rule is applied. These PC equalities
are obligations on the actual machine adapter, not inferred instruction counts. -/
def BlockSimulation (p : Program) (m : MachineModel σ) (pc : σ → Addr)
    (code : CodeBoundary) (exit_ : ControlExit) (irBefore irAfter : Config)
    (before after : σ) : Prop :=
  PrefixSimulation p m irBefore irAfter before after ∧
    (pc before).toNat = code.startByte ∧ (pc after).toNat = code.exit exit_

def CodeBoundary.append (a b : CodeBoundary) : CodeBoundary :=
  { a with
    wordLength := a.wordLength + b.wordLength
    returnByte := b.returnByte
    breakByte := b.breakByte
    continueByte := b.continueByte }

theorem CodeBoundary.append_exit (a b : CodeBoundary) (exit_ : ControlExit)
    (adjacent : b.startByte = a.exit .normal) :
    (a.append b).exit exit_ = b.exit exit_ := by
  cases exit_ <;> simp_all [CodeBoundary.append, CodeBoundary.exit, Nat.mul_add, Nat.add_assoc]

theorem block_sequence (compose : m.Composes) (pc : σ → Addr)
    (a b : CodeBoundary) (exit_ : ControlExit)
    (adjacent : b.startByte = a.exit .normal)
    (first : BlockSimulation p m pc a .normal ir₀ ir₁ s t)
    (second : BlockSimulation p m pc b exit_ ir₁ ir₂ t u) :
    BlockSimulation p m pc (a.append b) exit_ ir₀ ir₂ s u := by
  exact ⟨simulation_sequence compose first.1 second.1, first.2.1,
    second.2.2.trans (a.append_exit b exit_ adjacent).symm⟩

/-- Return restores the exact caller frame/continuation, retaining the callee's
state (including mutations through borrowed cells), then writes result locals. -/
theorem return_frame (callee : Frame) (caller : Caller) (callers : List Caller)
    (s t : State) (todo : List Task) (vs : List Value)
    (arity : vs.length = callee.results.length)
    (typed : (callee.results.zip vs).all (fun (ty, v) => ty.accepts v) = true)
    (assigned : assignValues caller.frame s caller.destinations vs = .ok t) :
    returnValues ⟨s, callee, todo, caller :: callers⟩ vs =
      .ok (.next ⟨t, caller.frame, caller.rest, callers⟩) := by
  simp only [returnValues, arity, bne_self_eq_false, typed, Bool.not_true, Bool.or_self,
    Bool.false_eq_true, ↓reduceIte]
  change (do
    let state ← assignValues caller.frame s caller.destinations vs
    pure (Transition.next ⟨state, caller.frame, caller.rest, callers⟩)) = _
  rw [assigned]
  rfl

/-- Counts are visible on both the success and refusal branches. -/
theorem observation_counts (a : EntryInput) (m n : Mem) (ntok₁ nref₁ consumed₁ ntok₂ nref₂ consumed₂ : Nat)
    (h : observe a m ntok₁ nref₁ consumed₁ = observe a n ntok₂ nref₂ consumed₂) :
    ntok₁ = ntok₂ ∧ nref₁ = nref₂ ∧ consumed₁ = consumed₂ :=
  ⟨congrArg Observation.ntok h, congrArg Observation.nref h, congrArg Observation.consumed h⟩

/-- The selected prefix, not whole memory, determines the observation. -/
theorem observation_congr (a : EntryInput) (m n : Mem) (ntok nref consumed : Nat)
    (tokens : nref = 0 → ∀ i, i < ntok → readToken m a.tokens i = readToken n a.tokens i)
    (refusals : nref ≠ 0 → ∀ i, i < nref → readRefusal m a.refusals i = readRefusal n a.refusals i) :
    observe a m ntok nref consumed = observe a n ntok nref consumed := by
  unfold observe
  congr 1
  split
  · congr 1
    apply List.map_congr_left
    intro i hi
    exact tokens (by assumption) i (List.mem_range.mp hi)
  · congr 1
    apply List.map_congr_left
    intro i hi
    exact refusals (by assumption) i (List.mem_range.mp hi)

theorem refusal_hides_tokens (a : EntryInput) (m n : Mem) (ntok nref consumed : Nat)
    (refused : nref ≠ 0)
    (h : ∀ i, i < nref → readRefusal m a.refusals i = readRefusal n a.refusals i) :
    observe a m ntok nref consumed = observe a n ntok nref consumed :=
  observation_congr a m n ntok nref consumed (fun hn => False.elim (refused hn)) (fun _ => h)

#print axioms access_safe_append
#print axioms immutable_trans
#print axioms fuel_monotone
#print axioms completed_path
#print axioms sequencing
#print axioms call_composition
#print axioms nested_loop_rule
#print axioms simulation_sequence
#print axioms observation_congr
#print axioms block_sequence
#print axioms return_frame
end Validator.Showcase.FragmentV1
