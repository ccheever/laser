import S4Shape.V2.RootJoint.CallsReadEntry
import S4Shape.Callee.PrepEffects

-- @ref LLP 0002.003#118-s4-the-route — return a read-only scalar helper directly into its actual parent without a total map of dead parent cells.
namespace S4Shape.V2.RootJoint.CallsReadTransport
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem CallSetup.lookup_ready (setup : CallSetup p fn caller base) (ready : FrameReady fn base)
    (known : p.function fn.name = .ok fn) : p.function setup.name = .ok fn := by
  obtain ⟨actual,frame,state,prepared,lookup,allocated,args,final⟩ := Frames.prepareCall_effect p
    {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
    setup.destinations setup.name setup.arguments setup.prepared
  have returnedName : base.frame.function = actual.name := by
    have field := congrArg (fun c : Config => c.frame.function) final
    exact field.trans ((Frames.prepareArgs_preserves caller.frame _ prepared actual.params setup.arguments args).2.2.2.2.1.trans
      (Frames.allocateFrame_effect actual caller.state frame state allocated).1)
  have name : actual.name = fn.name := returnedName.symm.trans ready.1
  have requested : setup.name = fn.name := (Frames.function_lookup p setup.name actual lookup).2.symm.trans name
  have equal : actual = fn := Except.ok.inj ((requested ▸ lookup).symm.trans known)
  simpa only [equal] using lookup

 theorem live_scalar_bindings (live : LiveFrame fn c)
    (names : distinct (fn.locals.map Local.name) = true)
    (formals : ∀ name ∈ fn.params.flatMap paramNames, name ∈ fn.locals.map Local.name) :
    (∀ b ∈ c.frame.bindings, c.frame.binding b.decl.name = .ok b) ∧
      (∀ name ∈ fn.params.flatMap paramNames, ∃ b, c.frame.binding name = .ok b) := by
  have unique : (c.frame.bindings.map (·.decl.name)).Nodup := by
    have eq := congrArg (List.map Local.name) live.shape
    simp only [List.map_map,Function.comp_def] at eq
    rw [eq]
    exact Hoare.distinct_nodup names
  have bindings := bindings_of_names_nodup unique
  refine ⟨bindings,?_⟩
  intro name member
  obtain ⟨decl,present,named⟩ := List.mem_map.mp (formals name member)
  rw [←live.shape] at present
  obtain ⟨b,present,eq⟩ := List.mem_map.mp present
  exact ⟨b,by rw [←named,←eq]; exact bindings b present⟩

 theorem scalar_return (setup : CallSetup p fn caller base) (ready : FrameReady fn base)
    (lookup : p.function setup.name = .ok fn) (noInouts : inoutNames fn = [])
    (one : fn.results = [ty]) (destination : setup.destinations = [dst])
    (binding : caller.frame.binding dst = .ok b) (typed : b.decl.ty = ty)
    (accepted : ty.accepts value = true) (live : LiveFrame callerFn caller)
    (bindings : ∀ e ∈ caller.frame.bindings, caller.frame.binding e.decl.name = .ok e)
    (formalBindings : ∀ name ∈ callerFn.params.flatMap paramNames, ∃ b, caller.frame.binding name = .ok b)
    (formals : ∀ name ∈ callerFn.params.flatMap paramNames, name ≠ dst)
    (effect : Effect fn base stopped (fun _ => False) []) :
    ∃ resumed, returnValues stopped [value] = .ok (.next resumed) ∧
      Effect callerFn caller resumed (fun _ => False) [] ∧
      resumed.frame.read resumed.state dst = .ok value ∧
      (∀ name, name ≠ dst → resumed.frame.read resumed.state name = caller.frame.read caller.state name) := by
  let resumed : Config := ⟨stopped.state.setCell b.cell value,caller.frame,setup.rest,caller.callers⟩
  have write : caller.frame.write stopped.state dst value = .ok (stopped.state.setCell b.cell value) := by
    simp only [Frame.write,binding,typed,accepted,Bind.bind,Except.bind,ite_true,Pure.pure,Except.pure]
  have assigned : assignValues caller.frame stopped.state [dst] [value] = .ok (stopped.state.setCell b.cell value) := by
    simp only [assignValues,write,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have results : stopped.frame.results = [ty] := effect.1 ▸ ready.2.1.trans one
  have returned : returnValues stopped [value] = .ok (.next resumed) := by
    have arity : [value].length = stopped.frame.results.length := by rw [results]; rfl
    have types : (stopped.frame.results.zip [value]).all (fun (ty,v) => ty.accepts v) = true := by
      simp only [results,List.zip_cons_cons,List.zip_nil_left,List.all_cons,List.all_nil,accepted,Bool.and_self]
    have ret := return_frame stopped.frame (⟨caller.frame,setup.rest,[dst]⟩ : Caller) caller.callers
      stopped.state (stopped.state.setCell b.cell value) stopped.todo [value] arity types assigned
    have configEq : stopped = {stopped with callers := ⟨caller.frame,setup.rest,[dst]⟩ :: caller.callers} := by
      have scope := effect.2.1.trans setup.callers
      rw [destination] at scope
      cases stopped; simpa only [Config.mk.injEq,and_self,true_and] using scope
    rw [configEq]
    exact ret
  have storage := callStorage_of_prepared setup (binding_names_nodup live.distinct (by
    exact bindings)) live.distinct (fun e member => (live.bounds e member).1)
  have policy : ReadonlyPolicy setup callerFn [] [] := readonlyPolicy_no_inouts setup
    (by intro actual selected; have eq := Except.ok.inj (selected.symm.trans lookup); subst actual; exact noInouts)
    storage.bounds formalBindings
    (by intro name member _; rw [destination]; simpa using formals name member)
  have parentEffect : Effect callerFn caller resumed (fun _ => False) [] := call_effect_of_storage setup storage live.distinct policy (fun _ h => h.elim) effect returned
  have cells : ∀ cell, cell < caller.state.nextCell → cell ≠ b.cell →
      resumed.state.cells cell = caller.state.cells cell := by
    intro cell bound other
    have outside : ∀ e ∈ base.frame.bindings, e.cell ≠ cell := by
      intro e member same
      have fresh := setup.no_inout_fresh lookup noInouts e member
      omega
    have old := effect.2.2.2.2.2.2.1 cell (Nat.lt_of_lt_of_le bound setup.nextCell_mono) outside
    change (stopped.state.setCell b.cell value).cells cell = _
    simp only [State.setCell,ite_eq_right other]
    exact old.trans (storage.oldCells cell bound)
  exact ⟨resumed,returned,parentEffect,read_setCell_same binding,
    fun name other => read_preserved_except live.distinct storage.bounds binding rfl cells other⟩

#print axioms scalar_return
end S4Shape.V2.RootJoint.CallsReadTransport
