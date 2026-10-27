import SInline.ScanTemplatePrep

-- @ref LLP 0002.003#118-s4-the-route — instantiate the generic detached-call preparation for template's two scalar results and token buffer.
namespace SInline.ScanTemplateDetached
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee S4Shape.V2 ScanJoint ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
theorem call (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .template (Quoted.arm false .template) (Quoted.arm true .template))
    (tp : ScanTemplateSetup.Point q) :
    ∃ call : ScanDetached.Call o LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre tp.frozen tp.actual,
      Inputs call.entry.frozen [("start@1450",u64 b.logical.cursor),("limit@1463",u64 o.finish),("scratch@1476",u64 b.logical.current.ntok)] := by
  obtain ⟨baseF,pre,⟨setupF⟩,inputsF⟩ := ScanTemplatePrep.template_frozen_setup o entry b q tp
  obtain ⟨baseV,readyV,⟨setupV⟩,inputsV,bufferV,tokensV⟩ := ScanTemplatePrep.template_target_setup o entry b q tp
  obtain ⟨start,limit,committed,scratch,slots,entryF,source,tokens,rest⟩ := pre
  have pre : TemplatePre o.af baseF := ⟨start,limit,committed,scratch,slots,entryF,source,tokens,rest⟩
  obtain ⟨frameF,frameV,memory,contract,pools⟩ := ScanCallResources.after_read tp.sync
    (show Effect LaserFragment.fn_934 tp.frozen tp.frozen (fun _ => False) from Split.effect_refl tp.sync.frozenLive)
    (show Effect inlineScan tp.actual tp.actual (fun _ => False) from Split.effect_refl tp.live)
  refine ⟨ScanDetached.of_setups o setupF setupV (detached_template_pre pre) entryF.2 readyV
    rfl (by rfl) frameF frameV memory contract pools ?_ ?_, ?_⟩
  · apply common_inputs_formals inputsF inputsV
    intro name member
    change name ∈ ["start@1450","limit@1463","scratch@1476"] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact ⟨u64 b.logical.cursor,by simp⟩
    · exact ⟨u64 o.finish,by simp⟩
    · exact ⟨u64 b.logical.current.ntok,by simp⟩
  · intro spec member
    have only : spec = ⟨"b","u8",false⟩ ∨ spec = ⟨"toks","Token",true⟩ := by simpa [LaserFragment.fn_947] using member
    rcases only with rfl | rfl
    · rw [source.2,bufferV,o.same.1,o.same.2.2.2.2.1]
    · rw [tokens.2,tokensV,o.same.2.1,o.same.2.2.2.2.2.1]
  · exact inputsF

#print axioms call
end SInline.ScanTemplateDetached
