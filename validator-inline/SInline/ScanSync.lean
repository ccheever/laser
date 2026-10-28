import SInline.ScanResources

-- @ref LLP 0002.003#118-s4-the-route — construct the reused joint Sync from proved frozen facts and an actual inline cumulative effect.
namespace SInline.ScanSync
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem of_frozen (o : S4Shape.V2.ScanProgress.Origin) (entry frozen actual : Config) (current : LexState) (cursor : Nat)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (actualLive : LiveFrame inlineScan actual)
    (frozenLive : LiveFrame LaserFragment.fn_934 frozen)
    (invariant : ScanInvariant o.af frozen o.initial current o.start o.finish cursor o.available)
    (flags : ScanHeaderFlags o.initial current o.start cursor)
    (endRead : Inputs frozen [("end@1289",u64 o.finish)])
    (frozenEffect : Effect LaserFragment.fn_934 o.frozen frozen (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (frozenImmutable : ImmutablePreserved lexerS3 o.af o.frozen.state.mem frozen.state.mem)
    (actualEffect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      frozen.frame.read frozen.state name = actual.frame.read actual.state name)
    (cursorRead : Inputs actual [("i@1393",u64 cursor)])
    (memory : S4Shape.PublicEqual (S4Shape.Public o.af) frozen actual) :
    Sync o frozen (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual) current cursor := by
   have effect := EffectProjection.effect S4Shape.V2.shapeScan inlineScan entry actual
     (scanWrites o.af o.initial o.start o.finish) scanMutable scan_params scan_original_locals
     ScanProjection.parameter_declarations entryLive actualEffect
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
   have currentContract := contract_of_effect initialContract (by decide) (ScanProjection.footprint o) actualEffect
   have currentPools := poolsReady_of_effect initialPools initialContract (ScanProjection.footprint o) actualEffect
   have immutable := immutable_of_effect initialContract (ScanProjection.footprint o) actualEffect
   refine ⟨frozenLive,PrivateProjection.live S4Shape.V2.shapeScan inlineScan actual entry.state rfl
       scan_results scan_original_locals actualLive,invariant,flags,endRead,frozenEffect.1,
     effect.1,frozenEffect.2.1,effect.2.1,?_,?_,memory,frozenEffect,effect,frozenImmutable,?_,?_,?_⟩
   · intro name member
     exact (formals name member).trans (PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan actual entry.state
       scan_original_locals actualLive.shape actualLive.distinct name
       (ScanProjection.parameter_declarations name member)).symm
   · intro nv member
     rcases List.mem_singleton.mp member with rfl
     rw [PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan actual entry.state scan_original_locals
       actualLive.shape actualLive.distinct "i@1393" (by decide +kernel)]
     exact cursorRead ("i@1393",u64 cursor) (by simp)
   · simpa only [ImmutablePreserved,RootPath.regions,originFrame,Projection.config,PrivateProjection.config,PrivateProjection.state] using immutable
   · exact RootPath.old_contract currentContract
   · exact currentPools

#print axioms of_frozen
end SInline.ScanSync
