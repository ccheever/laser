import S4Shape.V2.ScanMemory.ScopedFrames
import Validator.Lower.FragmentV1.Simulation.Frames.Fresh
import Validator.Lower.FragmentV1.Simulation.Frames.Prepare

-- @ref LLP 0002.003#118-s4-the-route — project real scalar writes and argument forwarding onto protected cells.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def FrameCells (allowed : Nat → Prop) (frame : Frame) : Prop :=
  ∀ b ∈ frame.bindings, allowed b.cell

def CellDelta (allowed : Nat → Prop) (s t : State) : Prop :=
  ∀ cell, ¬ allowed cell → t.cells cell = s.cells cell

theorem CellDelta.refl (allowed : Nat → Prop) (s : State) : CellDelta allowed s s := fun _ _ => rfl

theorem CellDelta.trans (first : CellDelta allowed s t) (second : CellDelta allowed t u) :
    CellDelta allowed s u := fun cell outside => (second cell outside).trans (first cell outside)

theorem write_delta (guarded : FrameCells allowed frame)
    (write : frame.write s name value = .ok t) : CellDelta allowed s t := by
  obtain ⟨binding,_,member,_,_,rfl⟩ := Frames.write_effect frame s t name value write
  intro cell outside
  have different : cell ≠ binding.cell := by intro same; exact outside (same ▸ guarded binding member)
  simp only [State.setCell,different,ite_false]

theorem assignValues_delta (guarded : FrameCells allowed frame)
    (assigned : assignValues frame s names values = .ok t) : CellDelta allowed s t := by
  induction names generalizing s values with
  | nil => cases values <;> cases assigned; exact .refl _ _
  | cons name names ih =>
    cases values with
    | nil => cases assigned
    | cons value values =>
      simp only [assignValues] at assigned
      obtain ⟨middle,write,last⟩ := (Statements.bind_ok _ _ _).mp assigned
      exact (write_delta guarded write).trans (ih last)

theorem prepareArg_cells (callerCells : FrameCells allowed caller)
    (calleeCells : FrameCells allowed before.callee)
    (prepared : prepareArg caller before param arg = .ok after) :
    FrameCells allowed after.callee ∧ CellDelta allowed before.state after.state := by
  cases Frames.argumentTransfer caller before after param arg prepared with
  | value name expr value state _ _ write => exact ⟨calleeCells,write_delta calleeCells write⟩
  | buffer => exact ⟨calleeCells,.refl _ _⟩
  | inout names actuals targets sources first source target arity head unreserved unshared unsupplied typed =>
    refine ⟨?_,.refl _ _⟩
    intro binding member
    change binding ∈ Frames.forwardBindings before.callee.bindings targets sources at member
    unfold Frames.forwardBindings at member
    obtain ⟨original,originalMember,rfl⟩ := List.mem_map.mp member
    cases selected : (targets.zip sources).find? (fun pair => pair.1.decl.name == original.decl.name) with
    | none => simpa only [Frames.forwardBindings,selected] using calleeCells original originalMember
    | some pair =>
      have inZip := List.mem_of_find?_eq_some selected
      have sourceMember := Frames.rootBindings_member caller actuals sources source pair.2
        (List.of_mem_zip inZip).2
      simpa only [Frames.forwardBindings,selected] using callerCells pair.2 sourceMember

theorem prepareArgs_cells (callerCells : FrameCells allowed caller)
    (calleeCells : FrameCells allowed before.callee)
    (prepared : prepareArgs caller before params args = .ok after) :
    FrameCells allowed after.callee ∧ CellDelta allowed before.state after.state := by
  induction params generalizing before args with
  | nil => cases args <;> cases prepared; exact ⟨calleeCells,.refl _ _⟩
  | cons param params ih =>
    cases args with
    | nil => cases prepared
    | cons arg args =>
      simp only [prepareArgs] at prepared
      obtain ⟨middle,first,last⟩ := (Statements.bind_ok _ _ _).mp prepared
      obtain ⟨middleCells,firstDelta⟩ := prepareArg_cells callerCells calleeCells first
      obtain ⟨afterCells,lastDelta⟩ := ih middleCells last
      exact ⟨afterCells,firstDelta.trans lastDelta⟩

theorem prepareCall_cells (prepared : prepareCall p c dst name args = .ok t)
    (callerCells : FrameCells allowed c.frame)
    (freshCells : ∀ cell, c.state.nextCell ≤ cell → cell < t.state.nextCell → allowed cell) :
    FrameCells allowed t.frame ∧ CellDelta allowed c.state t.state := by
  obtain ⟨fn,frame,state,arguments,lookup,allocated,preparedArgs,eq⟩ :=
    Frames.prepareCall_effect p c t dst name args prepared
  have stateEq := (Frames.allocateFrame_effect fn c.state frame state allocated).2.2.2
  have newBound : FrameCells allowed frame := by
    intro b member
    obtain ⟨lower,upper⟩ := Frames.allocateFrame_cell_bounds fn c.state state frame allocated b member
    apply freshCells b.cell lower
    obtain ⟨fn',lookup',counter',_⟩ := (Frames.prepareCall_preserves p c t dst name args prepared).2.2.2
    have same : fn' = fn := Except.ok.inj (lookup'.symm.trans lookup)
    subst fn'
    simpa only [counter'] using upper
  obtain ⟨afterCells,delta⟩ := prepareArgs_cells callerCells newBound preparedArgs
  constructor
  · simpa only [eq,FrameCells] using afterCells
  · intro cell outside
    have equal := delta cell outside
    simpa only [eq,stateEq] using equal

private theorem perform_ok (h : step p c = .next t) : perform p c = .ok (.next t) := by
  unfold step at h
  cases hp : perform p c <;> simp_all

theorem ordinary_cells (guarded : FrameCells allowed c.frame)
    (transfer : ¬ FrameTransfer c) (next : step p c = .next t) : CellDelta allowed c.state t.state := by
  have hp := perform_ok next
  cases c with
  | mk state frame tasks callers =>
    cases tasks with
    | nil => exact False.elim (transfer trivial)
    | cons task rest =>
      cases task with
      | stmt statement =>
        cases statement with
        | call _ _ _ _ | ret _ => all_goals exact False.elim (transfer trivial)
        | assign dst expr =>
          obtain ⟨v,s,_,write,rfl⟩ := Statements.assign_source p ⟨state,frame,[],callers⟩ t rest dst expr next
          simpa only [CellDelta,recordAccess] using (write_delta guarded write)
        | load dst buf idx field check =>
          obtain ⟨b,fld,addr,s,_,write,rfl⟩ := Statements.load_source p ⟨state,frame,[],callers⟩ t rest dst buf idx field check next
          simpa only [CellDelta,recordAccess] using (write_delta guarded write)
        | loadLane dst buf offset check =>
          simp only [perform,performStmt] at hp
          obtain ⟨tuple,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
          rcases tuple with ⟨b,addr,ok⟩
          cases ok <;> try cases hp
          simp only [Bool.not_true,Bool.false_eq_true,ite_false] at hp
          obtain ⟨s,write,hp⟩ := (Statements.bind_ok _ _ _).mp hp
          cases hp
          simpa only [CellDelta,recordAccess] using (write_delta guarded write)
        | skip | seq _ _ | guard _ _ _ | fact _ | invariant _ | checkAccess _ _ _ _ _
        | store _ _ _ _ _ | storeLane _ _ _ _ | ite _ _ _ _ | «while» _ _ _ _
        | breakLoop | continueLoop =>
          all_goals simp only [perform,performStmt,bind,Except.bind,pure,Except.pure] at hp
          all_goals repeat' (first | split at hp | simp only [bind,Except.bind,pure,Except.pure,
            Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at hp)
          all_goals try contradiction
          all_goals cases hp <;> exact .refl _ _
      | branch _ _ _ | loopHead _ _ _ _ _ | loopTest _ _ _ _ _ | loopBreak _ | loopNext _ _ _ _ _ =>
        all_goals simp only [perform,bind,Except.bind,pure,Except.pure] at hp
        all_goals repeat' (first | split at hp | simp only [bind,Except.bind,pure,Except.pure,
          Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at hp)
        all_goals try contradiction
        all_goals cases hp <;> exact .refl _ _

#print axioms prepareCall_cells
#print axioms ordinary_cells
end S4Shape.V2.ScanMemory
