import S4Shape.V2.ScanJoint.SitesDetached

-- @ref LLP 0002.003#118-s4-the-route — prepare number and template invocations from their real joint checkpoints without requiring equality of discarded caller temporaries.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open ScanProgress (BodyPoint LoadedPoint)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

structure DetachedCall (o : ScanProgress.Origin) (fn vn : Function)
    (P : EntryInput → Config → Prop) (c d : Config) where
  frozenBase : Config
  variantBase : Config
  frozenSetup : CallSetup lexerS3 fn c frozenBase
  variantSetup : CallSetup shapeProgram vn d variantBase
  frozenReady : FrameReady fn frozenBase
  variantReady : FrameReady vn variantBase
  entry : Invocation shapeProgram fn vn P
  inputF : entry.af = o.af
  inputV : entry.av = o.av
  frozen : entry.frozen = detached frozenBase
  variant : entry.variant = detached variantBase

theorem sameCaller_of_public (o : ScanProgress.Origin)
    (memory : PublicEqual (Public o.af) c d) :
    FragmentV1Machine.SameCaller lexerS3 o.af o.av c.state.mem d.state.mem := by
  obtain ⟨source,tokens,refusals,scratch,length,capacity,_⟩ := o.same
  exact ⟨source,tokens,refusals,scratch,length,capacity,
    fun region member addr inside => (memory addr (caller_region_public member inside)).1.symm⟩

def detached_call_of_setups (o : ScanProgress.Origin)
    (frozenSetup : CallSetup lexerS3 fn c baseF) (variantSetup : CallSetup shapeProgram vn d baseV)
    (pre : P o.af (detached baseF))
    (readyF : FrameReady fn baseF) (readyV : FrameReady vn baseV)
    (modes : vn.params = fn.params) (noInouts : inoutNames fn = [])
    (frameF : c.frame = o.frozen.frame) (frameV : d.frame = o.variant.frame)
    (memory : PublicEqual (Public o.af) c d)
    (contract : InputContract shapeProgram o.av d.state.mem) (pools : Callee.PoolsReady shapeProgram o.av d)
    (formals : ∀ name ∈ fn.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name)
    (buffers : ∀ spec, Param.buffer spec ∈ fn.params → baseF.frame.buffer spec.name = baseV.frame.buffer spec.name) :
    DetachedCall o fn vn P c d := by
  have names : distinct (d.frame.buffers.map (·.name)) = true := by
    rw [frameV]; exact o.entries.variantBufferDistinct
  have constants : ∀ pool ∈ lexerS3.constants, baseF.frame.buffer pool.name = baseV.frame.buffer pool.name := by
    intro pool member
    obtain ⟨placement,_,buffer,_⟩ := pools pool (by rwa [constants_eq])
    have source : c.frame.buffer pool.name = .ok
        ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩ := by
      rw [frameF,o.entries.constants pool member,←frameV]
      exact buffer
    exact (frozenSetup.constant_buffer (buffer := ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩)
      source rfl).trans (variantSetup.constant_buffer buffer rfl).symm
  have preparedMemory : PublicEqual (Public o.af) baseF baseV := by
    intro addr visible
    simpa only [frozenSetup.memory.1,frozenSetup.memory.2,variantSetup.memory.1,variantSetup.memory.2] using memory addr visible
  let entries := detached_scalar_entry readyF readyV modes noInouts frozenSetup.bindings variantSetup.bindings
    (variantSetup.buffer_distinct names) formals buffers constants preparedMemory
  let i : Invocation shapeProgram fn vn P := ⟨o.af,o.av,detached baseF,detached baseV,pre,entries,
    sameCaller_of_public o preparedMemory,by simpa only [detached,variantSetup.memory.1] using contract,
    variantSetup.pools pools⟩
  exact ⟨baseF,baseV,frozenSetup,variantSetup,readyF,readyV,i,rfl,rfl,rfl,rfl⟩

theorem number_detached_call (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : Decimal.EntryPoint o b r) (np : Decimal.NumberPoint o b r entry)
    (cp : Decimal.CallPoint o b r entry np) :
    Nonempty (DetachedCall o LaserFragment.fn_938 LaserFragment.fn_938 NumberPre cp.frozen cp.variant) := by
  obtain ⟨baseF,pre,⟨setupF⟩,inputsF⟩ := number_frozen_setup o b r entry np cp
  obtain ⟨baseV,readyV,⟨setupV⟩,inputsV,bufferV⟩ := number_target_setup o b r entry np cp
  have memory : PublicEqual (Public o.af) cp.frozen cp.variant := by
    intro addr visible
    have left := cp.frozenEffect.2.2.2.2.1 addr (by simp)
    have right := cp.variantEffect.2.2.2.2.1 addr (by simp)
    simpa only [left.1,left.2,right.1,right.2] using entry.sync.memory addr visible
  have contract := contract_of_effect entry.sync.contract (by decide)
    (show WritableFootprint shapeProgram o.av (fun _ => False) from fun _ h => h.elim) cp.variantEffect
  have pools := poolsReady_of_effect entry.sync.pools entry.sync.contract
    (show WritableFootprint shapeProgram o.av (fun _ => False) from fun _ h => h.elim) cp.variantEffect
  refine ⟨detached_call_of_setups o setupF setupV (detached_number_pre pre) pre.choose_spec.choose_spec.1.2 readyV
    rfl (by rfl) (cp.frozenEffect.1.trans entry.sync.frozenFrame)
    (cp.variantEffect.1.trans entry.sync.variantFrame) memory contract pools ?_ ?_⟩
  · apply common_inputs_formals inputsF inputsV
    intro name member
    change name ∈ ["begin@4894","end@4907"] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact ⟨u64 b.cursor,by simp⟩
    · have same := List.mem_singleton.mp member
      subst name
      exact ⟨u64 np.next,by simp⟩
  · intro spec member
    have only : spec = ⟨"b","u8",false⟩ := by simpa [LaserFragment.fn_938] using member
    subst spec
    obtain ⟨_,_,_,source,_⟩ := pre
    rw [source.2,bufferV,o.same.1,o.same.2.2.2.2.1]

theorem template_detached_call_data (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Quoted.Point o b r .template (Quoted.arm false .template) (Quoted.arm true .template))
    (tp : Quoted.Template.CallPoint q) :
    ∃ call : DetachedCall o LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre tp.frozen tp.variant,
      Inputs call.entry.frozen [("start@1450",u64 b.cursor),("limit@1463",u64 o.finish),("scratch@1476",u64 b.current.ntok)] := by
  obtain ⟨baseF,pre,⟨setupF⟩,inputsF⟩ := template_frozen_setup o b r q tp
  obtain ⟨baseV,readyV,⟨setupV⟩,inputsV,bufferV,tokensV⟩ := template_target_setup o b r q tp
  obtain ⟨start,limit,committed,scratch,slots,entryF,source,tokens,rest⟩ := pre
  have pre : TemplatePre o.af baseF := ⟨start,limit,committed,scratch,slots,entryF,source,tokens,rest⟩
  refine ⟨detached_call_of_setups o setupF setupV (detached_template_pre pre) entryF.2 readyV
    rfl (by rfl) tp.sync.frozenFrame tp.sync.variantFrame tp.sync.memory tp.sync.contract tp.sync.pools ?_ ?_, ?_⟩
  · apply common_inputs_formals inputsF inputsV
    intro name member
    change name ∈ ["start@1450","limit@1463","scratch@1476"] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact ⟨u64 b.cursor,by simp⟩
    · exact ⟨u64 o.finish,by simp⟩
    · exact ⟨u64 b.current.ntok,by simp⟩
  · intro spec member
    have only : spec = ⟨"b","u8",false⟩ ∨ spec = ⟨"toks","Token",true⟩ := by simpa [LaserFragment.fn_947] using member
    rcases only with rfl | rfl
    · rw [source.2,bufferV,o.same.1,o.same.2.2.2.2.1]
    · rw [tokens.2,tokensV,o.same.2.1,o.same.2.2.2.2.2.1]
  · exact inputsF

theorem template_detached_call (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Quoted.Point o b r .template (Quoted.arm false .template) (Quoted.arm true .template))
    (tp : Quoted.Template.CallPoint q) :
    Nonempty (DetachedCall o LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre tp.frozen tp.variant) := by
  obtain ⟨call,_⟩ := template_detached_call_data o b r q tp
  exact ⟨call⟩

#print axioms number_detached_call
#print axioms template_detached_call
end S4Shape.V2.ScanJoint.Sites
