import S4Shape.V2.ScanJoint.SitesRestored

-- @ref LLP 0002.003#118-s4-the-route — restore typed scalar results and preserve the caller's own reads independently on each side of a heterogeneous call.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

theorem setup_outside (setup : CallSetup p fn caller base)
    (live : LiveFrame callerFn caller) (rank : 1 < callRank callerFn.name) :
    Outside helperAllowed base.callers := by
  apply helper_outside
  intro saved member
  rw [setup.callers] at member
  rcases List.mem_cons.mp member with rfl | member
  · simpa only [live.function] using rank
  · exact Nat.lt_trans rank (live.callers saved member)

theorem setup_at_call (setup : CallSetup p fn caller base)
    (pending : caller.todo = .stmt (.call dst name args site) :: rest) :
    setup.destinations = dst ∧ setup.name = name ∧ setup.arguments = args ∧ setup.rest = rest := by
  have heads := List.cons.inj (setup.todo.symm.trans pending)
  have calls := Stmt.call.inj (Task.stmt.inj heads.1)
  exact ⟨calls.1,calls.2.1,calls.2.2.1,heads.2⟩

theorem scalar_return (setup : CallSetup p fn caller base)
    (scope : t.callers = base.callers) (results : t.frame.results = [ty])
    (destinations : setup.destinations = [dst]) (binding : caller.frame.binding dst = .ok bd)
    (declared : bd.decl.ty = ty) (typed : ty.accepts value = true) :
    ∃ resumed, returnValues t [value] = .ok (.next resumed) ∧
      resumed.frame = caller.frame ∧ resumed.todo = setup.rest ∧ resumed.callers = caller.callers ∧
      resumed.state = t.state.setCell bd.cell value := by
  let resumed : Config := ⟨t.state.setCell bd.cell value,caller.frame,setup.rest,caller.callers⟩
  refine ⟨resumed,?_,rfl,rfl,rfl,rfl⟩
  simp [returnValues,results,scope,setup.callers,destinations,assignValues,Frame.write,binding,declared,
    typed,Pure.pure,Except.pure,Bind.bind,Except.bind,resumed]

theorem pair_return (setup : CallSetup p fn caller base)
    (scope : t.callers = base.callers) (results : t.frame.results = [ty0,ty1])
    (destinations : setup.destinations = [dst0,dst1])
    (binding0 : caller.frame.binding dst0 = .ok bd0) (binding1 : caller.frame.binding dst1 = .ok bd1)
    (declared0 : bd0.decl.ty = ty0) (declared1 : bd1.decl.ty = ty1)
    (typed0 : ty0.accepts value0 = true) (typed1 : ty1.accepts value1 = true) :
    ∃ resumed, returnValues t [value0,value1] = .ok (.next resumed) ∧
      resumed.frame = caller.frame ∧ resumed.todo = setup.rest ∧ resumed.callers = caller.callers ∧
      resumed.state = (t.state.setCell bd0.cell value0).setCell bd1.cell value1 := by
  let resumed : Config := ⟨(t.state.setCell bd0.cell value0).setCell bd1.cell value1,
    caller.frame,setup.rest,caller.callers⟩
  refine ⟨resumed,?_,rfl,rfl,rfl,rfl⟩
  simp [returnValues,results,scope,setup.callers,destinations,assignValues,Frame.write,
    binding0,binding1,declared0,declared1,typed0,typed1,Pure.pure,Except.pure,Bind.bind,Except.bind,resumed]

theorem no_inout_call_reads {writes : Addr → Prop} (setup : CallSetup p fn caller base)
    (storage : CallStorage setup) (distinct : Hoare.CellDistinct caller.frame)
    (lookup : p.function setup.name = .ok fn) (noInouts : inoutNames fn = [])
    (effect : Effect fn base t writes mutable)
    (returned : returnValues t values = .ok (.next resumed)) :
    ∀ name, name ∉ setup.destinations → resumed.frame.read resumed.state name = caller.frame.read caller.state name := by
  intro name unassigned
  obtain ⟨saved,older,stack,_,_,assigned,frame,todo,callers⟩ := Frames.returnValues_next _ _ _ returned
  have same := List.cons.inj (stack.symm.trans (effect.2.1.trans setup.callers))
  obtain ⟨rfl,rfl⟩ := same
  rw [frame]
  cases binding : caller.frame.binding name with
  | error message => simp [Frame.read,binding,Bind.bind,Except.bind]
  | ok b =>
    have bound := storage.bounds b (binding_member binding)
    have before : t.state.cells b.cell = base.state.cells b.cell := by
      apply effect.2.2.2.2.2.2.1 b.cell (Nat.lt_of_lt_of_le bound setup.nextCell_mono)
      intro e member same
      have fresh := setup.no_inout_fresh lookup noInouts e member
      omega
    have after_ : resumed.state.cells b.cell = t.state.cells b.cell := by
      apply Frames.assignValues_cells_outside caller.frame t.state resumed.state setup.destinations values assigned
      intro e member destination sameCell
      have equal := cell_injective distinct (binding_member binding) member sameCell
      have named : e.decl.name = name := (congrArg (fun b : Binding => b.decl.name) equal).symm.trans (binding_name binding)
      exact unassigned (named ▸ destination)
    simp only [Frame.read,binding,Bind.bind,Except.bind]
    rw [after_,before,storage.oldCells b.cell bound]

theorem storage_of_live (setup : CallSetup p fn caller base) (live : LiveFrame callerFn caller)
    (bindings : ∀ b ∈ caller.frame.bindings, caller.frame.binding b.decl.name = .ok b) : CallStorage setup :=
  callStorage_of_prepared setup (binding_names_nodup live.distinct bindings) live.distinct
    (fun b member => (live.bounds b member).1)

#print axioms scalar_return
#print axioms no_inout_call_reads
end S4Shape.V2.ScanJoint.Sites
