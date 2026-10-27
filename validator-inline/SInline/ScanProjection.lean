import SInline.EffectProjection
import SInline.RootPath
import S4Shape.V2.Scan.State
import S4Shape.V2.Prep.Footprints

/-!
[inferred] The old scanner Sync keeps its frozen resources and its one effect
component. Added clone homes are masked only in that logical state; original
parameters, cursor, bytes, pool views and allocation counters remain actual.
The target prefix that establishes the supplied facts remains a separate row.
-- @ref LLP 0002.003#118-s4-the-route — reuse V2's joint scanner relation rather than introduce a second invariant.
-/
namespace SInline.ScanProjection
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem parameter_declarations : ∀ n ∈ S4Shape.V2.shapeScan.params.flatMap paramNames,
    n ∈ S4Shape.V2.shapeScan.locals.map (·.name) := by decide +kernel

 theorem footprint (o : S4Shape.V2.ScanProgress.Origin) : WritableFootprint inlineProgram o.av
    (scanWrites o.af o.initial o.start o.finish) := by
   have sameTokens : TokenRange o.af o.initial.ntok (o.finish-o.start) =
       TokenRange o.av o.initial.ntok (o.finish-o.start) := by
     simp only [TokenRange,ByteRange,o.same.2.1]
   change WritableFootprint inlineProgram o.av (TokenRange o.af o.initial.ntok (o.finish-o.start))
   rw [sameTokens]
   obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,credit,room⟩ := o.ready
   apply token_writable_footprint
   have sameCapacity := o.same.2.2.2.2.2.1
   have ordered := credit.1
   have enough := credit.2
   omega

 theorem sync (o : S4Shape.V2.ScanProgress.Origin) (entry actual frozen template : Config) (current : LexState) (cursor : Nat)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry)
    (actualLive : LiveFrame inlineScan actual)
    (before : Sync o frozen template current cursor)
    (actualEffect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      frozen.frame.read frozen.state name = actual.frame.read actual.state name)
    (cursorRead : Inputs actual [("i@1393",u64 cursor)])
    (memory : S4Shape.PublicEqual (S4Shape.Public o.af) frozen actual) :
    Sync o frozen (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual) current cursor := by
   let projected := PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual
   have effect := EffectProjection.effect S4Shape.V2.shapeScan inlineScan entry actual
     (scanWrites o.af o.initial o.start o.finish) scanMutable scan_params scan_original_locals parameter_declarations entryLive actualEffect
   rw [←originFrame] at effect
   have initialContract : InputContract inlineProgram o.av entry.state.mem := by
     have prior := o.contract
     rw [originFrame] at prior
     rw [Ident.Primitive.interface.contract,←S4Shape.V2.input_contract_eq]
     exact prior
   have initialPools : S4Shape.Callee.PoolsReady inlineProgram o.av entry := by
     have prior := o.pools
     rw [originFrame] at prior
     exact prior
   have currentContract := contract_of_effect initialContract (by decide) (footprint o) actualEffect
   have currentPools := poolsReady_of_effect initialPools initialContract (footprint o) actualEffect
   have immutable := immutable_of_effect initialContract (footprint o) actualEffect
   refine ⟨before.frozenLive,PrivateProjection.live S4Shape.V2.shapeScan inlineScan actual entry.state rfl
       scan_results scan_original_locals actualLive,before.frozenInv,before.flags,before.endRead,before.frozenFrame,
     effect.1,before.frozenCallers,effect.2.1,?_,?_,memory,before.frozenEffect,effect,before.frozenImmutable,?_,?_,?_⟩
   · intro name member
     have declared : name ∈ S4Shape.V2.shapeScan.locals.map (·.name) :=
       parameter_declarations name (by exact member)
     exact (formals name member).trans (PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan actual entry.state
       scan_original_locals actualLive.shape actualLive.distinct name declared).symm
   · intro pair member
     rcases List.mem_singleton.mp member with rfl
     rw [PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan actual entry.state scan_original_locals
       actualLive.shape actualLive.distinct "i@1393" (by decide +kernel)]
     exact cursorRead ("i@1393",u64 cursor) (by simp)
   · simpa only [ImmutablePreserved,RootPath.regions,originFrame,Projection.config,PrivateProjection.config,PrivateProjection.state] using immutable
   · exact RootPath.old_contract currentContract
   · exact currentPools

#print axioms footprint
#print axioms sync
end SInline.ScanProjection
