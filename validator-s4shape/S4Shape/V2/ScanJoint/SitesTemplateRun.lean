import S4Shape.V2.ScanJoint.SitesRestoredTrace

-- @ref LLP 0002.003#118-s4-the-route — obtain actual template runs, their common ordered stores, exact Option result and preserved committed-token prefix from S3's frozen contract.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open ScanProgress (BodyPoint LoadedPoint)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

theorem localNat_of_input (read : c.frame.read c.state name = .ok (u64 value)) (bound : value < 2^64) :
    localNat c name = value := by
  simp only [localNat,read,u64]
  exact Nat.mod_eq_of_lt bound

theorem template_run (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Quoted.Point o b r .template (Quoted.arm false .template) (Quoted.arm true .template))
    (tp : Quoted.Template.CallPoint q) :
    ∃ call : DetachedCall o LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre tp.frozen tp.variant,
    ∃ runs : RestoredRuns o LaserFragment.fn_947 LaserFragment.fn_947 call.frozenBase call.variantBase
        (TokenRange o.af b.current.ntok (o.finish-b.cursor)) [],
    ∃ tag payload,
      runs.values = [.bool tag,u64 payload] ∧
      (tag = true → b.cursor < payload ∧ payload ≤ o.finish) ∧
      TokenPrefix o.af runs.frozenExit b.current.ntok ∧
      ∃ ws, ScanMemory.Trace call.frozenBase.state runs.frozenExit.state ws ∧
        ScanMemory.Trace call.variantBase.state runs.variantExit.state ws := by
  obtain ⟨call,inputs⟩ := template_detached_call_data o b r q tp
  have tail := tp.sync.frozenInv.call_resources.2.2.1
  have cursorBound := tp.sync.cursor_bound
  have finishBound := tp.sync.finish_bound
  have maxInput : o.af.n ≤ 16777214 := tp.sync.frozenInv.1.1.1.1
  have footprint : templateWrites o.af call.entry.frozen = TokenRange o.af b.current.ntok (o.finish-b.cursor) := by
    unfold templateWrites
    rw [localNat_of_input (inputs ("scratch@1476",u64 b.current.ntok) (by simp)) (by have := tail.2.1; have := tail.2.2; omega),
      localNat_of_input (inputs ("limit@1463",u64 o.finish) (by simp)) (by omega),
      localNat_of_input (inputs ("start@1450",u64 b.cursor) (by simp)) (by omega)]
  have body : FlowTasks helperAllowed [.stmt LaserFragment.fn_947.body] := by unfold FlowTasks; decide +kernel
  have outsideF := setup_outside call.frozenSetup tp.sync.frozenLive (by decide)
  have outsideV := setup_outside call.variantSetup tp.sync.variantLive (by decide)
  obtain ⟨runs⟩ := call.restore (Quoted.Template.template_refines template_call_sites) body body outsideF outsideV footprint
  have stores := call.restored_stores runs (Quoted.Template.template_traced template_call_sites) body outsideF outsideV
  have sourcePre := call.entry.pre
  rw [call.inputF,call.frozen] at sourcePre
  obtain ⟨_,_,_,_,_,_,source,tokens,_⟩ := sourcePre
  have baseInputs : Inputs call.frozenBase [("start@1450",u64 b.cursor),("limit@1463",u64 o.finish),("scratch@1476",u64 b.current.ntok)] := by
    simpa only [Inputs,call.frozen,detached] using inputs
  have prefix_ : TokenPrefix o.af call.frozenBase b.current.ntok := by
    obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,_⟩ := tp.sync.frozenInv
    simpa only [TokenPrefix,Initialized,call.frozenSetup.memory.1,call.frozenSetup.memory.2] using prefix_
  obtain ⟨exit_,values,after_,count,segment,post,_,_⟩ := (helper_summaries o.af).template_end
    call.frozenBase b.cursor o.finish b.current.ntok b.current.ntok (o.finish-b.cursor)
    LaserFragment.fn_947 rfl call.frozenBase
    ⟨call.frozenReady.1,⟨rfl,call.frozenReady⟩,source,tokens,b.inside,finishBound,by omega,tail,
      Nat.le_refl _,prefix_,baseInputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    have same := ScanMemory.ControlOrder.returned_segment_unique runs.frozenRun segment
    have valuesEq := ScanMemory.ControlOrder.returned_segment_values runs.frozenRun segment
    have prefixAfter : TokenPrefix o.af runs.frozenExit b.current.ntok := same ▸ post.2.2.1
    rcases post.1 with refused | ⟨payload,accepted,lower,upper⟩
    · exact ⟨call,runs,false,0,valuesEq.trans refused,by simp,prefixAfter,stores⟩
    · exact ⟨call,runs,true,payload,valuesEq.trans accepted,fun _ => ⟨lower,upper⟩,prefixAfter,stores⟩

#print axioms template_run
end S4Shape.V2.ScanJoint.Sites
