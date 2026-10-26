import S4Shape.V2.RootMemory.Prepared
import S4Shape.V2.RootMemory.Entry
import S4Shape.V2.ScanMemory.Assembly
import Validator.Lower.FragmentV1.Simulation.Boundary.Source

-- @ref LLP 0002.003#118-s4-the-route — project actual returned root runs to stores without normalizing either function.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation.Boundary
set_option maxHeartbeats 1000000

/-- The final return evaluates expressions but changes no source state. -/
theorem returned_path (executed : run p fuel c = result)
    (returned : result.outcome = .returned values) :
    ∃ count last, count < fuel ∧ Steps p count c last ∧
      step p last = .halt (.returned values) result.config ∧
      result.config.state = last.state ∧ result.config.callers = [] := by
  have complete : (run p fuel c).outcome ≠ .exhausted := by
    rw [executed,returned]
    intro impossible
    cases impossible
  obtain ⟨count,last,out,final,bound,path,halt,equal⟩ := completed_path p fuel c complete
  have resultEq : (⟨out,final⟩ : Result) = result := equal.symm.trans executed
  have outcome : out = .returned values := (congrArg Result.outcome resultEq).trans returned
  subst out
  have endpoint : final = result.config := congrArg Result.config resultEq
  subst final
  obtain ⟨es,rest,_,_,callers,final⟩ := step_returned p last result.config values halt
  exact ⟨count,last,bound,path,halt,by simpa using congrArg Config.state final,
    (congrArg Config.callers final).trans callers⟩

theorem safe_prefix (path : Steps p count c t) (bound : count ≤ fuel)
    (safe : AccessSafe p a fuel c) : AccessSafe p a count c := by
  induction path generalizing fuel with
  | refl _ => trivial
  | @cons c middle count t first path ih =>
    cases fuel with
    | zero => omega
    | succ fuel =>
      simp only [AccessSafe,first] at safe ⊢
      exact ⟨safe.1,ih (by omega) safe.2⟩

theorem returned_trace (executed : run p fuel c = result)
    (returned : result.outcome = .returned values) (safe : AccessSafe p a fuel c) :
    ∃ writes, ScanMemory.Trace c.state result.config.state writes := by
  obtain ⟨count,last,bound,path,_,state,_⟩ := returned_path executed returned
  obtain ⟨writes,trace⟩ := ScanMemory.steps_trace path
    (safe_prefix path (Nat.le_of_lt bound) safe)
  exact ⟨writes,state ▸ trace⟩

theorem returned_nextCell (executed : run p fuel c = result)
    (returned : result.outcome = .returned values) :
    c.state.nextCell ≤ result.config.state.nextCell := by
  obtain ⟨_,last,_,path,_,state,_⟩ := returned_path executed returned
  rw [state]
  exact ScanMemory.steps_nextCell path

theorem root_run_traces (runs : RootRuns af av c d) :
    ∃ xs ys, ScanMemory.Trace c.state runs.frozenResult.config.state xs ∧
      ScanMemory.Trace d.state runs.variantResult.config.state ys := by
  obtain ⟨xs,frozen⟩ := returned_trace runs.frozenRun runs.frozenReturn runs.frozenSafe
  obtain ⟨ys,variant⟩ := returned_trace runs.variantRun runs.variantReturn runs.variantSafe
  exact ⟨xs,ys,frozen,variant⟩

/-- These clauses require no replay or new row: they hold for the actual runs
already quantified by RootMemoryAgrees. -/
theorem variant_basic_effects (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d)
    (runs : RootRuns af av c d) :
    runs.variantResult.config.callers = d.callers ∧
    d.state.nextCell ≤ runs.variantResult.config.state.nextCell ∧
    ∀ addr, d.state.initialized addr = true →
      runs.variantResult.config.state.initialized addr = true := by
  obtain ⟨_,_,_,_,_,_,callers⟩ := returned_path runs.variantRun runs.variantReturn
  obtain ⟨writes,trace⟩ := returned_trace runs.variantRun runs.variantReturn runs.variantSafe
  exact ⟨callers.trans (root_callers_nil entries.variantReady).symm,
    returned_nextCell runs.variantRun runs.variantReturn,
    fun _ initialized => trace.initialized_mono initialized⟩

#print axioms returned_trace
#print axioms variant_basic_effects
end S4Shape.V2.RootMemory
