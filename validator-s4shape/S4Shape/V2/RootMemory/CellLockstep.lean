import S4Shape.V2.RootMemory.RunTrace
import Validator.Lower.FragmentV1.Simulation.Frames.Fresh

-- @ref LLP 0002.003#118-s4-the-route — discharge root frame restoration and fresh-cell clauses from actual interpreter transitions.
namespace S4Shape.V2.RootMemory.CellLockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 2000000
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

def bottom (frame : Frame) : List Caller → Frame
  | [] => frame
  | caller :: rest => bottom caller.frame rest

theorem bottom_step (next : step p c = .next t) : bottom t.frame t.callers = bottom c.frame c.callers := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,_,_,_,_,_,_,stack⟩ := Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
      rw [stack]
      rfl
    | returned es vs rest todo evaluated returned =>
      obtain ⟨caller,older,stack,_,_,_,frame,_,callers⟩ := Frames.returnValues_next {c with todo := rest} t vs returned
      rw [frame,callers]
      change bottom caller.frame older = bottom c.frame c.callers
      rw [stack]
      rfl
    | implicit todo void returned =>
      obtain ⟨caller,older,stack,_,_,_,frame,_,callers⟩ := Frames.returnValues_next c t [] returned
      rw [frame,callers,stack]
      rfl
  · obtain ⟨frame,callers,_⟩ := Statements.preserves_frame transfer next
    rw [frame,callers]

theorem bottom_steps (path : Steps p count c t) : bottom t.frame t.callers = bottom c.frame c.callers := by
  induction path with
  | refl _ => rfl
  | cons next _ ih => exact ih.trans (bottom_step next)

def Bounds (c : Config) : Prop :=
  (∀ frame ∈ c.frame :: c.callers.map (·.frame), ∀ b ∈ frame.bindings, b.cell < c.state.nextCell) ∧
  ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none

theorem bounds_at_root (ready : FrameReady shapeRoot d) : Bounds d := by
  have callers := root_callers_nil ready
  refine ⟨?_,ready.2.2.2.2.2.2.2.2.1⟩
  intro frame member b binding
  have same : frame = d.frame := by simpa only [callers,List.map_nil,List.mem_singleton] using member
  subst frame
  exact (ready.2.2.2.2.1 b binding).1

private theorem bounds_call (h : prepareCall p c dst name args = .ok t) (bounds : Bounds c) : Bounds t := by
  obtain ⟨fn,frame,state,prepared,lookup,allocated,arguments,rfl⟩ := Frames.prepareCall_effect p c t dst name args h
  obtain ⟨_,_,_,stateEq⟩ := Frames.allocateFrame_effect fn c.state frame state allocated
  have initial : Frames.BoundedPrepared (c.state.nextCell+fn.locals.length) {callee := frame,state} := by
    refine ⟨fun b hb => (Frames.allocateFrame_cell_bounds fn c.state state frame allocated b hb).2,?_⟩
    intro cell high
    rw [stateEq]
    exact bounds.2 cell (by omega)
  have preparedBound := Frames.prepareArgs_bounded _ c.frame _ prepared fn.params args arguments
    (fun b hb => Nat.lt_of_lt_of_le (bounds.1 c.frame (by simp) b hb) (Nat.le_add_right _ _)) initial
  have counter := (Frames.prepareArgs_preserves c.frame _ prepared fn.params args arguments).2.2.2.1
  rw [stateEq] at counter
  refine ⟨?_,?_⟩
  · intro active member b hb
    rw [counter]
    rcases List.mem_cons.mp member with rfl | older
    · exact preparedBound.1 b hb
    · simp only [List.map_cons,List.mem_cons] at older
      rcases older with rfl | older
      · exact Nat.lt_of_lt_of_le (bounds.1 c.frame (by simp) b hb) (Nat.le_add_right _ _)
      · exact Nat.lt_of_lt_of_le (bounds.1 active (List.mem_cons_of_mem _ older) b hb) (Nat.le_add_right _ _)
  · intro cell high
    exact preparedBound.2 cell (by simpa only [counter] using high)

private theorem bounds_return (h : returnValues c values = .ok (.next t)) (bounds : Bounds c) : Bounds t := by
  obtain ⟨caller,older,stack,_,_,assigned,frame,_,callers⟩ := Frames.returnValues_next c t values h
  have counter := (Frames.assignValues_preserves caller.frame c.state t.state caller.destinations values assigned).2.2.2
  refine ⟨?_,Frames.assignValues_fresh caller.frame c.state t.state caller.destinations values assigned
    (fun b hb => bounds.1 caller.frame (by simp [stack]) b hb) bounds.2⟩
  intro active member b hb
  rw [counter]
  apply bounds.1 active _ b hb
  simpa only [frame,callers,stack,List.map_cons,List.mem_cons] using List.mem_cons_of_mem c.frame member

/-- A non-call step writes either no cell or one binding of its current frame.
Stores and access logging affect only the byte projection. -/
theorem ordinary_cells (noTransfer : ¬ FrameTransfer c) (next : step p c = .next t) :
    t.state.cells = c.state.cells ∨
      ∃ b ∈ c.frame.bindings, ∃ v, t.state.cells = (c.state.setCell b.cell v).cells := by
  have ok : perform p c = .ok (.next t) := by
    unfold step at next
    cases h : perform p c <;> simp_all
  cases c with
  | mk state frame todo callers =>
    cases todo with
    | nil => exact False.elim (noTransfer trivial)
    | cons task rest =>
      cases task with
      | stmt stmt =>
        cases stmt with
        | assign dst expr =>
          obtain ⟨v,s,_,written,rfl⟩ := Statements.assign_source p ⟨state,frame,[],callers⟩ t rest dst expr next
          obtain ⟨b,_,member,_,_,rfl⟩ := Frames.write_effect frame state s dst v written
          exact Or.inr ⟨b,member,v,rfl⟩
        | load dst buf idx field check =>
          obtain ⟨b,fld,addr,s,_,written,rfl⟩ := Statements.load_source p ⟨state,frame,[],callers⟩ t rest dst buf idx field check next
          obtain ⟨binding,_,member,_,_,rfl⟩ := Frames.write_effect frame state s dst _ written
          exact Or.inr ⟨binding,member,_,rfl⟩
        | call dst name args site => exact False.elim (noTransfer trivial)
        | ret expressions => exact False.elim (noTransfer trivial)
        | loadLane dst buf offset check =>
          simp only [perform,performStmt] at ok
          obtain ⟨tuple,_,ok⟩ := (Statements.bind_ok _ _ _).mp ok
          rcases tuple with ⟨b,addr,allowed⟩
          cases allowed with
          | false => cases ok
          | true =>
            simp only [Bool.not_true,Bool.false_eq_true,ite_false] at ok
            obtain ⟨s,written,ok⟩ := (Statements.bind_ok _ _ _).mp ok
            have equal := (Transition.next.inj (Except.ok.inj ok)).symm
            subst t
            obtain ⟨binding,_,member,_,_,rfl⟩ := Frames.write_effect frame state s dst _ written
            exact Or.inr ⟨binding,member,_,rfl⟩
        | _ =>
          all_goals simp only [perform,performStmt,bind,Except.bind,pure,Except.pure] at ok
          all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
            Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
          all_goals try contradiction
          all_goals cases ok <;> exact Or.inl rfl
      | _ =>
        all_goals simp only [perform,bind,Except.bind,pure,Except.pure] at ok
        all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
          Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
        all_goals try contradiction
        all_goals cases ok <;> exact Or.inl rfl

theorem bounds_step (next : step p c = .next t) (bounds : Bounds c) : Bounds t := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared => exact bounds_call prepared bounds
    | returned es vs rest todo evaluated returned => exact bounds_return returned bounds
    | implicit todo void returned => exact bounds_return returned bounds
  · obtain ⟨frame,callers,counter⟩ := Statements.preserves_frame transfer next
    refine ⟨by simpa only [frame,callers,counter] using bounds.1,?_⟩
    intro cell high
    rw [counter] at high
    rcases ordinary_cells transfer next with same | ⟨b,member,v,same⟩
    · rw [same]
      exact bounds.2 cell high
    · rw [same]
      have lower := bounds.1 c.frame (by simp) b member
      change (if cell = b.cell then _ else _) = none
      rw [ite_eq_right (by omega)]
      exact bounds.2 cell high

theorem bounds_steps (path : Steps p count c t) (bounds : Bounds c) : Bounds t := by
  induction path with
  | refl _ => exact bounds
  | cons next _ ih => exact ih (bounds_step next bounds)

theorem returned_frame (executed : run p fuel c = result)
    (returned : result.outcome = .returned values) (callers : c.callers = []) : result.config.frame = c.frame := by
  obtain ⟨_,last,_,path,halt,_,_⟩ := returned_path executed returned
  obtain ⟨_,_,_,_,empty,final⟩ := Lower.FragmentV1.Simulation.Boundary.step_returned p last result.config values halt
  have equal := bottom_steps path
  simpa only [final,empty,callers,bottom] using equal

theorem returned_fresh (executed : run p fuel c = result)
    (returned : result.outcome = .returned values) (bounds : Bounds c) :
    ∀ cell, result.config.state.nextCell ≤ cell → result.config.state.cells cell = none := by
  obtain ⟨_,last,_,path,_,state,_⟩ := returned_path executed returned
  rw [state]
  exact (bounds_steps path bounds).2

theorem variant_frame_fresh (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d)
    (runs : RootRuns af av c d) :
    runs.variantResult.config.frame = d.frame ∧
    ∀ cell, runs.variantResult.config.state.nextCell ≤ cell →
      runs.variantResult.config.state.cells cell = none :=
  ⟨returned_frame runs.variantRun runs.variantReturn (root_callers_nil entries.variantReady),
    returned_fresh runs.variantRun runs.variantReturn (bounds_at_root entries.variantReady)⟩

#print axioms bounds_step
#print axioms variant_frame_fresh
end S4Shape.V2.RootMemory.CellLockstep
