import S4Shape.V2.RootSplit
import S4Shape.V2.Boundary
import S4Shape.V2.Composition
import S4Shape.V2.Root.ProgressEntry

/-!
[inferred] Repaired progress split for a variant config whose pending task is
the actual root body. The shared row has not been changed: see the checked
obstruction in ProgressObstruction. Frozen completion is reused from S3.
-- @ref LLP 0002.003#118-s4-the-route — replay the frozen root and expose the remaining execution/output obligations.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

namespace RootProgress

/-- S3 supplies this entire witness, including its checked observation. -/
structure FrozenRun (a : EntryInput) (c : Config) where
  fuel : Nat
  result : Result
  values : List Value
  observation : Observation
  run : Showcase.FragmentV1.run lexerS3 fuel c = result
  returned : result.outcome = .returned values
  observed : observeResult a result = some observation
  safe : AccessSafe lexerS3 a fuel c
  immutable : ImmutablePreserved lexerS3 a c.state.mem result.config.state.mem

theorem observed_is_returned (a : EntryInput) (r : Result) (o : Observation)
    (observed : observeResult a r = some o) : ∃ values, r.outcome = .returned values := by
  cases out : r.outcome with
  | returned values => exact ⟨values,rfl⟩
  | normal => simp [observeResult,out] at observed
  | guardFailure _ _ => simp [observeResult,out] at observed
  | annotationFailure _ _ => simp [observeResult,out] at observed
  | malformed _ => simp [observeResult,out] at observed
  | exhausted => simp [observeResult,out] at observed

/-- No new root invariant or frozen guard proof is needed for this half. -/
theorem frozen_completion (a : EntryInput) (c : Config) (pre : RootPre a c) :
    Nonempty (FrozenRun a c) := by
  obtain ⟨_self,m,contract,start⟩ := pre
  obtain ⟨ir,fuel,result,observation,start',run,observed,safe,immutable⟩ :=
    Validator.S3.source_completion a m contract
  have initial : ir = c := Except.ok.inj (start'.symm.trans start)
  subst ir
  obtain ⟨values,returned⟩ := observed_is_returned a result observation observed
  exact ⟨⟨fuel,result,values,observation,run,returned,observed,safe,immutable⟩⟩

/-- The execution row owes finite replay, including every changed call.
Safety and output initialization are rows over this same actual run. -/
structure VariantRun (a : EntryInput) (d : Config) where
  fuel : Nat
  result : Result
  values : List Value
  run : Showcase.FragmentV1.run shapeProgram fuel d = result
  returned : result.outcome = .returned values

/-- The intended root row, with the missing task-list premise explicit. -/
def StartedRootCompletes : Prop :=
  AtRootEntries fun af av c d _ => Started d → Nonempty (RootRuns af av c d)

/-- Residual execution row: simulate an actual frozen completed run, rather
than proving the lexer's resource contract anew. Values may differ here. -/
def ExecutionReplay : Prop :=
  AtRootEntries fun af av c d _ => Started d →
    ∀ _frozen : FrozenRun af c, Nonempty (VariantRun av d)

/-- Residual protection row over the actual finite execution witness. -/
def ReplayProtection : Prop :=
  AtRootEntries fun _af av _c d _ => Started d →
    ∀ variant : VariantRun av d,
      AccessSafe shapeProgram av variant.fuel d ∧
      ImmutablePreserved shapeProgram av d.state.mem variant.result.config.state.mem

/-- Numeric/initialization facts needed for an actual returned LexOut bundle.
This does not require equality of public output bytes or frozen return values. -/
def OutputReady (a : EntryInput) (r : Result) : Prop :=
  ∃ ntok nref consumed : Nat,
    r.outcome = .returned [u64 ntok,u64 nref,u64 consumed] ∧
    ntok ≤ a.tokenCapacity ∧ nref ≤ 20 ∧ consumed ≤ a.n ∧
    observedInitialized a r.config.state.initialized ntok nref = true

/-- Residual output row over the same actual replay witnesses. -/
def ReplayOutputReady : Prop :=
  AtRootEntries fun _af av _c d _ => Started d →
    ∀ variant : VariantRun av d, OutputReady av variant.result

theorem observation_of_output_ready (a : EntryInput) (m : Mem) (r : Result)
    (contract : InputContract shapeProgram a m) (ready : OutputReady a r) :
    ∃ observation, observeResult a r = some observation := by
  rw [input_contract_eq] at contract
  obtain ⟨ntok,nref,consumed,returned,tokens,refs,consumedBound,initialized⟩ := ready
  have maxInput : a.n ≤ 16777214 := contract.1
  have capacity : a.tokenCapacity < 2^53 := contract.2.2.1
  have ntok64 : ntok < 2^64 := by omega
  have nref64 : nref < 2^64 := by omega
  have consumed64 : consumed < 2^64 := by omega
  refine ⟨observe a r.config.state.mem ntok nref consumed,?_⟩
  simp only [observeResult,returned,u64]
  change observeChecked a r.config.state.mem r.config.state.initialized
    (BitVec.ofNat 64 ntok).toNat (BitVec.ofNat 64 nref).toNat
    (BitVec.ofNat 64 consumed).toNat = _
  rw [BitVec.toNat_ofNat,BitVec.toNat_ofNat,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt ntok64,Nat.mod_eq_of_lt nref64,Nat.mod_eq_of_lt consumed64]
  simp [observeChecked,tokens,refs,consumedBound,initialized]

/-- All remaining rows are explicit hypotheses; no completion claim is made
for either cleanup pass or its call substitution until these are supplied. -/
structure Rows : Prop where
  execution : EmitRefines → ScanRefines → ExecutionReplay
  protection : EmitRefines → ScanRefines → ReplayProtection
  output : EmitRefines → ScanRefines → ReplayOutputReady

theorem root_progress_of_replay_rows (rows : Rows) (emit : EmitRefines)
    (scan : ScanRefines) : StartedRootCompletes := by
  intro af av c d pre entries same contract pools started
  obtain ⟨frozen⟩ := frozen_completion af c pre
  obtain ⟨variant⟩ := rows.execution emit scan af av c d pre entries same contract pools started frozen
  obtain ⟨safe,immutable⟩ := rows.protection emit scan af av c d pre entries same contract pools started variant
  obtain ⟨observation,observed⟩ := observation_of_output_ready av d.state.mem variant.result contract
    (rows.output emit scan af av c d pre entries same contract pools started variant)
  exact ⟨{
    frozenFuel := frozen.fuel
    variantFuel := variant.fuel
    frozenResult := frozen.result
    variantResult := variant.result
    frozenValues := frozen.values
    variantValues := variant.values
    frozenObservation := frozen.observation
    variantObservation := observation
    frozenRun := frozen.run
    variantRun := variant.run
    frozenReturn := frozen.returned
    variantReturn := variant.returned
    frozenObserved := frozen.observed
    variantObserved := observed
    frozenSafe := frozen.safe
    variantSafe := safe
    frozenImmutable := frozen.immutable
    variantImmutable := immutable }⟩

/-- Concrete handoff to the existing canonical source-completion interface.
Entry preparation supplies Started automatically. The separate root value and
memory rows still owe frozen observation equality for canonical transport. -/
theorem source_complete_of_started_root (entries : EntryTransport)
    (complete : StartedRootCompletes) : SourceComplete shapeProgram := by
  intro a m contract
  obtain ⟨c,d,pre,_startF,startV,memF,memV,⟨pair⟩,pools⟩ := entries a m contract
  have same : FragmentV1Machine.SameCaller lexerS3 a a c.state.mem d.state.mem :=
    ⟨rfl,rfl,rfl,rfl,rfl,rfl,by intros; rw [memF,memV]⟩
  have contractV : InputContract shapeProgram a d.state.mem := by rw [memV]; exact contract
  obtain ⟨runs⟩ := complete a a c d pre pair same contractV pools (started_of_entry a m d startV).1
  exact ⟨d,runs.variantFuel,runs.variantResult,runs.variantObservation,startV,runs.variantRun,
    runs.variantObserved,runs.variantSafe,runs.variantImmutable⟩

#print axioms frozen_completion
#print axioms observation_of_output_ready
#print axioms root_progress_of_replay_rows
#print axioms source_complete_of_started_root

end RootProgress
end S4Shape.V2
