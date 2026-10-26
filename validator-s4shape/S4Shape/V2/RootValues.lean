import S4Shape.V2.RootValuesObservation
import S4Shape.Cells

/-!
[observed] The existing memory row already fixes the checked observations and
both effects, hence all returned values, formal reads, and owned cells.
-- @ref LLP 0002.003#118-s4-the-route — eliminate a redundant root row without changing its witnesses.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

/-- This uses the same RootRuns witness as the memory row. No execution,
termination, syntax, or extra call-site hypothesis is added. -/
theorem root_values_of_memory (memory : RootMemoryAgrees) : RootValuesAgree := by
  intro af av c d pre entries same contract pools started runs
  obtain ⟨observations,_bytes,effectF,effectV⟩ :=
    memory af av c d pre entries same contract pools started runs
  have values := RootValues.observed_returns_equal af av
    runs.frozenResult runs.variantResult runs.frozenValues runs.variantValues
    runs.frozenObservation runs.variantObservation
    runs.frozenReturn runs.variantReturn runs.frozenObserved runs.variantObserved observations
  have formals : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames,
      runs.frozenResult.config.frame.read runs.frozenResult.config.state name =
        runs.variantResult.config.frame.read runs.variantResult.config.state name := by
    intro name member
    have variantMember : name ∈ shapeRoot.params.flatMap paramNames := by
      rw [entries.parameterModes]
      exact member
    have frozenRead := effectF.2.2.2.2.2.2.2.1 name member (by simp)
    have variantRead := effectV.2.2.2.2.2.2.2.1 name variantMember (by simp)
    exact frozenRead.trans ((entries.formals name member).trans variantRead.symm)
  exact ⟨values,formals,caller_cells_equal entries effectF effectV formals⟩

/-- Instantiate with the already required rootMemory field in SemanticRows.
The resulting term has exactly the rootValues field's type. -/
theorem root_values (memory : EmitRefines → ScanRefines → RootMemoryAgrees) :
    EmitRefines → ScanRefines → RootValuesAgree :=
  fun emit scan => root_values_of_memory (memory emit scan)

/-- Root assembly needs only the progress and memory rows; value equality is
a consequence of the latter, including its formal and cell components. -/
theorem root_function_assembly_of_progress_memory
    (complete : RootCompletes) (memory : RootMemoryAgrees) : RootRefines :=
  root_function_assembly complete (root_values_of_memory memory) memory

#print axioms root_values_of_memory
#print axioms root_values
#print axioms root_function_assembly_of_progress_memory
end S4Shape.V2
