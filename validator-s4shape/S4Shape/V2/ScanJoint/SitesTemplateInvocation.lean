import S4Shape.V2.ScanJoint.SitesTemplateCoordinates

-- @ref LLP 0002.003#118-s4-the-route — close template's real paired call and resumed scan checkpoint using restored helper runs and S3's actual caller invariant.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee Lower.FragmentV1.Simulation
open ScanProgress (BodyPoint LoadedPoint)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

theorem template_invocation : Quoted.Template.Invocation := by
  intro o b r q tp
  obtain ⟨call,runs,tag,payload,shape,positive,prefixAfter,ws,traceF,traceV⟩ := template_run o b r q tp
  have callF := setup_at_call call.frozenSetup tp.frozenTodo
  have callV := setup_at_call call.variantSetup tp.variantTodo
  have lookupF : lexerS3.function call.frozenSetup.name = .ok LaserFragment.fn_947 := by rw [callF.2.1]; rfl
  have lookupV : shapeProgram.function call.variantSetup.name = .ok LaserFragment.fn_947 := by rw [callV.2.1]; rfl
  obtain ⟨bdF0,bindingF0,typeF0⟩ := binding_of_decl tp.sync.frozenLive.shape
    (show LaserFragment.fn_934.locals.find? (·.name == "$callResult261") = some ⟨"$callResult261",.bool,"$callResult261"⟩ from rfl)
  obtain ⟨bdF1,bindingF1,typeF1⟩ := binding_of_decl tp.sync.frozenLive.shape
    (show LaserFragment.fn_934.locals.find? (·.name == "$callResult262") = some ⟨"$callResult262",.int .w64 .unsigned .size,"$callResult262"⟩ from rfl)
  obtain ⟨bdV0,bindingV0,typeV0⟩ := binding_of_decl tp.sync.variantLive.shape
    (show shapeScan.locals.find? (·.name == "$callResult261") = some ⟨"$callResult261",.bool,"$callResult261"⟩ from rfl)
  obtain ⟨bdV1,bindingV1,typeV1⟩ := binding_of_decl tp.sync.variantLive.shape
    (show shapeScan.locals.find? (·.name == "$callResult262") = some ⟨"$callResult262",.int .w64 .unsigned .size,"$callResult262"⟩ from rfl)
  obtain ⟨f,returnedF,frameF,todoF,callersF,stateF⟩ := pair_return call.frozenSetup runs.frozenEffect.2.1
    (by rw [runs.frozenEffect.1]; exact call.frozenReady.2.1) callF.1 bindingF0 bindingF1
    (congrArg Local.ty typeF0) (congrArg Local.ty typeF1)
    (show Ty.bool.accepts (.bool tag) = true from rfl) (show (Ty.int .w64 .unsigned .size).accepts (u64 payload) = true from rfl)
  obtain ⟨v,returnedV,frameV,todoV,callersV,stateV⟩ := pair_return call.variantSetup runs.variantEffect.2.1
    (by rw [runs.variantEffect.1]; exact call.variantReady.2.1) callV.1 bindingV0 bindingV1
    (congrArg Local.ty typeV0) (congrArg Local.ty typeV1)
    (show Ty.bool.accepts (.bool tag) = true from rfl) (show (Ty.int .w64 .unsigned .size).accepts (u64 payload) = true from rfl)
  have storageF := storage_of_live call.frozenSetup tp.sync.frozenLive (by
    rw [tp.sync.frozenFrame]; exact o.entries.frozenBindings)
  have storageV := storage_of_live call.variantSetup tp.sync.variantLive (by
    rw [tp.sync.variantFrame]; exact o.entries.variantBindings)
  have readsF := no_inout_call_reads call.frozenSetup storageF tp.sync.frozenLive.distinct lookupF rfl runs.frozenEffect returnedF
  have readsV := no_inout_call_reads call.variantSetup storageV tp.sync.variantLive.distinct lookupV rfl runs.variantEffect returnedV
  rw [callF.1] at readsF
  rw [callV.1] at readsV
  have policyF : ReadonlyPolicy call.frozenSetup LaserFragment.fn_934 [] [] := by
    apply readonlyPolicy_no_inouts call.frozenSetup
      (by intro actual lookup; rw [lookupF] at lookup; cases lookup; rfl)
      (fun bd member => (tp.sync.frozenLive.bounds bd member).1)
      (by rw [tp.sync.frozenFrame]; exact frameReady_formal_bindings o.entries.frozenReady)
    intro name member _
    rw [callF.1]
    simp only [List.mem_cons,List.not_mem_nil,or_false,not_or]
    constructor
    all_goals intro same; subst name; simp [LaserFragment.fn_934,paramNames] at member
  have policyV : ReadonlyPolicy call.variantSetup shapeScan [] [] := by
    apply readonlyPolicy_no_inouts call.variantSetup
      (by intro actual lookup; rw [lookupV] at lookup; cases lookup; rfl)
      (fun bd member => (tp.sync.variantLive.bounds bd member).1)
      (by rw [tp.sync.variantFrame]; exact frameReady_formal_bindings o.entries.variantReady)
    intro name member _
    rw [ScanProgress.params_eq] at member
    rw [callV.1]
    simp only [List.mem_cons,List.not_mem_nil,or_false,not_or]
    constructor
    all_goals intro same; subst name; simp [LaserFragment.fn_934,paramNames] at member
  have effectF := call_effect_of_storage call.frozenSetup storageF tp.sync.frozenLive.distinct policyF
    (fun _ h => h) runs.frozenEffect returnedF
  have effectV := call_effect_of_storage call.variantSetup storageV tp.sync.variantLive.distinct policyV
    (fun _ h => h) runs.variantEffect returnedV
  have frozenRun : Segment lexerS3 LaserFragment.fn_947.body call.frozenBase .returned [.bool tag,u64 payload] runs.frozenExit runs.frozenCount := shape ▸ runs.frozenRun
  have variantRun : Segment shapeProgram LaserFragment.fn_947.body call.variantBase .returned [.bool tag,u64 payload] runs.variantExit runs.variantCount := shape ▸ runs.variantRun
  have pathF := call_path call.frozenSetup frozenRun runs.frozenSafe runs.frozenImmutable returnedF
  have pathV := call_path call.variantSetup variantRun runs.variantSafe runs.variantImmutable returnedV
  have paired : PairedPath o tp.frozen tp.variant f v :=
    ⟨pathF,pathV,ws,ScanMemory.call_trace call.frozenSetup traceF returnedF,ScanMemory.call_trace call.variantSetup traceV returnedV⟩
  let parent := {tp.frozen with todo := call.frozenSetup.rest}
  obtain ⟨canonical,tag',payload',checked,live,inv,_,_,_,_,_⟩ := Scan.template_preserves_scan o.af (helper_summaries o.af)
    parent o.initial b.current o.start o.finish b.cursor o.available (Split.live_todo tp.sync.frozenLive _)
    tp.sync.frozenInv b.inside tp.frozenArguments
  have sourceStart : {parent with todo := .stmt Scan.templateStatement :: parent.todo} = tp.frozen := by
    have todo := tp.frozenTodo
    rw [←callF.2.2.2] at todo
    exact Split.restore_todo todo
  have canonicalPath := checked.segment.path
  rw [sourceStart] at canonicalPath
  have canonicalTodo : canonical.todo = call.frozenSetup.rest := by cases checked.segment <;> assumption
  have canonicalCallers : canonical.callers = tp.frozen.callers := by cases checked.segment <;> assumption
  have same := paths_same_continuation pathF.steps canonicalPath (todoF.trans canonicalTodo.symm)
    (callersF.trans canonicalCallers.symm)
  have invariant : ScanInvariant o.af f o.initial b.current o.start o.finish b.cursor o.available := same ▸ inv
  have included : ∀ addr, TokenRange o.af b.current.ntok (o.finish-b.cursor) addr → scanWrites o.af o.initial o.start o.finish addr := by
    have raw := scan_template_write_inclusion o.ready o.inputs tp.sync.frozenInv
    rwa [ScanMemory.scan_writes_eq o.ready o.inputs] at raw
  have parentEffectF : Effect LaserFragment.fn_934 tp.frozen f (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    (effectF.weaken included).allow_mutable (by simp)
  have parentEffectV : Effect shapeScan tp.variant v (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    (effectV.weaken included).allow_mutable (by simp)
  have targetFootprint : WritableFootprint shapeProgram o.av (TokenRange o.af b.current.ntok (o.finish-b.cursor)) := by
    have tail := tp.sync.frozenInv.call_resources.2.2.1
    have equal : TokenRange o.af b.current.ntok (o.finish-b.cursor) = TokenRange o.av b.current.ntok (o.finish-b.cursor) := by
      simp only [TokenRange,o.same.2.1]
    rw [equal]
    apply token_writable_footprint
    have capacity := o.same.2.2.2.2.2.1
    have room := tail.2.1
    omega
  have pools := poolsReady_of_effect tp.sync.pools tp.sync.contract targetFootprint effectV
  have sync : ScanProgress.Sync o f v b.current b.cursor :=
    ⟨Split.live_after tp.sync.frozenLive effectF,Split.live_after tp.sync.variantLive effectV,invariant,tp.sync.flags,
      inputs_after_call tp.sync.endRead frameF readsF (by intro nv member; rcases List.mem_singleton.mp member with rfl; simp),
      frameF.trans tp.sync.frozenFrame,frameV.trans tp.sync.variantFrame,
      callersF.trans tp.sync.frozenCallers,callersV.trans tp.sync.variantCallers,
      (fun name member => (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
        ((tp.sync.formals name member).trans (effectV.2.2.2.2.2.2.2.1 name
          (by rw [ScanProgress.params_eq]; exact member) (by simp)).symm)),
      inputs_after_call tp.sync.cursorRead frameV readsV (by intro nv member; rcases List.mem_singleton.mp member with rfl; simp),
      return_publicEqual runs.memory returnedF returnedV,tp.sync.frozenEffect.trans parentEffectF,tp.sync.variantEffect.trans parentEffectV,
      immutable_trans tp.sync.frozenImmutable pathF.immutable,immutable_trans tp.sync.variantImmutable pathV.immutable,
      Hoare.CoreRules.input_contract_preserved tp.sync.contract (by decide) pathV.immutable,pools⟩
  obtain ⟨coordinatesF,coordinatesV⟩ := Quoted.Template.call_coordinates o b r q tp
  have kept : ∀ nv ∈ Quoted.Color.coordinates b.cursor b.cursor o.finish o.initial.base,
      nv.1 ∉ ["$callResult261","$callResult262"] := by
    intro nv member
    simp only [Quoted.Color.coordinates,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> simp
  have knownF := inputs_after_call coordinatesF frameF readsF kept
  have knownV := inputs_after_call coordinatesV frameV readsV kept
  have resultF : Inputs f (ScanSplit.Quoted.templateResultEnv tag payload b.cursor o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.templateResultEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · rw [frameF,stateF,read_setCell_other tp.sync.frozenLive.distinct bindingF1 (by simp)]
      exact read_setCell_same bindingF0
    · rw [frameF,stateF]; exact read_setCell_same bindingF1
    all_goals exact knownF _ (by simp [Quoted.Color.coordinates])
  have resultV : Inputs v (ScanSplit.Quoted.templateResultEnv tag payload b.cursor o.finish) := by
    intro nv member
    simp only [ScanSplit.Quoted.templateResultEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · rw [frameV,stateV,read_setCell_other tp.sync.variantLive.distinct bindingV1 (by simp)]
      exact read_setCell_same bindingV0
    · rw [frameV,stateV]; exact read_setCell_same bindingV1
    all_goals exact knownV _ (by simp [Quoted.Color.coordinates])
  exact ⟨f,v,paired,⟨⟨tag,payload,sync,knownF,knownV,resultF,resultV,positive,
    todoF.trans callF.2.2.2,todoV.trans callV.2.2.2⟩⟩⟩

#print axioms template_invocation
end S4Shape.V2.ScanJoint.Sites
