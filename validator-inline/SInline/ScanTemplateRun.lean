import SInline.ScanTemplateDetached
import S4Shape.V2.ScanJoint.SitesTemplateRun

-- @ref LLP 0002.003#118-s4-the-route — reuse template's established helper refinement and frozen postcondition; restore the inline caller without changing the loop proof.
namespace SInline.ScanTemplateRun
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee S4Shape.V2 ScanJoint ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .template (Quoted.arm false .template) (Quoted.arm true .template))
    (tp : ScanTemplateSetup.Point q) :
    ∃ call : ScanDetached.Call o LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre tp.frozen tp.actual,
    ∃ runs : ScanDetached.Runs o LaserFragment.fn_947 LaserFragment.fn_947 call.frozenBase call.variantBase
        (TokenRange o.af b.logical.current.ntok (o.finish-b.logical.cursor)) [],
    ∃ tag payload,
      runs.values = [.bool tag,u64 payload] ∧
      (tag = true → b.logical.cursor < payload ∧ payload ≤ o.finish) ∧
      TokenPrefix o.af runs.frozenExit b.logical.current.ntok := by
  obtain ⟨call,inputs⟩ := ScanTemplateDetached.call o entry b q tp
  have tail := tp.sync.frozenInv.call_resources.2.2.1
  have cursorBound := tp.sync.cursor_bound
  have finishBound := tp.sync.finish_bound
  have maxInput : o.af.n ≤ 16777214 := tp.sync.frozenInv.1.1.1.1
  have footprint : templateWrites o.af call.entry.frozen = TokenRange o.af b.logical.current.ntok (o.finish-b.logical.cursor) := by
    unfold templateWrites
    rw [localNat_of_input (inputs ("scratch@1476",u64 b.logical.current.ntok) (by simp)) (by have := tail.2.1; have := tail.2.2; omega),
      localNat_of_input (inputs ("limit@1463",u64 o.finish) (by simp)) (by omega),
      localNat_of_input (inputs ("start@1450",u64 b.logical.cursor) (by simp)) (by omega)]
  have body : FlowTasks helperAllowed [.stmt LaserFragment.fn_947.body] := by unfold FlowTasks; decide +kernel
  have outsideF := setup_outside call.frozenSetup tp.sync.frozenLive (by decide)
  have outsideV := setup_outside call.variantSetup tp.live (by decide)
  obtain ⟨runs⟩ := call.restore Helpers.template_refines frozen_helper_bodies ScanNumberDetached.helper_bodies_inline body body outsideF outsideV footprint
  have sourcePre := call.entry.pre
  rw [call.inputF,call.frozen] at sourcePre
  obtain ⟨_,_,_,_,_,_,source,tokens,_⟩ := sourcePre
  have baseInputs : Inputs call.frozenBase [("start@1450",u64 b.logical.cursor),("limit@1463",u64 o.finish),("scratch@1476",u64 b.logical.current.ntok)] := by
    simpa only [Inputs,call.frozen,detached] using inputs
  have prefix_ : TokenPrefix o.af call.frozenBase b.logical.current.ntok := by
    obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,_⟩ := tp.sync.frozenInv
    simpa only [TokenPrefix,Initialized,call.frozenSetup.memory.1,call.frozenSetup.memory.2] using prefix_
  obtain ⟨exit_,values,after_,count,segment,post,_,_⟩ := (helper_summaries o.af).template_end
    call.frozenBase b.logical.cursor o.finish b.logical.current.ntok b.logical.current.ntok (o.finish-b.logical.cursor)
    LaserFragment.fn_947 rfl call.frozenBase
    ⟨call.frozenReady.1,⟨rfl,call.frozenReady⟩,source,tokens,b.logical.inside,finishBound,by omega,tail,
      Nat.le_refl _,prefix_,baseInputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    have same := ScanMemory.ControlOrder.returned_segment_unique runs.frozenRun segment
    have valuesEq := ScanMemory.ControlOrder.returned_segment_values runs.frozenRun segment
    have prefixAfter : TokenPrefix o.af runs.frozenExit b.logical.current.ntok := same ▸ post.2.2.1
    rcases post.1 with refused | ⟨payload,accepted,lower,upper⟩
    · exact ⟨call,runs,false,0,valuesEq.trans refused,by simp,prefixAfter⟩
    · exact ⟨call,runs,true,payload,valuesEq.trans accepted,fun _ => ⟨lower,upper⟩,prefixAfter⟩

#print axioms run
end SInline.ScanTemplateRun
