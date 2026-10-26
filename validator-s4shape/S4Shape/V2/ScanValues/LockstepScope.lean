import S4Shape.V2.ScanValues.LockstepEndpoints
import Validator.Lower.FragmentV1.Simulation.Frames.Prepare
import Validator.Lower.FragmentV1.Simulation.Frames.Fresh
import Validator.Lower.FragmentV1.Simulation.Statements.Source

-- @ref LLP 0002.003#118-s4-the-route — a returned frame's private cell cannot reappear in a later invocation.
namespace S4Shape.V2.ScanValues.Lockstep
open Validator Showcase.FragmentV1 Hoare
open Lower.FragmentV1.Simulation.Frames
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- No live or suspended frame can address the old private cell. Allocation
always starts above it; forwarding can use only existing bindings. -/
def FrameOmits (cell : Nat) (frame : Frame) : Prop := ∀ b ∈ frame.bindings, b.cell ≠ cell

structure CellAbsent (cell : Nat) (c : Config) : Prop where
  old : cell < c.state.nextCell
  active : FrameOmits cell c.frame
  suspended : ∀ caller ∈ c.callers, FrameOmits cell caller.frame

theorem CellAbsent.with_todo (absent : CellAbsent cell c) (todo : List Task) :
    CellAbsent cell {c with todo} := ⟨absent.old,absent.active,absent.suspended⟩

private theorem argument_omits
    (prepared : prepareArg caller before param arg = .ok after)
    (source : FrameOmits cell caller) (target : FrameOmits cell before.callee) :
    FrameOmits cell after.callee := by
  cases argumentTransfer caller before after param arg prepared with
  | value name expr value state unsupplied evaluated written => exact target
  | buffer => exact target
  | inout names actuals targets sources first sourceRoot targetRoot arity head unreserved unshared unsupplied typed =>
    intro binding member
    simp only [forwardBindings] at member
    obtain ⟨original,originalMember,same⟩ := List.mem_map.mp member
    subst binding
    cases selected : (targets.zip sources).find? (fun pair => pair.1.decl.name == original.decl.name) with
    | none => simpa only [selected] using target original originalMember
    | some pair =>
      have pairMember := List.mem_of_find?_eq_some selected
      simpa only [selected] using source pair.2
        (rootBindings_member caller actuals sources sourceRoot pair.2 (List.of_mem_zip pairMember).2)

private theorem arguments_omit
    (prepared : prepareArgs caller before params args = .ok after)
    (source : FrameOmits cell caller) (target : FrameOmits cell before.callee) :
    FrameOmits cell after.callee := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases prepared; exact target
    | cons => simp [prepareArgs] at prepared
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at prepared
    | cons arg args =>
      cases first : prepareArg caller before param arg with
      | error => simp [prepareArgs,first,Bind.bind,Except.bind] at prepared
      | ok middle =>
        have tail : prepareArgs caller middle params args = .ok after := by
          simpa only [prepareArgs,first,Bind.bind,Except.bind] using prepared
        exact ih tail (argument_omits first source target)

private theorem call_omits (absent : CellAbsent cell c)
    (prepared : prepareCall p c destinations name args = .ok next) : CellAbsent cell next := by
  obtain ⟨fn,frame,state,ready,lookup,allocated,arguments,rfl⟩ :=
    prepareCall_effect p c next destinations name args prepared
  have initial : FrameOmits cell frame := by
    intro binding member
    have bound := (allocateFrame_cell_bounds fn c.state state frame allocated binding member).1
    have := absent.old
    omega
  have target := arguments_omit arguments absent.active initial
  have counter := (prepareArgs_preserves c.frame _ ready fn.params args arguments).2.2.2.1
  have allocatedState := (allocateFrame_effect fn c.state frame state allocated).2.2.2
  refine ⟨?_,target,?_⟩
  · dsimp only
    rw [counter,allocatedState]
    exact Nat.lt_of_lt_of_le absent.old (Nat.le_add_right _ _)
  · intro caller member
    rcases List.mem_cons.mp member with rfl | member
    · exact absent.active
    · exact absent.suspended caller member

private theorem return_omits (absent : CellAbsent cell c)
    (returned : returnValues c values = .ok (.next next)) : CellAbsent cell next := by
  obtain ⟨caller,rest,stack,arity,typed,assigned,frame,todo,callers⟩ := returnValues_next c next values returned
  have counter := (returnValues_preserves c next values returned).2.2.2
  refine ⟨by rw [counter]; exact absent.old,?_,?_⟩
  · rw [frame]
    exact absent.suspended caller (by rw [stack]; simp)
  · intro older member
    rw [callers] at member
    exact absent.suspended older (by rw [stack]; simp [member])

theorem step_grows (nextStep : step p c = .next next) : c.state.nextCell ≤ next.state.nextCell := by
  by_cases transfer : Lower.FragmentV1.Simulation.FrameTransfer c
  · cases sourceTransfer p c next transfer nextStep with
    | call destinations name args site rest todo prepared =>
      obtain ⟨_,_,_,fn,_,counter,_⟩ := prepareCall_preserves p _ next destinations name args prepared
      rw [counter]
      exact Nat.le_add_right _ _
    | returned es values rest todo evaluated returned =>
      exact Nat.le_of_eq (returnValues_preserves _ next values returned).2.2.2.symm
    | implicit todo void returned =>
      exact Nat.le_of_eq (returnValues_preserves _ next [] returned).2.2.2.symm
  · exact Nat.le_of_eq (Lower.FragmentV1.Simulation.Statements.preserves_frame transfer nextStep).2.2.symm

theorem CellAbsent.step (absent : CellAbsent cell c) (nextStep : step p c = .next next) :
    CellAbsent cell next := by
  by_cases transfer : Lower.FragmentV1.Simulation.FrameTransfer c
  · cases sourceTransfer p c next transfer nextStep with
    | call destinations name args site rest todo prepared =>
      exact call_omits (absent.with_todo rest) prepared
    | returned es values rest todo evaluated returned =>
      exact return_omits (absent.with_todo rest) returned
    | implicit todo void returned => exact return_omits absent returned
  · obtain ⟨frame,callers,counter⟩ := Lower.FragmentV1.Simulation.Statements.preserves_frame transfer nextStep
    exact ⟨by rw [counter]; exact absent.old,by simpa only [frame] using absent.active,
      by simpa only [callers] using absent.suspended⟩

theorem CellAbsent.steps (absent : CellAbsent cell c) (path : Steps p n c next) :
    CellAbsent cell next := by
  induction path with
  | refl => exact absent
  | cons first rest ih => exact ih (absent.step first)

theorem steps_grow (path : Steps p n c next) : c.state.nextCell ≤ next.state.nextCell := by
  induction path with
  | refl => exact Nat.le_refl _
  | cons first rest ih => exact Nat.le_trans (step_grows first) ih

#print axioms CellAbsent.step
#print axioms CellAbsent.steps
#print axioms steps_grow
end S4Shape.V2.ScanValues.Lockstep
