import SInline.ScanNumberDetached
import SInline.RootScalarResources
import S4Shape.V2.ScanJoint.SitesNumberInvocation

-- @ref LLP 0002.003#118-s4-the-route — execute the already proved number helper and restore its real inline result assignment, caller reads and continuation.
namespace SInline.ScanNumberCall
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee Lower.FragmentV1.Simulation
open S4Shape.V2
open ScanJoint
open ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Data {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry}
    {q : ScanDecimalEntry.Point o entry b} {np : ScanDecimalPoint.Point o entry b q}
    (cp : ScanDecimalCallPoint.Point np) (f v : Config) (result : Bool) : Prop where
  invariant : ScanInvariant o.af f o.initial b.logical.current o.start o.finish np.next o.available
  frozenEffect : Effect LaserFragment.fn_934 q.frozen f (fun _ => False)
  actualEffect : Effect inlineScan q.actual v (fun _ => False)
  frozenKnown : Inputs f (ScanDecimal.tokenEnv b.logical.cursor np.next o.finish o.initial.base)
  actualKnown : Inputs v (ScanDecimal.tokenEnv b.logical.cursor np.next o.finish o.initial.base)
  frozenResult : Inputs f [("$callResult206",.bool result)]
  actualResult : Inputs v [("$callResult206",.bool result)]
  frozenTodo : f.todo = Decimal.callRest false o b.logical
  actualTodo : v.todo = ScanDecimalCallPoint.targetRest o entry b

theorem invoke (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanDecimalEntry.Point o entry b) (np : ScanDecimalPoint.Point o entry b q) (cp : ScanDecimalCallPoint.Point np) :
    ∃ f v result, ScanRelation.PairedPath o cp.frozen cp.actual f v ∧ Data cp f v result := by
  obtain ⟨call⟩ := ScanNumberDetached.call o entry b q np cp
  have body : FlowTasks helperAllowed [.stmt LaserFragment.fn_938.body] := by unfold FlowTasks; decide +kernel
  obtain ⟨runs⟩ := call.restore Helpers.number_refines frozen_helper_bodies ScanNumberDetached.helper_bodies_inline body body
    (setup_outside call.frozenSetup cp.frozenLive (by decide))
    (setup_outside call.variantSetup cp.actualLive (by decide)) rfl
  have pre : NumberPre o.af call.frozenBase := by
    have raw := call.entry.pre
    rw [call.inputF,call.frozen] at raw
    obtain ⟨begin,finish,_,source,pool,slice,inputs⟩ := raw
    exact ⟨begin,finish,⟨rfl,call.frozenReady⟩,source,pool,slice,inputs⟩
  obtain ⟨result,shape⟩ := number_result_shape pre runs.frozenRun
  have callF := setup_at_call call.frozenSetup cp.frozenTodo
  have callV := setup_at_call call.variantSetup cp.actualTodo
  have lookupF : lexerS3.function call.frozenSetup.name = .ok LaserFragment.fn_938 := by rw [callF.2.1]; rfl
  have lookupV : inlineProgram.function call.variantSetup.name = .ok LaserFragment.fn_938 := by rw [callV.2.1]; rfl
  obtain ⟨bdF,bindingF,typeF⟩ := binding_of_decl cp.frozenLive.shape
    (show LaserFragment.fn_934.locals.find? (·.name == "$callResult206") = some ⟨"$callResult206",.bool,"$callResult206"⟩ from rfl)
  obtain ⟨bdV,bindingV,typeV⟩ := binding_of_decl cp.actualLive.shape
    (show inlineScan.locals.find? (·.name == "$callResult206") = some ⟨"$callResult206",.bool,"$callResult206"⟩ from rfl)
  obtain ⟨f,returnedF,frameF,todoF,callersF,stateF⟩ := scalar_return call.frozenSetup runs.frozenEffect.2.1
    (by rw [runs.frozenEffect.1]; exact call.frozenReady.2.1) callF.1 bindingF (congrArg Local.ty typeF)
    (show Ty.bool.accepts (.bool result) = true from rfl)
  obtain ⟨v,returnedV,frameV,todoV,callersV,stateV⟩ := scalar_return call.variantSetup runs.variantEffect.2.1
    (by rw [runs.variantEffect.1]; exact call.variantReady.2.1) callV.1 bindingV (congrArg Local.ty typeV)
    (show Ty.bool.accepts (.bool result) = true from rfl)
  have bindingsF : ∀ bd ∈ cp.frozen.frame.bindings, cp.frozen.frame.binding bd.decl.name = .ok bd := by
    rw [cp.frozenEffect.1,q.sync.frozenFrame]; exact o.entries.frozenBindings
  obtain ⟨bindingsV,formalsV⟩ := S4Shape.V2.RootJoint.CallsReadTransport.live_scalar_bindings cp.actualLive
    (by decide +kernel : distinct (inlineScan.locals.map Local.name) = true)
    (by decide +kernel : ∀ name ∈ inlineScan.params.flatMap paramNames, name ∈ inlineScan.locals.map Local.name)
  have storageF := storage_of_live call.frozenSetup cp.frozenLive bindingsF
  have storageV := storage_of_live call.variantSetup cp.actualLive bindingsV
  have readsF := no_inout_call_reads call.frozenSetup storageF cp.frozenLive.distinct lookupF rfl runs.frozenEffect returnedF
  have readsV := no_inout_call_reads call.variantSetup storageV cp.actualLive.distinct lookupV rfl runs.variantEffect returnedV
  rw [callF.1] at readsF
  rw [callV.1] at readsV
  have policyF : ReadonlyPolicy call.frozenSetup LaserFragment.fn_934 [] [] := by
    apply readonlyPolicy_no_inouts call.frozenSetup
      (by intro actual lookup; rw [lookupF] at lookup; cases lookup; rfl)
      (fun bd member => (cp.frozenLive.bounds bd member).1)
      (by rw [cp.frozenEffect.1,q.sync.frozenFrame]; exact frameReady_formal_bindings o.entries.frozenReady)
    intro name member _
    rw [callF.1]
    simp only [List.mem_singleton]
    intro same
    subst name
    simp [LaserFragment.fn_934,paramNames] at member
  have policyV : ReadonlyPolicy call.variantSetup inlineScan [] [] := by
    apply readonlyPolicy_no_inouts call.variantSetup
      (by intro actual lookup; rw [lookupV] at lookup; cases lookup; rfl)
      (fun bd member => (cp.actualLive.bounds bd member).1)
      formalsV
    intro name member _
    rw [callV.1]
    simp only [List.mem_singleton]
    intro same
    subst name
    rw [scan_params,ScanProgress.params_eq] at member
    simp [LaserFragment.fn_934,paramNames] at member
  have effectF := call_effect_of_storage call.frozenSetup storageF cp.frozenLive.distinct policyF
    (show ∀ addr, False → False from fun _ h => h.elim) runs.frozenEffect returnedF
  have effectV := call_effect_of_storage call.variantSetup storageV cp.actualLive.distinct policyV
    (show ∀ addr, False → False from fun _ h => h.elim) runs.variantEffect returnedV
  have frozenRun : Segment lexerS3 LaserFragment.fn_938.body call.frozenBase .returned [.bool result] runs.frozenExit runs.frozenCount := shape ▸ runs.frozenRun
  have variantRun : Segment inlineProgram LaserFragment.fn_938.body call.variantBase .returned [.bool result] runs.variantExit runs.variantCount := shape ▸ runs.variantRun
  have pathF := call_path call.frozenSetup frozenRun runs.frozenSafe runs.frozenImmutable returnedF
  have pathV := call_path call.variantSetup variantRun runs.variantSafe runs.variantImmutable returnedV
  have knownF := inputs_after_call cp.frozenKnown frameF readsF (by
    intro nv member; simp only [ScanDecimal.tokenEnv,ScanDecimal.numberEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl) | rfl <;> simp)
  have knownV := inputs_after_call cp.actualKnown frameV readsV (by
    intro nv member; simp only [ScanDecimal.tokenEnv,ScanDecimal.numberEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl) | rfl <;> simp)
  have inv : ScanInvariant o.af f o.initial b.logical.current o.start o.finish np.next o.available := by
    obtain ⟨_,_,_,_,_,bound,_,_,_,_,_,_,_,inputs,⟨col,bad,lower,upper⟩,_⟩ := cp.invariant
    apply ScanDecimal.invariant_at cp.invariant frameF
      (funext fun addr => (effectF.2.2.2.2.1 addr (by simp)).1)
      (funext fun addr => (effectF.2.2.2.2.1 addr (by simp)).2) (Nat.le_refl _) bound
    · exact inputs_after_call inputs frameF readsF (by
        intro nv member; simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | rfl <;> simp)
    · exact inputs_after_call bad frameF readsF (by intro nv member; rcases List.mem_singleton.mp member with rfl; simp)
    · exact lower
    · exact upper
  refine ⟨f,v,result,⟨pathF,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩,inv,
    cp.frozenEffect.trans effectF,cp.actualEffect.trans effectV,knownF,knownV,?_,?_,todoF.trans callF.2.2.2,todoV.trans callV.2.2.2⟩
  · intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameF,stateF]
    exact Hoare.read_setCell_same bindingF
  · intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,stateV]
    exact Hoare.read_setCell_same bindingV

#print axioms invoke
end SInline.ScanNumberCall
