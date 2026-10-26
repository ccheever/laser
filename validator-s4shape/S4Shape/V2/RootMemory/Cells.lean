import S4Shape.V2.RootMemory.ReadOnlyCells
import S4Shape.V2.RootMemory.TraceAssembly

-- @ref LLP 0002.003#118-s4-the-route — close every non-byte variant effect clause on the quoted root.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem bodies_safe_of_all (safe : p.functions.all (fun fn => ReadOnlyControl.stmtSafe name fn.body) = true) :
    ReadOnlyCells.BodiesSafe name p := by
  intro callee fn lookup
  exact List.all_eq_true.mp safe fn (Frames.function_lookup p callee fn lookup).1

/-- The checks reduce the two literal programs' statement syntax only. There
is no evaluation of scanLocals, execution fuel, or complete root execution. -/
theorem literal_protects_n :
    shapeProgram.functions.all (fun fn => ReadOnlyControl.stmtSafe "n@4773" fn.body) = true := by
  decide +kernel

theorem literal_protects_capacity :
    shapeProgram.functions.all (fun fn => ReadOnlyControl.stmtSafe "tok_cap@4807" fn.body) = true := by
  decide +kernel

theorem returned_read (bodies : ReadOnlyCells.BodiesSafe name p) (ready : FrameReady fn c)
    (lookup : p.function fn.name = .ok fn) (todo : c.todo = [.stmt fn.body])
    (callers : c.callers = []) (executed : run p fuel c = result)
    (returned : result.outcome = .returned values) :
    result.config.frame.read result.config.state name = c.frame.read c.state name := by
  have frame := CellLockstep.returned_frame executed returned callers
  rw [frame]
  cases binding : c.frame.binding name with
  | error message => simp [Frame.read,binding,Bind.bind,Except.bind]
  | ok b =>
    have member := Frames.binding_member c.frame name b binding
    have old := (ready.2.2.2.2.1 b member).1
    have aliases : ReadOnlyCells.Aliases name b.cell c.frame := by
      intro other otherMember same
      have equal := Hoare.CoreRules.cell_injective ready.2.2.2.1 otherMember member same
      rw [equal]
      exact Hoare.CoreRules.binding_name binding
    have inv : ReadOnlyCells.Invariant name b.cell c := by
      refine ⟨aliases,?_,?_⟩
      · rw [todo]
        intro task taskMember
        have same : task = .stmt fn.body := List.mem_singleton.mp taskMember
        subst task
        exact bodies fn.name fn lookup
      · simp [callers]
    obtain ⟨_,last,_,path,_,state,_⟩ := returned_path executed returned
    have cells : result.config.state.cells b.cell = c.state.cells b.cell := by
      rw [state]
      exact ReadOnlyCells.steps bodies path old inv
    simp only [Frame.read,binding,Bind.bind,Except.bind,cells]

theorem variant_formals (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d)
    (prepared : Prepared d) (runs : RootRuns af av c d) :
    ∀ name ∈ shapeRoot.params.flatMap paramNames,
      runs.variantResult.config.frame.read runs.variantResult.config.state name = d.frame.read d.state name := by
  intro name formal
  have params : shapeRoot.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
  rw [params] at formal
  simp only [List.mem_cons,List.not_mem_nil,or_false] at formal
  have callers := root_callers_nil entries.variantReady
  have lookup : shapeProgram.function shapeRoot.name = .ok shapeRoot := root_exact
  rcases formal with rfl | rfl
  · exact returned_read (bodies_safe_of_all literal_protects_n) entries.variantReady lookup prepared callers
      runs.variantRun runs.variantReturn
  · exact returned_read (bodies_safe_of_all literal_protects_capacity) entries.variantReady lookup prepared callers
      runs.variantRun runs.variantReturn

/-- Frame restoration, fresh cells, unreachable old cells and both scalar
formals hold for every actual returned variant run at the prepared entry. -/
theorem variant_cells : VariantCellFrame := by
  intro af av c d pre entries same contract pools prepared runs
  have frame := CellLockstep.variant_frame_fresh entries runs
  exact ⟨frame.1,frame.2,CellProtection.variant_old_cells entries runs,
    fun name member _ => variant_formals entries prepared runs name member⟩

#print axioms literal_protects_n
#print axioms literal_protects_capacity
#print axioms variant_formals
#print axioms variant_cells
end S4Shape.V2.RootMemory
