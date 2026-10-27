import SInline.ScanDetachedRuns
import SInline.ScanSync

-- @ref LLP 0002.003#118-s4-the-route — retain canonical buffer, pool and entry-contract resources across read-only scanner prefixes before actual unchanged helper calls.
namespace SInline.ScanCallResources
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.Callee
open S4Shape.V2
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem after_read {entry : Config}
    (sync : ScanProgress.Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) current cursor)
    (effectF : Effect LaserFragment.fn_934 f t (fun _ => False))
    (effectV : Effect inlineScan v u (fun _ => False)) :
    t.frame = o.frozen.frame ∧ u.frame.buffers = o.variant.frame.buffers ∧
      PublicEqual (Public o.af) t u ∧ InputContract inlineProgram o.av u.state.mem ∧ Callee.PoolsReady inlineProgram o.av u := by
   have memV : u.state.mem = v.state.mem := funext (fun addr => (effectV.2.2.2.2.1 addr (by simp)).1)
   have initV : u.state.initialized = v.state.initialized := funext (fun addr => (effectV.2.2.2.2.1 addr (by simp)).2)
   refine ⟨effectF.1.trans sync.frozenFrame,?_,?_,?_,?_⟩
   · rw [effectV.1]
     have frames := congrArg Frame.buffers sync.variantFrame
     exact frames
   · intro addr member
     obtain ⟨memF,initF⟩ := effectF.2.2.2.2.1 addr (by simp)
     obtain ⟨memory,initialized⟩ := sync.memory addr member
     exact ⟨memF.trans (memory.trans (congrFun memV addr).symm),initF.trans (initialized.trans (congrFun initV addr).symm)⟩
   · rw [memV,Helpers.interface.contract,←input_contract_eq]
     exact sync.contract
   · simpa only [Callee.PoolsReady,S4Shape.V2.PoolsReady,Projection.frame,Frame.buffer,SInline.constants_eq,S4Shape.V2.constants_eq,effectV.1,memV,initV,
       PrivateProjection.config,Projection.config,PrivateProjection.state] using sync.pools

#print axioms after_read
end SInline.ScanCallResources
