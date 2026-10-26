import S4Shape.V2.ScanValueFrozen
import S4Shape.V2.ScanValueEntry
import S4Shape.V2.ScanValuePrep
import S4Shape.V2.ScanValueCells
import S4Shape.V2.ScanValueChecks
import S4Shape.V2.ScanValueAliases
import S4Shape.V2.ScanValueMux
import S4Shape.V2.ScanValueHelpers
import S4Shape.V2.EntryShape
import S4Shape.Effects

-- @ref LLP 0002.003#118-s4-the-route — separate scalar replay from effect bookkeeping while retaining the same actual runs.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

/-- Only the returned result list of the given paired executions. -/
def ScanReturnValues : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre (fun af av c d _ =>
    ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      runs.frozenValues = runs.variantValues)

/-- The six scalar cells scan_line may mutate. Other scalar formals and every
mapped caller cell are discharged by scan_values_of_rows from the effects. -/
def ScanMutableValues : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre (fun af av c d _ =>
    ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      ∀ name ∈ scanMutable,
        runs.frozenExit.frame.read runs.frozenExit.state name =
          runs.variantExit.frame.read runs.variantExit.state name)

/-- Exactly the effect conjuncts already required by the independent memory
row. No byte equality or successful-execution premise is added at entry. -/
def ScanValueEffects : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre (fun af av c d _ =>
    ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      Effect LaserFragment.fn_934 c runs.frozenExit (scanWritesFor af c) scanMutable ∧
      Effect shapeScan d runs.variantExit (scanWritesFor af c) scanMutable)

theorem scan_value_effects_of_memory
    (memory : MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable) :
    ScanValueEffects := by
  intro af av c d pre entries same contract pools runs
  exact (memory af av c d pre entries same contract pools runs).2

/-- All five protected scalar formals follow from the existing exact entry
relation and the effects; no lexical or optimizer replay is needed here. -/
theorem scan_readonly_values {writes : Addr → Prop} (entries : EntryPair LaserFragment.fn_934 shapeScan visible c d)
    (effectF : Effect LaserFragment.fn_934 c t writes scanMutable)
    (effectV : Effect shapeScan d u writes scanMutable)
    (name : Name) (formal : name ∈ LaserFragment.fn_934.params.flatMap paramNames)
    (unchanged : name ∉ scanMutable) :
    t.frame.read t.state name = u.frame.read u.state name := by
  obtain ⟨_,_,_,_,_,_,_,preservedF,_⟩ := effectF
  obtain ⟨_,_,_,_,_,_,_,preservedV,_⟩ := effectV
  have formalV : name ∈ shapeScan.params.flatMap paramNames := by
    rw [entries.parameterModes]
    exact formal
  exact (preservedF name formal unchanged).trans
    ((entries.formals name formal).trans (preservedV name formalV unchanged).symm)

/-- Closed assembly over two scalar sub-rows and the memory lane's existing
execution effects. The sub-rows quantify over exactly the same PairedRuns as
ValuesAgree; selecting convenient executions cannot satisfy this theorem. -/
theorem scan_values_of_rows (returned : ScanReturnValues) (mutable : ScanMutableValues)
    (effects : ScanValueEffects) :
    ValuesAgree LaserFragment.fn_934 shapeScan ScanPre := by
  intro af av c d pre entries same contract pools runs
  obtain ⟨effectF,effectV⟩ := effects af av c d pre entries same contract pools runs
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      runs.frozenExit.frame.read runs.frozenExit.state name =
        runs.variantExit.frame.read runs.variantExit.state name := by
    intro name formal
    by_cases changed : name ∈ scanMutable
    · exact mutable af av c d pre entries same contract pools runs name changed
    · exact scan_readonly_values entries effectF effectV name formal changed
  exact ⟨returned af av c d pre entries same contract pools runs,formals,
    caller_cells_equal entries effectF effectV formals⟩

theorem scan_values_of_memory (returned : ScanReturnValues) (mutable : ScanMutableValues)
    (memory : MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable) :
    ValuesAgree LaserFragment.fn_934 shapeScan ScanPre :=
  scan_values_of_rows returned mutable (scan_value_effects_of_memory memory)

/-- The lane's residual obligations are explicit hypotheses, in the same form
as the existing row interface. The memory row is consumed once for its effects;
no additional entry assumption or second tracker is introduced. -/
theorem scan_values
    (returned : EmitRefines → IdentRefines → ScanReturnValues)
    (mutable : EmitRefines → IdentRefines → ScanMutableValues)
    (memory : EmitRefines → IdentRefines →
      MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable)
    (emit : EmitRefines) (ident : IdentRefines) :
    ValuesAgree LaserFragment.fn_934 shapeScan ScanPre :=
  scan_values_of_memory (returned emit ident) (mutable emit ident) (memory emit ident)

/-- Metadata is proved through the constructor, avoiding optimizer evaluation. -/
theorem scan_parameter_modes : shapeScan.params = LaserFragment.fn_934.params := by
  simp only [shapeScan,S4Shape.shapeScan,scan_params]

theorem scan_result_types : shapeScan.results = LaserFragment.fn_934.results := by
  simp only [shapeScan,S4Shape.shapeScan,scan_results]

#print axioms scan_value_effects_of_memory
#print axioms scan_readonly_values
#print axioms scan_values_of_rows
#print axioms scan_values_of_memory
#print axioms scan_values
#print axioms scan_parameter_modes
#print axioms scan_result_types
end S4Shape.V2
