import S4Shape.V2.RootMemory.Observation

-- @ref LLP 0002.003#118-s4-the-route — share actual root runs across exact byte subrows and derive the frozen footprint and observation.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 400000

def ReturnedRow (admit : Config → Prop) : Prop :=
  AtRootEntries fun af av c d _ => admit d → ∀ runs : RootRuns af av c d,
    runs.frozenValues = runs.variantValues

def ByteRow (admit : Config → Prop) (range : EntryInput → Addr → Prop) : Prop :=
  AtRootEntries fun af av c d _ => admit d → ∀ runs : RootRuns af av c d,
    ∀ addr, range af addr →
      runs.frozenResult.config.state.mem addr = runs.variantResult.config.state.mem addr ∧
      runs.frozenResult.config.state.initialized addr = runs.variantResult.config.state.initialized addr

def VariantEffectRow (admit : Config → Prop) : Prop :=
  AtRootEntries fun af av c d _ => admit d → ∀ runs : RootRuns af av c d,
    Effect shapeRoot d runs.variantResult.config (rootWrites af) []

/-- `admit` is explicit: `True` gives the existing row; the actual root task list
gives the useful repaired entry domain. No completion or safety premise is added. -/
structure Rows (admit : Config → Prop) : Prop where
  returned : ReturnedRow admit
  tokens : ByteRow admit (fun a => TokenRange a 0 (2*a.n+1))
  refusals : ByteRow admit (fun a => ByteRange a.refusals 0 (12*20))
  levels : ByteRow admit (fun a => levelWrites a.scratch)
  saved : ByteRow admit (fun a => levelWrites (savedBase a))
  footprint : VariantEffectRow admit

def AgreesOn (admit : Config → Prop) : Prop :=
  AtRootEntries fun af av c d _ => admit d → ∀ runs : RootRuns af av c d,
    runs.frozenObservation = runs.variantObservation ∧
    PublicEqual (Public af) runs.frozenResult.config runs.variantResult.config ∧
    Effect LaserFragment.fn_935 c runs.frozenResult.config (rootWrites af) [] ∧
    Effect shapeRoot d runs.variantResult.config (rootWrites af) []

theorem public_equal_of_effects {writes : Addr → Prop} (before : PublicEqual visible c d)
    (frozen : Effect fn c t writes mutableF) (variant : Effect vn d u writes mutableV)
    (written : ∀ addr, writes addr → t.state.mem addr = u.state.mem addr ∧
      t.state.initialized addr = u.state.initialized addr) : PublicEqual visible t u := by
  intro addr visibleAt
  by_cases wrote : writes addr
  · exact written addr wrote
  · obtain ⟨_, _, _, _, outsideF, _⟩ := frozen
    obtain ⟨_, _, _, _, outsideV, _⟩ := variant
    obtain ⟨memF, initF⟩ := outsideF addr wrote
    obtain ⟨memV, initV⟩ := outsideV addr wrote
    obtain ⟨mem, init⟩ := before addr visibleAt
    exact ⟨memF.trans (mem.trans memV.symm), initF.trans (init.trans initV.symm)⟩

theorem agrees_on_of_rows (rows : Rows admit) : AgreesOn admit := by
  intro af av c d pre entries caller contract pools admitted runs
  have frozen := frozen_effect af c runs.frozenFuel runs.frozenResult pre
    runs.frozenRun runs.frozenValues runs.frozenReturn
  have variant := rows.footprint af av c d pre entries caller contract pools admitted runs
  have written : ∀ addr, rootWrites af addr →
      runs.frozenResult.config.state.mem addr = runs.variantResult.config.state.mem addr ∧
      runs.frozenResult.config.state.initialized addr = runs.variantResult.config.state.initialized addr := by
    intro addr write
    rcases write with tokens | refusals | levels | saved
    · exact rows.tokens af av c d pre entries caller contract pools admitted runs addr tokens
    · exact rows.refusals af av c d pre entries caller contract pools admitted runs addr refusals
    · exact rows.levels af av c d pre entries caller contract pools admitted runs addr levels
    · exact rows.saved af av c d pre entries caller contract pools admitted runs addr saved
  have bytes := public_equal_of_effects entries.memory frozen variant written
  have values := rows.returned af av c d pre entries caller contract pools admitted runs
  have outcomes : runs.frozenResult.outcome = runs.variantResult.outcome :=
    runs.frozenReturn.trans ((congrArg Outcome.returned values).trans runs.variantReturn.symm)
  have initialContract : ∃ m, InputContract lexerS3 af m := by
    obtain ⟨_, m, valid, _⟩ := pre
    exact ⟨m, valid⟩
  obtain ⟨m, valid⟩ := initialContract
  exact ⟨result_observation_equal valid caller _ _ bytes outcomes _ _
    runs.frozenObserved runs.variantObserved, bytes, frozen, variant⟩

theorem root_memory_of_rows (rows : Rows (fun _ => True)) : RootMemoryAgrees := by
  intro af av c d pre entries caller contract pools runs
  exact agrees_on_of_rows rows af av c d pre entries caller contract pools trivial runs

theorem returned_of_root_values (values : RootValuesAgree) : ReturnedRow admit := by
  intro af av c d pre entries caller contract pools _ runs
  exact (values af av c d pre entries caller contract pools runs).1

def Prepared (d : Config) : Prop := d.todo = [.stmt shapeRoot.body]

theorem prepared_root_memory_of_rows (rows : Rows Prepared) : AgreesOn Prepared :=
  agrees_on_of_rows rows

#print axioms agrees_on_of_rows
#print axioms root_memory_of_rows
#print axioms returned_of_root_values
#print axioms prepared_root_memory_of_rows
end S4Shape.V2.RootMemory
