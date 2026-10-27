import SInline.ScanDetachedRuns
import SInline.ScanCallResources

-- @ref LLP 0002.003#118-s4-the-route — instantiate generic detached call setup at the remaining vendor endpoint call in inlineProgram.
namespace SInline.ScanVendorDetached
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee S4Shape.V2 ScanJoint ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
private abbrev h : EndpointHelper := .vendor
theorem call (o : ScanProgress.Origin) (entry : Config) (live : LiveFrame inlineScan d)
    (sync : ScanProgress.Sync o c (PrivateProjection.config shapeScan.locals.length entry.state d) current cursor)
    (arguments : Inputs c [((Scan.endpointSite h).firstArgument,u64 cursor),((Scan.endpointSite h).lastArgument,u64 o.finish)])
    (pendingF : c.todo = .stmt (Scan.endpointStatement h) :: restF)
    (pendingV : d.todo = .stmt (.call [(Scan.endpointSite h).destination] h.fn.name
      [.buffer "b",.value (.local "i@1393"),.value (.local "end@1289")] (Scan.endpointSite h).site) :: restV)
    : Nonempty (ScanDetached.Call o h.fn (endpointVariant h) (endpointPre h) c d) := by
  let dst := (Scan.endpointSite h).destination
  let parentF := {c with todo := restF}
  let parentV := {d with todo := restV}
  let baseF := {endpointCallee h o.af parentF dst cursor o.finish with todo := []}
  let baseV := {endpointCallee h o.av parentV dst cursor o.finish with todo := []}
  have rankF : callRank h.fn.name < callRank c.frame.function := by
    rw [sync.frozenLive.function]; decide
  have rankV : callRank h.fn.name < callRank d.frame.function := by
    rw [live.function]; decide
  have ranksF : ∀ saved ∈ c.callers, callRank h.fn.name < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by rw [←sync.frozenLive.function]; exact rankF) (sync.frozenLive.callers saved member)
  have ranksV : ∀ saved ∈ d.callers, callRank h.fn.name < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by rw [←live.function]; exact rankV) (live.callers saved member)
  obtain ⟨bdF,bindingF,typeF⟩ := binding_of_decl sync.frozenLive.shape
    (show LaserFragment.fn_934.locals.find? (·.name == dst) = some ⟨dst,.int .w64 .unsigned .size,dst⟩ from by rfl)
  obtain ⟨bdV,bindingV,typeV⟩ := binding_of_decl live.shape
    (show inlineScan.locals.find? (·.name == dst) = some ⟨dst,.int .w64 .unsigned .size,dst⟩ from by rfl)
  let frozen : CallSetup lexerS3 h.fn c baseF :=
    ⟨[dst],h.fn.name,[.buffer "b",.value (.local (Scan.endpointSite h).firstArgument),.value (.local (Scan.endpointSite h).lastArgument)],
      (Scan.endpointSite h).site,restF,pendingF,rfl,
      endpoint_call_prepared h o.af parentF dst (Scan.endpointSite h).firstArgument (Scan.endpointSite h).lastArgument cursor o.finish
        bindingF (congrArg Local.ty typeF) (arguments ((Scan.endpointSite h).firstArgument,u64 cursor) (by simp))
        (arguments ((Scan.endpointSite h).lastArgument,u64 o.finish) (by simp)) sync.frozenInv.1
        (fun b member => (sync.frozenLive.bounds b member).1) rankF ranksF⟩
  have namesV : distinct (d.frame.buffers.map (·.name)) = true := by
    change distinct ((PrivateProjection.config shapeScan.locals.length entry.state d).frame.buffers.map (·.name)) = true
    rw [sync.variantFrame]; exact o.entries.variantBufferDistinct
  let variant : CallSetup inlineProgram (endpointVariant h) d baseV :=
    ⟨[dst],h.fn.name,[.buffer "b",.value (.local "i@1393"),.value (.local "end@1289")],(Scan.endpointSite h).site,restV,pendingV,
      by rfl,
      endpoint_prepare_from_buffer inlineProgram h rfl o.av parentV dst "i@1393" "end@1289" cursor o.finish
        bindingV (congrArg Local.ty typeV) (ProjectionObservations.reads _ _ _ _ live.distinct _ _ (sync.header_inputs ("i@1393",u64 cursor) (by simp)))
        (ProjectionObservations.reads _ _ _ _ live.distinct _ _ (sync.header_inputs ("end@1289",u64 o.finish) (by simp)))
        sync.variant_source namesV (fun b member => (live.bounds b member).1) rankV ranksV⟩
  have readyF : FrameReady h.fn baseF := endpoint_ready h o.af parentF dst cursor o.finish sync.frozenLive.fresh rankF ranksF
  have readyV : FrameReady (endpointVariant h) baseV := endpoint_ready h o.av parentV dst cursor o.finish live.fresh rankV ranksV
  have source : Source o.af baseF := endpoint_source (dst := dst) h sync.frozenInv.1
  have inputsF : Inputs baseF [(h.first,u64 cursor),(h.last,u64 o.finish)] := endpoint_inputs h o.af parentF dst cursor o.finish
  have inputsV : Inputs baseV [(h.first,u64 cursor),(h.last,u64 o.finish)] := endpoint_inputs h o.av parentV dst cursor o.finish
  have pre : endpointPre h o.af baseF := by
    exact ⟨cursor,o.finish,⟨rfl,readyF⟩,source,sync.cursor_bound,sync.finish_bound,inputsF⟩
  have detachedPre : endpointPre h o.af (detached baseF) := by
    obtain ⟨begin,finish,entry,source,lower,upper,inputs⟩ := pre
    all_goals exact ⟨begin,finish,⟨rfl,detached_ready entry.2⟩,source,lower,upper,inputs⟩
  obtain ⟨frameF,frameV,memory,contract,pools⟩ := ScanCallResources.after_read sync
    (show Effect LaserFragment.fn_934 c c (fun _ => False) from Split.effect_refl sync.frozenLive)
    (show Effect inlineScan d d (fun _ => False) from Split.effect_refl live)
  refine ⟨ScanDetached.of_setups o frozen variant detachedPre readyF readyV
    (by rfl) (by rfl) frameF frameV
    memory contract pools ?_ ?_⟩
  · apply common_inputs_formals inputsF inputsV
    intro name member
    rw [endpoint_params] at member
    change name ∈ [h.first,h.last] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact ⟨u64 cursor,by simp⟩
    · have same := List.mem_singleton.mp member
      subst name
      exact ⟨u64 o.finish,by simp⟩
  · intro spec member
    have only : spec = ⟨"b","u8",false⟩ := by simpa [endpoint_params] using member
    subst spec
    rw [source.2]
    have target : baseV.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ := by rfl
    rw [target,o.same.1,o.same.2.2.2.2.1]

#print axioms call
end SInline.ScanVendorDetached
