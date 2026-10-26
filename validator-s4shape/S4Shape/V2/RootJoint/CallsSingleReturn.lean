import S4Shape.V2.RootJoint.CallsScalarReturn

-- @ref LLP 0002.003#118-s4-the-route — check a single actual helper result assignment independently of whether its other arguments were borrowed.
namespace S4Shape.V2.RootJoint.CallsReadTransport
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem single_return (setup : CallSetup p fn caller base) (ready : FrameReady fn base)
    (one : fn.results = [ty]) (destination : setup.destinations = [dst])
    (binding : caller.frame.binding dst = .ok b) (typed : b.decl.ty = ty)
    (accepted : ty.accepts value = true) (distinct : CellDistinct caller.frame)
    (frame : stopped.frame = base.frame) (callers : stopped.callers = base.callers) :
    ∃ resumed, returnValues stopped [value] = .ok (.next resumed) ∧
      resumed.frame = caller.frame ∧ resumed.todo = setup.rest ∧ resumed.callers = caller.callers ∧
      resumed.frame.read resumed.state dst = .ok value ∧
      (∀ name, name ≠ dst → resumed.frame.read resumed.state name = caller.frame.read stopped.state name) := by
  let resumed : Config := ⟨stopped.state.setCell b.cell value,caller.frame,setup.rest,caller.callers⟩
  have write : caller.frame.write stopped.state dst value = .ok (stopped.state.setCell b.cell value) := by
    simp only [Frame.write,binding,typed,accepted,Bind.bind,Except.bind,ite_true,Pure.pure,Except.pure]
  have assigned : assignValues caller.frame stopped.state [dst] [value] = .ok (stopped.state.setCell b.cell value) := by
    simp only [assignValues,write,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have results : stopped.frame.results = [ty] := frame ▸ ready.2.1.trans one
  have arity : [value].length = stopped.frame.results.length := by rw [results]; rfl
  have types : (stopped.frame.results.zip [value]).all (fun (ty,v) => ty.accepts v) = true := by
    simp only [results,List.zip_cons_cons,List.zip_nil_left,List.all_cons,List.all_nil,accepted,Bool.and_self]
  have ret := return_frame stopped.frame (⟨caller.frame,setup.rest,[dst]⟩ : Caller) caller.callers
    stopped.state (stopped.state.setCell b.cell value) stopped.todo [value] arity types assigned
  have configEq : stopped = {stopped with callers := ⟨caller.frame,setup.rest,[dst]⟩ :: caller.callers} := by
    have scope := callers.trans setup.callers
    rw [destination] at scope
    cases stopped; simpa only [Config.mk.injEq,and_self,true_and] using scope
  have returned : returnValues stopped [value] = .ok (.next resumed) := by rw [configEq]; exact ret
  exact ⟨resumed,returned,rfl,rfl,rfl,read_setCell_same binding,
    fun name other => read_setCell_other distinct binding other⟩

#print axioms single_return
end S4Shape.V2.RootJoint.CallsReadTransport
