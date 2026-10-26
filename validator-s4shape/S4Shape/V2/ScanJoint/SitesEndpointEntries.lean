import S4Shape.V2.ScanJoint.SitesCallerEntry

-- @ref LLP 0002.003#118-s4-the-route — construct actual endpoint preparations at V2's changed scan callers, leaving only the explicit suspended-cell map.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

def endpointVariantBase (h : EndpointHelper) (a : EntryInput) (parent : Config)
    (dst : Name) (begin finish : Nat) : Config :=
  match h with
  | .ident => rangeIdentCallee a parent dst begin finish
  | .vendor => {endpointCallee .vendor a parent dst begin finish with todo := []}

theorem endpoint_variant_inputs (h : EndpointHelper) (a : EntryInput) (parent : Config)
    (dst : Name) (begin finish : Nat) :
    Inputs (endpointVariantBase h a parent dst begin finish) [(h.first,u64 begin),(h.last,u64 finish)] := by
  cases h
  · exact rangeIdent_inputs a parent dst begin finish
  · exact endpoint_inputs .vendor a parent dst begin finish

theorem endpoint_variant_ready (h : EndpointHelper) (a : EntryInput) (parent : Config)
    (dst : Name) (begin finish : Nat)
    (fresh : ∀ cell, parent.state.nextCell ≤ cell → parent.state.cells cell = none)
    (rank : callRank h.fn.name < callRank parent.frame.function)
    (ranks : ∀ saved ∈ parent.callers, callRank h.fn.name < callRank saved.frame.function) :
    FrameReady (endpointVariant h) (endpointVariantBase h a parent dst begin finish) := by
  cases h
  · exact rangeIdent_ready fresh rank ranks
  · exact endpoint_ready .vendor a parent dst begin finish fresh rank ranks

theorem endpoint_variant_prepare (h : EndpointHelper) (a : EntryInput) (parent : Config)
    (dst arg0 arg1 : Name) (begin finish : Nat) (target : Binding)
    (destination : parent.frame.binding dst = .ok target) (type : target.decl.ty = .int .w64 .unsigned .size)
    (read0 : parent.frame.read parent.state arg0 = .ok (u64 begin))
    (read1 : parent.frame.read parent.state arg1 = .ok (u64 finish))
    (buffer : parent.frame.buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩)
    (names : distinct (parent.frame.buffers.map (·.name)) = true)
    (bounds : ∀ b ∈ parent.frame.bindings, b.cell < parent.state.nextCell)
    (rank : callRank h.fn.name < callRank parent.frame.function)
    (ranks : ∀ saved ∈ parent.callers, callRank h.fn.name < callRank saved.frame.function) :
    prepareCall shapeProgram parent [dst] h.fn.name [.buffer "b",.value (.local arg0),.value (.local arg1)] =
      .ok {endpointVariantBase h a parent dst begin finish with todo := [.stmt (endpointVariant h).body]} := by
  cases h
  · obtain ⟨ba,binding0⟩ := read_binding read0
    obtain ⟨bb,binding1⟩ := read_binding read1
    exact rangeIdent_prepare rfl buffer names rank ranks bounds arg0 arg1 dst ba bb target
      binding0 read0 binding1 read1 destination type
  · exact endpoint_prepare_from_buffer shapeProgram .vendor rfl a parent dst arg0 arg1 begin finish
      destination type read0 read1 buffer names bounds rank ranks

theorem endpoint_prepared_of_map (h : EndpointHelper) (sync : ScanProgress.Sync o c d current cursor)
    (arguments : Inputs c [((Scan.endpointSite h).firstArgument,u64 cursor),((Scan.endpointSite h).lastArgument,u64 o.finish)])
    (pendingF : c.todo = .stmt (Scan.endpointStatement h) :: restF)
    (pendingV : d.todo = .stmt (.call [(Scan.endpointSite h).destination] h.fn.name
      [.buffer "b",.value (.local "i@1393"),.value (.local "end@1289")] (Scan.endpointSite h).site) :: restV)
    (map : CallerMap c d) :
    ∃ setup : PreparedPair shapeProgram h.fn (endpointVariant h) (endpointPre h) c d,
      setup.entry.af = o.af ∧ setup.entry.av = o.av := by
  let dst := (Scan.endpointSite h).destination
  let parentF := {c with todo := restF}
  let parentV := {d with todo := restV}
  let baseF := {endpointCallee h o.af parentF dst cursor o.finish with todo := []}
  let baseV := endpointVariantBase h o.av parentV dst cursor o.finish
  have rankF : callRank h.fn.name < callRank c.frame.function := by
    rw [sync.frozenLive.function]; cases h <;> decide
  have rankV : callRank h.fn.name < callRank d.frame.function := by
    rw [sync.variantLive.function]; cases h <;> decide
  have ranksF : ∀ saved ∈ c.callers, callRank h.fn.name < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by rw [←sync.frozenLive.function]; exact rankF) (sync.frozenLive.callers saved member)
  have ranksV : ∀ saved ∈ d.callers, callRank h.fn.name < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by rw [←sync.variantLive.function]; exact rankV) (sync.variantLive.callers saved member)
  obtain ⟨bdF,bindingF,typeF⟩ := binding_of_decl sync.frozenLive.shape
    (show LaserFragment.fn_934.locals.find? (·.name == dst) = some ⟨dst,.int .w64 .unsigned .size,dst⟩ from by cases h <;> rfl)
  obtain ⟨bdV,bindingV,typeV⟩ := binding_of_decl sync.variantLive.shape
    (show shapeScan.locals.find? (·.name == dst) = some ⟨dst,.int .w64 .unsigned .size,dst⟩ from by cases h <;> rfl)
  let frozen : CallSetup lexerS3 h.fn c baseF :=
    ⟨[dst],h.fn.name,[.buffer "b",.value (.local (Scan.endpointSite h).firstArgument),.value (.local (Scan.endpointSite h).lastArgument)],
      (Scan.endpointSite h).site,restF,pendingF,rfl,
      endpoint_call_prepared h o.af parentF dst (Scan.endpointSite h).firstArgument (Scan.endpointSite h).lastArgument cursor o.finish
        bindingF (congrArg Local.ty typeF) (arguments ((Scan.endpointSite h).firstArgument,u64 cursor) (by simp))
        (arguments ((Scan.endpointSite h).lastArgument,u64 o.finish) (by simp)) sync.frozenInv.1
        (fun b member => (sync.frozenLive.bounds b member).1) rankF ranksF⟩
  have namesV : distinct (d.frame.buffers.map (·.name)) = true := by rw [sync.variantFrame]; exact o.entries.variantBufferDistinct
  let variant : CallSetup shapeProgram (endpointVariant h) d baseV :=
    ⟨[dst],h.fn.name,[.buffer "b",.value (.local "i@1393"),.value (.local "end@1289")],(Scan.endpointSite h).site,restV,pendingV,
      by cases h <;> rfl,
      endpoint_variant_prepare h o.av parentV dst "i@1393" "end@1289" cursor o.finish bdV
        bindingV (congrArg Local.ty typeV) (sync.header_inputs ("i@1393",u64 cursor) (by simp))
        (sync.header_inputs ("end@1289",u64 o.finish) (by simp))
        sync.variant_source namesV (fun b member => (sync.variantLive.bounds b member).1) rankV ranksV⟩
  have readyF : FrameReady h.fn baseF := endpoint_ready h o.af parentF dst cursor o.finish sync.frozenLive.fresh rankF ranksF
  have readyV : FrameReady (endpointVariant h) baseV := endpoint_variant_ready h o.av parentV dst cursor o.finish sync.variantLive.fresh rankV ranksV
  have source : Source o.af baseF := endpoint_source (dst := dst) h sync.frozenInv.1
  have inputsF : Inputs baseF [(h.first,u64 cursor),(h.last,u64 o.finish)] := endpoint_inputs h o.af parentF dst cursor o.finish
  have inputsV : Inputs baseV [(h.first,u64 cursor),(h.last,u64 o.finish)] := endpoint_variant_inputs h o.av parentV dst cursor o.finish
  have pre : endpointPre h o.af baseF := by
    cases h <;> exact ⟨cursor,o.finish,⟨rfl,readyF⟩,source,sync.cursor_bound,sync.finish_bound,inputsF⟩
  apply scalar_prepared_of_map sync frozen variant (endpoint_lookup h) (by cases h <;> rfl)
    pre readyF readyV (by cases h <;> rfl) (by cases h <;> rfl) map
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
    have target : baseV.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ := by cases h <;> rfl
    rw [target,o.same.1,o.same.2.2.2.2.1]

#print axioms endpoint_prepared_of_map
end S4Shape.V2.ScanJoint.Sites
