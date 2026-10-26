import S4Shape.V2.RootMemory.CellLockstep
import Validator.Lower.FragmentV1.Simulation.Frames.Prepare

-- @ref LLP 0002.003#118-s4-the-route — protect arbitrary old cells unreachable from the root frame through allocation, forwarding, and return.
namespace S4Shape.V2.RootMemory.CellProtection
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def NoCell (cell : Nat) (frame : Frame) : Prop := ∀ b ∈ frame.bindings, b.cell ≠ cell
def Hidden (cell : Nat) (c : Config) : Prop :=
  ∀ frame ∈ c.frame :: c.callers.map (·.frame), NoCell cell frame

private theorem argument (h : prepareArg caller before param arg = .ok after)
    (callerHidden : NoCell cell caller) (calleeHidden : NoCell cell before.callee) :
    NoCell cell after.callee ∧ after.state.cells cell = before.state.cells cell := by
  cases Frames.argumentTransfer caller before after param arg h with
  | value name expr value state unsupplied evaluated written =>
    obtain ⟨b,_,member,_,_,state⟩ := Frames.write_effect before.callee before.state state name value written
    refine ⟨calleeHidden,?_⟩
    rw [state]
    exact ite_eq_right (Ne.symm (calleeHidden b member))
  | buffer => exact ⟨calleeHidden,rfl⟩
  | inout names actuals targets sources first source target arity head unreserved unshared unsupplied typed =>
    refine ⟨?_,rfl⟩
    intro binding member
    obtain ⟨original,originalMember,rfl⟩ := List.mem_map.mp member
    cases selected : (targets.zip sources).find? (fun pair => pair.1.decl.name == original.decl.name) with
    | none => simpa only [selected] using calleeHidden original originalMember
    | some pair =>
      rcases pair with ⟨destination,owner⟩
      have pairMember := List.mem_of_find?_eq_some selected
      have ownerMember := Frames.rootBindings_member caller actuals sources source owner (List.of_mem_zip pairMember).2
      simpa only [selected] using callerHidden owner ownerMember

private theorem arguments (h : prepareArgs caller before params args = .ok after)
    (callerHidden : NoCell cell caller) (calleeHidden : NoCell cell before.callee) :
    NoCell cell after.callee ∧ after.state.cells cell = before.state.cells cell := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases h; exact ⟨calleeHidden,rfl⟩
    | cons _ _ => simp [prepareArgs] at h
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at h
    | cons arg args =>
      cases first : prepareArg caller before param arg with
      | error message => simp [prepareArgs,first,Bind.bind,Except.bind] at h
      | ok middle =>
        have last : prepareArgs caller middle params args = .ok after := by
          simpa [prepareArgs,first,Bind.bind,Except.bind] using h
        have front := argument first callerHidden calleeHidden
        have tail := ih last front.1
        exact ⟨tail.1,tail.2.trans front.2⟩

private theorem call (h : prepareCall p c dst name args = .ok t)
    (old : cell < c.state.nextCell) (hidden : Hidden cell c) :
    Hidden cell t ∧ t.state.cells cell = c.state.cells cell := by
  obtain ⟨fn,frame,state,prepared,_,allocated,args,rfl⟩ := Frames.prepareCall_effect p c t dst name args h
  have noFreshCell : NoCell cell frame := by
    intro b member
    have lower := (Frames.allocateFrame_cell_bounds fn c.state state frame allocated b member).1
    omega
  have preparedHidden := arguments args (hidden c.frame (by simp)) noFreshCell
  obtain ⟨_,_,_,state⟩ := Frames.allocateFrame_effect fn c.state frame state allocated
  refine ⟨?_,preparedHidden.2.trans (by rw [state])⟩
  intro active member
  rcases List.mem_cons.mp member with rfl | older
  · exact preparedHidden.1
  · simp only [List.map_cons,List.mem_cons] at older
    rcases older with rfl | older
    · exact hidden c.frame (by simp)
    · exact hidden active (List.mem_cons_of_mem _ older)

private theorem returning (h : returnValues c values = .ok (.next t)) (hidden : Hidden cell c) :
    Hidden cell t ∧ t.state.cells cell = c.state.cells cell := by
  obtain ⟨caller,older,stack,_,_,assigned,frame,_,callers⟩ := Frames.returnValues_next c t values h
  refine ⟨?_,?_⟩
  · intro active member
    apply hidden active
    simpa only [frame,callers,stack,List.map_cons,List.mem_cons] using List.mem_cons_of_mem c.frame member
  · exact Frames.assignValues_cells_outside caller.frame c.state t.state caller.destinations values assigned cell
      (fun b member _ => Ne.symm (hidden caller.frame (by simp [stack]) b member))

theorem step (next : Showcase.FragmentV1.step p c = .next t)
    (old : cell < c.state.nextCell) (hidden : Hidden cell c) :
    Hidden cell t ∧ t.state.cells cell = c.state.cells cell := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared =>
      exact call (c := {c with todo := rest}) prepared old hidden
    | returned es vs rest todo evaluated returned =>
      exact returning (c := {c with todo := rest}) returned hidden
    | implicit todo void returned => exact returning returned hidden
  · obtain ⟨frame,callers,_⟩ := Statements.preserves_frame transfer next
    refine ⟨by simpa only [Hidden,frame,callers] using hidden,?_⟩
    rcases CellLockstep.ordinary_cells transfer next with same | ⟨b,member,v,same⟩
    · exact congrFun same cell
    · rw [same]
      exact ite_eq_right (Ne.symm (hidden c.frame (by simp) b member))

theorem steps (path : Steps p count c t) (old : cell < c.state.nextCell) (hidden : Hidden cell c) :
    t.state.cells cell = c.state.cells cell := by
  induction path with
  | refl _ => rfl
  | cons next _ ih =>
    have front := step next old hidden
    have tail := ih (Nat.lt_of_lt_of_le old (ScanMemory.step_nextCell next)) front.1
    exact tail.trans front.2

theorem returned_cells (executed : run p fuel c = result)
    (returned : result.outcome = .returned values) (old : cell < c.state.nextCell)
    (hidden : Hidden cell c) : result.config.state.cells cell = c.state.cells cell := by
  obtain ⟨_,last,_,path,_,state,_⟩ := returned_path executed returned
  rw [state]
  exact steps path old hidden

theorem variant_old_cells (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d)
    (runs : RootRuns af av c d) :
    ∀ cell, cell < d.state.nextCell → NoCell cell d.frame →
      runs.variantResult.config.state.cells cell = d.state.cells cell := by
  intro cell old hidden
  apply returned_cells runs.variantRun runs.variantReturn old
  intro frame member
  have callers := root_callers_nil entries.variantReady
  have same : frame = d.frame := by simpa only [callers,List.map_nil,List.mem_singleton] using member
  exact same ▸ hidden

#print axioms step
#print axioms variant_old_cells
end S4Shape.V2.RootMemory.CellProtection
