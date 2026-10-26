import S4Shape.V2.RootMemory.Zero

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the pre-repair root row admitted unrelated tasks.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 400000
set_option maxRecDepth 16384

/-- The pre-repair memory row, kept to record why `RootMemoryAgrees` now
requires the variant to start at the root body. -/
def LegacyRootMemoryAgrees : Prop := AtRootEntries fun af av c d _ => ∀ runs : RootRuns af av c d,
  runs.frozenObservation = runs.variantObservation ∧
  PublicEqual (Public af) runs.frozenResult.config runs.variantResult.config ∧
  Effect LaserFragment.fn_935 c runs.frozenResult.config (rootWrites af) [] ∧
  Effect shapeRoot d runs.variantResult.config (rootWrites af) []

/-- Every viable root entry defeats the current universal row: its V2 task list
can be replaced by a safe, read-free return. The frozen root initializes Level[0]. -/
theorem root_memory_run_obstruction (af av : EntryInput) (c d : Config)
    (pre : RootPre af c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) (pools : PoolsReady av d)
    (n : Nat) (result : Result) (observation : Observation) (values : List Value)
    (executed : run lexerS3 n c = result) (observed : observeResult af result = some observation)
    (returned : result.outcome = .returned values) (safe : AccessSafe lexerS3 af n c)
    (immutable : ImmutablePreserved lexerS3 af c.state.mem result.config.state.mem) :
    ¬ LegacyRootMemoryAgrees := by
  intro memory
  let runs : RootRuns af av c (zeroEntry d) := {
    frozenFuel := n
    variantFuel := 1
    frozenResult := result
    variantResult := zeroResult d
    frozenValues := values
    variantValues := [u64 0, u64 0, u64 0]
    frozenObservation := observation
    variantObservation := observe av d.state.mem 0 0 0
    frozenRun := executed
    variantRun := zero_run entries.variantReady
    frozenReturn := returned
    variantReturn := rfl
    frozenObserved := observed
    variantObserved := zero_observed av d
    frozenSafe := safe
    variantSafe := zero_safe av entries.variantReady
    frozenImmutable := immutable
    variantImmutable := fun _ _ _ _ _ => rfl }
  have pair := pair_variant_todo entries (zeroEntry d).todo
  have bytes := (memory af av c (zeroEntry d) pre pair same contract pools runs).2.1
  have after := (bytes _ (level_zero_public af)).2
  have initialized := frozen_level_zero_initialized af c n result pre executed values returned
  have uninitialized := variant_entry_level_uninitialized pre entries
  change result.config.state.initialized af.scratch = d.state.initialized af.scratch at after
  rw [initialized, uninitialized] at after
  contradiction

theorem root_memory_entry_obstruction (af av : EntryInput) (c d : Config)
    (pre : RootPre af c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) (pools : PoolsReady av d) :
    ¬ LegacyRootMemoryAgrees := by
  have original := pre
  obtain ⟨_, m, hc, start⟩ := original
  obtain ⟨ir, n, result, observation, start', executed, observed, safe, immutable⟩ :=
    S3.source_completion af m hc
  have equal : ir = c := Except.ok.inj (start'.symm.trans start)
  obtain ⟨values, returned⟩ := observed_returned af result observation observed
  exact root_memory_run_obstruction af av c d pre entries same contract pools
    n result observation values (equal ▸ executed) observed returned
    (equal ▸ safe) (equal ▸ immutable)

#print axioms zero_step
#print axioms root_memory_run_obstruction
#print axioms root_memory_entry_obstruction
end S4Shape.V2.RootMemory
