import SInline.Helpers
import S4Shape.V2.ScanJoint.SitesDetachedCalls
import S4Shape.V2.ScanJoint.SitesEndpointRestore

-- @ref LLP 0002.003#118-s4-the-route — prepare unchanged scalar and buffer-writing helper entries from enlarged inline callers without owning discarded caller temporaries.
namespace SInline.ScanDetached
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.Callee
open S4Shape.V2
open ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Call (o : ScanProgress.Origin) (fn vn : Function)
    (P : EntryInput → Config → Prop) (c d : Config) where
  frozenBase : Config
  variantBase : Config
  frozenSetup : CallSetup lexerS3 fn c frozenBase
  variantSetup : CallSetup inlineProgram vn d variantBase
  frozenReady : FrameReady fn frozenBase
  variantReady : FrameReady vn variantBase
  entry : Invocation inlineProgram fn vn P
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

def of_setups (o : ScanProgress.Origin)
    (frozenSetup : CallSetup lexerS3 fn c baseF) (variantSetup : CallSetup inlineProgram vn d baseV)
    (pre : P o.af (detached baseF))
    (readyF : FrameReady fn baseF) (readyV : FrameReady vn baseV)
    (modes : vn.params = fn.params) (noInouts : inoutNames fn = [])
    (frameF : c.frame = o.frozen.frame) (frameV : d.frame.buffers = o.variant.frame.buffers)
    (memory : PublicEqual (Public o.af) c d)
    (contract : InputContract inlineProgram o.av d.state.mem) (pools : Callee.PoolsReady inlineProgram o.av d)
    (formals : ∀ name ∈ fn.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name)
    (buffers : ∀ spec, Param.buffer spec ∈ fn.params → baseF.frame.buffer spec.name = baseV.frame.buffer spec.name) :
    Call o fn vn P c d := by
  have names : distinct (d.frame.buffers.map (·.name)) = true := by
    change distinct (d.frame.buffers.map (·.name)) = true
    rw [frameV]; exact o.entries.variantBufferDistinct
  have constants : ∀ pool ∈ lexerS3.constants, baseF.frame.buffer pool.name = baseV.frame.buffer pool.name := by
    intro pool member
    obtain ⟨placement,_,buffer,_⟩ := pools pool (by rwa [SInline.constants_eq])
    have source : c.frame.buffer pool.name = .ok
        ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩ := by
      have oldBuffer : o.variant.frame.buffer pool.name = .ok
          ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩ := by
        simpa only [Frame.buffer,frameV] using buffer
      rw [frameF,o.entries.constants pool member]
      exact oldBuffer
    exact (frozenSetup.constant_buffer (buffer := ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩)
      source rfl).trans (variantSetup.constant_buffer buffer rfl).symm
  have preparedMemory : PublicEqual (Public o.af) baseF baseV := by
    intro addr visible
    simpa only [frozenSetup.memory.1,frozenSetup.memory.2,variantSetup.memory.1,variantSetup.memory.2] using memory addr visible
  let entries := detached_scalar_entry readyF readyV modes noInouts frozenSetup.bindings variantSetup.bindings
    (variantSetup.buffer_distinct names) formals buffers constants preparedMemory
  let i : Invocation inlineProgram fn vn P := ⟨o.af,o.av,detached baseF,detached baseV,pre,entries,
    sameCaller_of_public o preparedMemory,by simpa only [detached,variantSetup.memory.1] using contract,
    variantSetup.pools pools⟩
  exact ⟨baseF,baseV,frozenSetup,variantSetup,readyF,readyV,i,rfl,rfl,rfl,rfl⟩

#print axioms of_setups
end SInline.ScanDetached
