import SInline.ScanTemplateSetup
import SInline.ScanCallResources
import SInline.ScanNumberDetached

-- @ref LLP 0002.003#118-s4-the-route — prepare the two real template result homes and canonical source/token views under inlineProgram.
namespace SInline.ScanTemplatePrep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee S4Shape.V2 ScanJoint ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
 theorem template_frozen_setup (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .template (Quoted.arm false .template) (Quoted.arm true .template))
    (tp : ScanTemplateSetup.Point q) :
    ∃ base, TemplatePre o.af base ∧ Nonempty (CallSetup lexerS3 LaserFragment.fn_947 tp.frozen base) ∧
      Inputs base [("start@1450",u64 b.logical.cursor),("limit@1463",u64 o.finish),("scratch@1476",u64 b.logical.current.ntok)] := by
  let site := Scan.templateSite
  let rest := .stmt (Quoted.Template.copies false) :: .stmt (Quoted.Template.post false) :: Identifier.commitRest false o b.logical
  let parent := {tp.frozen with todo := rest}
  let base := {templateCallee o.af parent site.firstDestination site.lastDestination b.logical.cursor o.finish b.logical.current.ntok with todo := []}
  have live := tp.sync.frozenLive
  have inv := tp.sync.frozenInv
  have rank : 1 < callRank tp.frozen.frame.function := by rw [live.function]; decide
  have ranks : ∀ saved ∈ tp.frozen.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)
  obtain ⟨bd0,binding0,type0⟩ := Hoare.binding_of_decl live.shape
    (show LaserFragment.fn_934.locals.find? (·.name == site.firstDestination) = some ⟨site.firstDestination,.bool,site.firstDestination⟩ from rfl)
  obtain ⟨bd1,binding1,type1⟩ := Hoare.binding_of_decl live.shape
    (show LaserFragment.fn_934.locals.find? (·.name == site.lastDestination) = some ⟨site.lastDestination,.int .w64 .unsigned .size,site.lastDestination⟩ from rfl)
  let setup : CallSetup lexerS3 LaserFragment.fn_947 tp.frozen base :=
    ⟨[site.firstDestination,site.lastDestination],"template_end",
      [.buffer "b",.value (.local site.startArgument),.value (.local site.limitArgument),.value (.local site.scratchArgument),.buffer "toks"],
      site.site,rest,tp.frozenTodo,rfl,
      template_call_prepared o.af parent site.firstDestination site.lastDestination site.startArgument site.limitArgument site.scratchArgument
        b.logical.cursor o.finish b.logical.current.ntok binding0 binding1 (by decide) (congrArg Local.ty type0) (congrArg Local.ty type1)
        (tp.frozenArguments ("$callArgument258",u64 b.logical.cursor) (by simp)) (tp.frozenArguments ("$callArgument259",u64 o.finish) (by simp)) (tp.frozenArguments ("$callArgument260",u64 b.logical.current.ntok) (by simp)) inv.1 inv.2.1
        (fun b member => (live.bounds b member).1) rank ranks⟩
  have ready : FrameReady LaserFragment.fn_947 base := template_ready o.af parent site.firstDestination site.lastDestination
    b.logical.cursor o.finish b.logical.current.ntok live.fresh rank ranks
  have inside : b.logical.cursor < o.finish := b.logical.inside
  have upper : o.finish ≤ o.af.n := tp.sync.finish_bound
  obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,credit,room,tail⟩ := inv
  have pre : TemplatePre o.af base :=
    ⟨b.logical.cursor,o.finish,b.logical.current.ntok,b.logical.current.ntok,o.finish-b.logical.cursor,⟨rfl,ready⟩,
      template_source (dst0 := site.firstDestination) (dst1 := site.lastDestination) tp.sync.frozenInv.1 tp.sync.frozenInv.2.1,
      template_tokens (dst0 := site.firstDestination) (dst1 := site.lastDestination) tp.sync.frozenInv.1 tp.sync.frozenInv.2.1,inside,upper,by omega,tail,Nat.le_refl _,
      template_prefix (dst0 := site.firstDestination) (dst1 := site.lastDestination) prefix_,template_inputs o.af parent site.firstDestination site.lastDestination b.logical.cursor o.finish b.logical.current.ntok⟩
  exact ⟨base,pre,⟨setup⟩,template_inputs o.af parent site.firstDestination site.lastDestination b.logical.cursor o.finish b.logical.current.ntok⟩
 theorem template_target_setup (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .template (Quoted.arm false .template) (Quoted.arm true .template))
    (tp : ScanTemplateSetup.Point q) :
    ∃ base, FrameReady LaserFragment.fn_947 base ∧ Nonempty (CallSetup inlineProgram LaserFragment.fn_947 tp.actual base) ∧
      Inputs base [("start@1450",u64 b.logical.cursor),("limit@1463",u64 o.finish),("scratch@1476",u64 b.logical.current.ntok)] ∧
      base.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ ∧
      base.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,o.av.tokens,o.av.tokenCapacity,"Token",true⟩ := by
  let site := Scan.templateSite
  let rest := .stmt (Quoted.Template.copies true) :: .stmt (Quoted.Template.post true) :: ScanNondash.commitRest o entry b
  let parent := {tp.actual with todo := rest}
  let base := {templateCallee o.av parent site.firstDestination site.lastDestination b.logical.cursor o.finish b.logical.current.ntok with todo := []}
  have live := tp.live
  have rank : 1 < callRank tp.actual.frame.function := by rw [live.function]; decide
  have ranks : ∀ saved ∈ tp.actual.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)
  obtain ⟨bd0,binding0,type0⟩ := Hoare.binding_of_decl live.shape
    (show inlineScan.locals.find? (·.name == site.firstDestination) = some ⟨site.firstDestination,.bool,site.firstDestination⟩ from rfl)
  obtain ⟨bd1,binding1,type1⟩ := Hoare.binding_of_decl live.shape
    (show inlineScan.locals.find? (·.name == site.lastDestination) = some ⟨site.lastDestination,.int .w64 .unsigned .size,site.lastDestination⟩ from rfl)
  have tokens : tp.actual.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,o.av.tokens,o.av.tokenCapacity,"Token",true⟩ := by
    change (PrivateProjection.config shapeScan.locals.length entry.state tp.actual).frame.buffer "toks" = _
    rw [tp.sync.variantFrame,←o.entries.buffers ⟨"toks","Token",true⟩ (by decide),o.ready.2.1.2]
    rw [o.same.2.1,o.same.2.2.2.2.2.1]
  have names : distinct (tp.actual.frame.buffers.map (·.name)) = true := by
    change distinct ((PrivateProjection.config shapeScan.locals.length entry.state tp.actual).frame.buffers.map (·.name)) = true
    rw [tp.sync.variantFrame]
    exact o.entries.variantBufferDistinct
  let setup : CallSetup inlineProgram LaserFragment.fn_947 tp.actual base :=
    ⟨[site.firstDestination,site.lastDestination],"template_end",
      [.buffer "b",.value (.local "i@1393"),.value (.local "end@1289"),.value (.local "scratch_start@3421"),.buffer "toks"],
      site.site,rest,tp.actualTodo,rfl,
      template_prepare_from_buffers inlineProgram (by rfl) o.av parent site.firstDestination site.lastDestination
        "i@1393" "end@1289" "scratch_start@3421" b.logical.cursor o.finish b.logical.current.ntok
        binding0 binding1 (by decide) (congrArg Local.ty type0) (congrArg Local.ty type1)
        (ProjectionObservations.reads _ _ _ _ tp.live.distinct _ _ (tp.sync.header_inputs ("i@1393",u64 b.logical.cursor) (by simp)))
        (ProjectionObservations.reads _ _ _ _ tp.live.distinct _ _ (tp.sync.header_inputs ("end@1289",u64 o.finish) (by simp))) tp.actualScratch
        tp.sync.variant_source tokens names (fun b member => (live.bounds b member).1) rank ranks⟩
  exact ⟨base,template_ready o.av parent site.firstDestination site.lastDestination
    b.logical.cursor o.finish b.logical.current.ntok live.fresh rank ranks,⟨setup⟩,
    template_inputs o.av parent site.firstDestination site.lastDestination b.logical.cursor o.finish b.logical.current.ntok,rfl,rfl⟩

#print axioms template_target_setup
end SInline.ScanTemplatePrep
