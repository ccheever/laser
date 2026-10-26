import S4Shape.V2.RootMemory.ReadOnlyControl
import Validator.Lower.FragmentV1.Simulation.Frames.Owners

-- @ref LLP 0002.003#118-s4-the-route — literal read-only names cannot reach a writable callee alias or return destination.
namespace S4Shape.V2.RootMemory.ReadOnlyCells
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open ReadOnlyControl
set_option maxHeartbeats 2000000
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

def Aliases (name : Name) (cell : Nat) (frame : Frame) : Prop :=
  ∀ b ∈ frame.bindings, b.cell = cell → b.decl.name = name

def Invariant (name : Name) (cell : Nat) (c : Config) : Prop :=
  Aliases name cell c.frame ∧ TodoSafe name c.todo ∧
  ∀ caller ∈ c.callers,
    Aliases name cell caller.frame ∧ TodoSafe name caller.rest ∧ name ∉ caller.destinations

def BodiesSafe (name : Name) (p : Program) : Prop :=
  ∀ callee fn, p.function callee = .ok fn → stmtSafe name fn.body = true

private theorem argument (h : prepareArg caller before param arg = .ok after)
    (aliases : Aliases name cell caller) (safe : argSafe name arg = true)
    (calleeHidden : CellProtection.NoCell cell before.callee) :
    CellProtection.NoCell cell after.callee ∧ after.state.cells cell = before.state.cells cell := by
  cases Frames.argumentTransfer caller before after param arg h with
  | value dst expr value state unsupplied evaluated written =>
    obtain ⟨b,_,member,_,_,state⟩ := Frames.write_effect before.callee before.state state dst value written
    refine ⟨calleeHidden,?_⟩
    rw [state]
    exact ite_eq_right (Ne.symm (calleeHidden b member))
  | buffer => exact ⟨calleeHidden,rfl⟩
  | inout dsts actuals targets sources first source target arity head unreserved unshared unsupplied typed =>
    refine ⟨?_,rfl⟩
    intro binding member
    obtain ⟨original,originalMember,rfl⟩ := List.mem_map.mp member
    cases selected : (targets.zip sources).find? (fun pair => pair.1.decl.name == original.decl.name) with
    | none => simpa only [selected] using calleeHidden original originalMember
    | some pair =>
      rcases pair with ⟨destination,owner⟩
      have pairMember := List.mem_of_find?_eq_some selected
      have member := (List.of_mem_zip pairMember).2
      have callerMember := Frames.rootBindings_member caller actuals sources source owner member
      have actual := Frames.rootBindings_names caller actuals sources source owner member
      have absent : name ∉ actuals := by simpa [argSafe] using safe
      have different : owner.cell ≠ cell := by
        intro same
        exact absent ((aliases owner callerMember same) ▸ actual)
      simpa only [selected] using different

private theorem arguments (h : prepareArgs caller before params args = .ok after)
    (aliases : Aliases name cell caller) (safe : args.all (argSafe name) = true)
    (calleeHidden : CellProtection.NoCell cell before.callee) :
    CellProtection.NoCell cell after.callee ∧ after.state.cells cell = before.state.cells cell := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases h; exact ⟨calleeHidden,rfl⟩
    | cons _ _ => simp [prepareArgs] at h
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at h
    | cons arg args =>
      obtain ⟨head,tail⟩ := Bool.and_eq_true_iff.mp safe
      cases first : prepareArg caller before param arg with
      | error message => simp [prepareArgs,first,Bind.bind,Except.bind] at h
      | ok middle =>
        have last : prepareArgs caller middle params args = .ok after := by
          simpa [prepareArgs,first,Bind.bind,Except.bind] using h
        have front := argument first aliases head calleeHidden
        have rest := ih last tail front.1
        exact ⟨rest.1,rest.2.trans front.2⟩

private theorem call (bodies : BodiesSafe name p) (h : prepareCall p c dst callee args = .ok t)
    (old : cell < c.state.nextCell) (aliases : Aliases name cell c.frame)
    (todo : TodoSafe name c.todo)
    (callers : ∀ caller ∈ c.callers,
      Aliases name cell caller.frame ∧ TodoSafe name caller.rest ∧ name ∉ caller.destinations)
    (destinations : name ∉ dst) (safeArgs : args.all (argSafe name) = true) :
    Invariant name cell t ∧ t.state.cells cell = c.state.cells cell := by
  obtain ⟨fn,frame,state,prepared,lookup,allocated,args,rfl⟩ := Frames.prepareCall_effect p c t dst callee args h
  have fresh : CellProtection.NoCell cell frame := by
    intro b member
    have lower := (Frames.allocateFrame_cell_bounds fn c.state state frame allocated b member).1
    omega
  have preparedHidden := arguments args aliases safeArgs fresh
  obtain ⟨_,_,_,state⟩ := Frames.allocateFrame_effect fn c.state frame state allocated
  refine ⟨⟨?_,?_,?_⟩,preparedHidden.2.trans (by rw [state])⟩
  · intro b member same
    exact False.elim (preparedHidden.1 b member same)
  · intro task member
    have same : task = .stmt fn.body := List.mem_singleton.mp member
    subst task
    exact bodies callee fn lookup
  · intro caller member
    rcases List.mem_cons.mp member with rfl | older
    · exact ⟨aliases,todo,destinations⟩
    · exact callers caller older

private theorem returning (h : returnValues c values = .ok (.next t)) (inv : Invariant name cell c) :
    Invariant name cell t ∧ t.state.cells cell = c.state.cells cell := by
  obtain ⟨caller,older,stack,_,_,assigned,frame,rest,callers⟩ := Frames.returnValues_next c t values h
  have saved := inv.2.2 caller (by simp [stack])
  refine ⟨⟨by simpa only [frame] using saved.1,by simpa only [rest] using saved.2.1,?_⟩,?_⟩
  · intro old member
    exact inv.2.2 old (by simp [stack,callers] at member ⊢; exact Or.inr member)
  · apply Frames.assignValues_cells_outside caller.frame c.state t.state caller.destinations values assigned cell
    intro b member destination same
    exact saved.2.2 ((saved.1 b member same.symm) ▸ destination)

private theorem written (aliases : Aliases name cell frame) (different : dst ≠ name)
    (h : frame.write s dst value = .ok t) : t.cells cell = s.cells cell := by
  obtain ⟨b,_,member,decl,_,state⟩ := Frames.write_effect frame s t dst value h
  have unequal : cell ≠ b.cell := by
    intro same
    exact different (decl.symm.trans (aliases b member same.symm))
  rw [state]
  exact ite_eq_right unequal

private theorem ordinary_value (aliases : Aliases name cell c.frame) (safe : TodoSafe name c.todo)
    (noTransfer : ¬ FrameTransfer c) (next : step p c = .next t) :
    t.state.cells cell = c.state.cells cell := by
  have ok : perform p c = .ok (.next t) := by
    unfold step at next
    cases h : perform p c <;> simp_all
  cases c with
  | mk state frame todo callers =>
    cases todo with
    | nil => exact False.elim (noTransfer trivial)
    | cons task rest =>
      have head := (todo_cons.mp safe).1
      cases task with
      | stmt stmt =>
        cases stmt with
        | assign dst expr =>
          obtain ⟨v,s,_,write,rfl⟩ := Statements.assign_source p ⟨state,frame,[],callers⟩ t rest dst expr next
          exact written aliases (by simpa [TaskSafe,stmtSafe] using head) write
        | load dst buf idx field check =>
          obtain ⟨b,fld,addr,s,_,write,rfl⟩ := Statements.load_source p ⟨state,frame,[],callers⟩ t rest dst buf idx field check next
          have preserved := written aliases (by simpa [TaskSafe,stmtSafe] using head) write
          exact preserved
        | call dst callee args site => exact False.elim (noTransfer trivial)
        | ret expressions => exact False.elim (noTransfer trivial)
        | loadLane dst buf offset check =>
          simp only [perform,performStmt] at ok
          obtain ⟨tuple,_,ok⟩ := (Statements.bind_ok _ _ _).mp ok
          rcases tuple with ⟨b,addr,allowed⟩
          cases allowed with
          | false => cases ok
          | true =>
            simp only [Bool.not_true,Bool.false_eq_true,ite_false] at ok
            obtain ⟨s,write,ok⟩ := (Statements.bind_ok _ _ _).mp ok
            have equal := (Transition.next.inj (Except.ok.inj ok)).symm
            subst t
            have preserved := written aliases (by simpa [TaskSafe,stmtSafe] using head) write
            exact preserved
        | _ =>
          all_goals simp only [perform,performStmt,bind,Except.bind,pure,Except.pure] at ok
          all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
            Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
          all_goals try contradiction
          all_goals cases ok <;> rfl
      | _ =>
        all_goals simp only [perform,bind,Except.bind,pure,Except.pure] at ok
        all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
          Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
        all_goals try contradiction
        all_goals cases ok <;> rfl

theorem step (bodies : BodiesSafe name p) (next : Showcase.FragmentV1.step p c = .next t)
    (old : cell < c.state.nextCell) (inv : Invariant name cell c) :
    Invariant name cell t ∧ t.state.cells cell = c.state.cells cell := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst callee args site rest todo prepared =>
      have source := inv.2.1
      rw [todo] at source
      obtain ⟨head,tail⟩ := todo_cons.mp source
      have safe : name ∉ dst ∧ args.all (argSafe name) = true := by
        simpa [TaskSafe,stmtSafe] using head
      exact call (c := {c with todo := rest}) bodies prepared old inv.1 tail inv.2.2 safe.1 safe.2
    | returned es vs rest todo evaluated returned =>
      exact returning (c := {c with todo := rest}) returned ⟨inv.1,fun _ h => inv.2.1 _ (todo ▸ List.mem_cons_of_mem _ h),inv.2.2⟩
    | implicit todo void returned => exact returning returned inv
  · obtain ⟨frame,callers,_⟩ := Statements.preserves_frame transfer next
    exact ⟨⟨by simpa only [frame] using inv.1,ordinary_todo inv.2.1 transfer next,
      by simpa only [callers] using inv.2.2⟩,ordinary_value inv.1 inv.2.1 transfer next⟩

theorem steps (bodies : BodiesSafe name p) (path : Steps p count c t)
    (old : cell < c.state.nextCell) (inv : Invariant name cell c) : t.state.cells cell = c.state.cells cell := by
  induction path with
  | refl _ => rfl
  | cons next _ ih =>
    have front := step bodies next old inv
    exact (ih (Nat.lt_of_lt_of_le old (ScanMemory.step_nextCell next)) front.1).trans front.2

#print axioms step
#print axioms steps
end S4Shape.V2.RootMemory.ReadOnlyCells
