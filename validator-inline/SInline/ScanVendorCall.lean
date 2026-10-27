import SInline.ScanVendorDetached
import SInline.ScanDetachedSource
import SInline.ScanScalarSync
import SInline.ScanTaskPair
import SInline.RootScalarResources
import S4Shape.V2.ScanJoint.SitesEndpointExecution

-- @ref LLP 0002.003#118-s4-the-route — use the established vendor helper refinement and source endpoint guarantee, then restore the real inline scalar destination.
namespace SInline.ScanVendorCall
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee Lower.FragmentV1.Simulation
open S4Shape.V2 ScanJoint ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
private abbrev h : EndpointHelper := .vendor
theorem invoke (o : ScanProgress.Origin) (entry : Config) (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan d)
    (sync : ScanProgress.Sync o c (PrivateProjection.config shapeScan.locals.length entry.state d) current cursor)
    (cumulative : Effect inlineScan entry d (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (arguments : Inputs c [((Scan.endpointSite h).firstArgument,u64 cursor),((Scan.endpointSite h).lastArgument,u64 o.finish)])
    (pending : c.todo = .stmt (Scan.endpointStatement h) :: restF)
    (pendingV : d.todo = .stmt (.call [(Scan.endpointSite h).destination] h.fn.name
      [.buffer "b",.value (.local "i@1393"),.value (.local "end@1289")] (Scan.endpointSite h).site) :: restV) :
    ∃ f v, ScanRelation.PairedPath o c d f v ∧
      LiveFrame inlineScan v ∧ Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      ∃ result, ScanProgress.Sync o f (PrivateProjection.config shapeScan.locals.length entry.state v) current cursor ∧
      Inputs f [((Scan.endpointSite h).destination,u64 result)] ∧ Inputs v [((Scan.endpointSite h).destination,u64 result)] ∧
      EndpointGuarantee h o.af c.state.mem cursor o.finish result ∧ f.todo = restF ∧ v.todo = restV ∧
      (∀ name, name ≠ (Scan.endpointSite h).destination → f.frame.read f.state name = c.frame.read c.state name) ∧
      (∀ name, name ≠ (Scan.endpointSite h).destination → v.frame.read v.state name = d.frame.read d.state name) := by
  obtain ⟨call⟩ := ScanVendorDetached.call o entry live sync arguments pending pendingV
  have callV := setup_at_call call.variantSetup pendingV
  have body : FlowTasks endpointAllowed [.stmt LaserFragment.fn_949.body] := by unfold FlowTasks; decide +kernel
  obtain ⟨runs⟩ := call.restore_source originFrame live cumulative Helpers.vendor_refines (by rw [callV.2.1]; rfl) rfl
    frozen_endpoint_bodies body (endpoint_outside call.frozenSetup sync.frozenLive (by decide)) rfl
  have pre : endpointPre h o.af call.frozenBase := by
    have raw := call.entry.pre
    rw [call.inputF,call.frozen] at raw
    obtain ⟨begin,finish,_,source,lower,upper,inputs⟩ := raw
    all_goals exact ⟨begin,finish,⟨rfl,call.frozenReady⟩,source,lower,upper,inputs⟩
  obtain ⟨result,shape,resultBound⟩ := endpoint_result_shape h pre runs.frozenRun
  have callF := setup_at_call call.frozenSetup pending
  have callV := setup_at_call call.variantSetup pendingV
  have destinationV := callV.1
  have nameV := callV.2.1
  have lookupF : lexerS3.function call.frozenSetup.name = .ok h.fn := by rw [callF.2.1]; exact endpoint_lookup h
  have lookupV : inlineProgram.function call.variantSetup.name = .ok (endpointVariant h) := by
    rw [nameV]; rfl
  obtain ⟨bdF,bindingF,typeF⟩ := binding_of_decl sync.frozenLive.shape
    (show LaserFragment.fn_934.locals.find? (·.name == (Scan.endpointSite h).destination) =
      some ⟨(Scan.endpointSite h).destination,.int .w64 .unsigned .size,(Scan.endpointSite h).destination⟩ from by rfl)
  obtain ⟨bdV,bindingV,typeV⟩ := binding_of_decl live.shape
    (show inlineScan.locals.find? (·.name == (Scan.endpointSite h).destination) =
      some ⟨(Scan.endpointSite h).destination,.int .w64 .unsigned .size,(Scan.endpointSite h).destination⟩ from by rfl)
  obtain ⟨f,returnedF,frameF,todoF,callersF,stateF⟩ := scalar_return call.frozenSetup runs.frozenEffect.2.1
    (by rw [runs.frozenEffect.1,call.frozenReady.2.1]; exact endpoint_results h)
    callF.1 bindingF (congrArg Local.ty typeF) (show (Ty.int .w64 .unsigned .size).accepts (u64 result) = true from rfl)
  obtain ⟨v,returnedV,frameV,todoV,callersV,stateV⟩ := scalar_return call.variantSetup runs.variantEffect.2.1
    (by rw [runs.variantEffect.1,call.variantReady.2.1]; rfl)
    destinationV bindingV (congrArg Local.ty typeV) (show (Ty.int .w64 .unsigned .size).accepts (u64 result) = true from rfl)
  have storageF := storage_of_live call.frozenSetup sync.frozenLive (by rw [sync.frozenFrame]; exact o.entries.frozenBindings)
  obtain ⟨bindingsV,formalsV⟩ := S4Shape.V2.RootJoint.CallsReadTransport.live_scalar_bindings live
    (by decide +kernel : distinct (inlineScan.locals.map Local.name) = true)
    (by decide +kernel : ∀ name ∈ inlineScan.params.flatMap paramNames, name ∈ inlineScan.locals.map Local.name)
  have storageV := storage_of_live call.variantSetup live bindingsV
  have policyF : ReadonlyPolicy call.frozenSetup LaserFragment.fn_934 [] [] := by
    apply readonlyPolicy_no_inouts call.frozenSetup
      (by intro actual lookup; rw [lookupF] at lookup; cases lookup; rfl)
      (fun bd member => (sync.frozenLive.bounds bd member).1)
      (by rw [sync.frozenFrame]; exact frameReady_formal_bindings o.entries.frozenReady)
    intro name member _
    rw [callF.1]
    simp [Scan.endpointSite,LaserFragment.fn_934,paramNames] at member ⊢ <;>
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  have policyV : ReadonlyPolicy call.variantSetup inlineScan [] [] := by
    apply readonlyPolicy_no_inouts call.variantSetup
      (by intro actual lookup; rw [lookupV] at lookup; cases lookup; rfl)
      (fun bd member => (live.bounds bd member).1)
      formalsV
    intro name member _
    rw [scan_params,ScanProgress.params_eq] at member
    rw [destinationV]
    simp [Scan.endpointSite,LaserFragment.fn_934,paramNames] at member ⊢ <;>
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  have effectF := call_effect_of_storage call.frozenSetup storageF sync.frozenLive.distinct policyF
    (show ∀ addr, False → False from fun _ h => h.elim) runs.frozenEffect returnedF
  have effectV := call_effect_of_storage call.variantSetup storageV live.distinct policyV
    (show ∀ addr, False → False from fun _ h => h.elim) runs.variantEffect returnedV
  have readsF := no_inout_call_reads call.frozenSetup storageF sync.frozenLive.distinct lookupF
    (by rfl) runs.frozenEffect returnedF
  have readsV := no_inout_call_reads call.variantSetup storageV live.distinct lookupV
    (by rfl) runs.variantEffect returnedV
  rw [callF.1] at readsF
  rw [destinationV] at readsV
  let parent := {c with todo := call.frozenSetup.rest}
  obtain ⟨canonical,next,checked,_,inv,_,resultRead,guarantee,_⟩ := Scan.endpoint_preserves_scan o.af (helper_summaries o.af)
    parent o.initial current o.start o.finish cursor o.available h cursor o.finish (Split.live_todo sync.frozenLive _)
    sync.frozenInv arguments sync.cursor_bound sync.finish_bound
  have start : {parent with todo := .stmt (Scan.endpointStatement h) :: parent.todo} = c := by
    have todo := pending
    rw [←callF.2.2.2] at todo
    exact Split.restore_todo todo
  have canonicalPath := checked.segment.path
  rw [start] at canonicalPath
  have canonicalTodo : canonical.todo = call.frozenSetup.rest := by cases checked.segment <;> assumption
  have canonicalCallers : canonical.callers = c.callers := by cases checked.segment <;> assumption
  have chosenPath := call_steps call.frozenSetup (shape ▸ runs.frozenRun) returnedF
  have same := paths_same_continuation chosenPath canonicalPath (todoF.trans canonicalTodo.symm)
    (callersF.trans canonicalCallers.symm)
  have actualRead : f.frame.read f.state (Scan.endpointSite h).destination = .ok (u64 result) := by
    rw [frameF,stateF]; exact read_setCell_same bindingF
  have canonicalRead : f.frame.read f.state (Scan.endpointSite h).destination = .ok (u64 next) := same ▸ resultRead
  have maxInput : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
  have resultEq : result = next := u64_injective_bounded (by omega)
    (by have := guarantee.2.1; have := sync.finish_bound; omega)
    (Except.ok.inj (actualRead.symm.trans canonicalRead))
  have pathF := call_path call.frozenSetup (shape ▸ runs.frozenRun) runs.frozenSafe runs.frozenImmutable returnedF
  have pathV := call_path call.variantSetup (shape ▸ runs.variantRun) runs.variantSafe runs.variantImmutable returnedV
  have resumed := ScanScalarSync.after_call o entry originFrame entryLive live sync cumulative effectF effectV pathF.immutable (return_publicEqual runs.memory returnedF returnedV)
    (same ▸ inv)
    (inputs_after_call sync.endRead frameF readsF (by intro nv member; rcases List.mem_singleton.mp member with rfl; simp [Scan.endpointSite]))
    (inputs_after_call (fun nv member => ProjectionObservations.reads _ _ _ _ live.distinct _ _ (sync.cursorRead nv member)) frameV readsV (by intro nv member; rcases List.mem_singleton.mp member with rfl; simp [Scan.endpointSite]))
  refine ⟨f,v,ScanTaskPair.read pathF pathV effectF effectV,Split.live_after live effectV,
    cumulative.trans ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp)),
    result,resumed,?_,?_,?_,todoF.trans callF.2.2.2,todoV.trans callV.2.2.2,?_,?_⟩
  · intro nv member; rcases List.mem_singleton.mp member with rfl
    exact actualRead
  · intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,stateV]; exact read_setCell_same bindingV
  · rw [resultEq]; exact guarantee
  · intro name different; exact readsF name (by simpa using different)
  · intro name different; exact readsV name (by simpa using different)

#print axioms invoke
end SInline.ScanVendorCall
