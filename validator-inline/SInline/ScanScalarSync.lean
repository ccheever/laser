import SInline.ScanSync
import S4Shape.V2.ScanJoint.SitesEndpointResume

-- @ref LLP 0002.003#118-s4-the-route — rebuild the existing joint checkpoint after a read-only allocating helper returns to the enlarged caller frame.
namespace SInline.ScanScalarSync
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
 theorem after_call (o : ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan v)
    (sync : ScanProgress.Sync o f (PrivateProjection.config shapeScan.locals.length entry.state v) current cursor)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (effectF : Effect LaserFragment.fn_934 f t (fun _ => False)) (effectV : Effect inlineScan v u (fun _ => False))
    (immutableF : ImmutablePreserved lexerS3 o.af f.state.mem t.state.mem)
    (memory : S4Shape.PublicEqual (S4Shape.Public o.af) t u)
    (inv : ScanInvariant o.af t o.initial current o.start o.finish cursor o.available)
    (endRead : Inputs t [("end@1289",u64 o.finish)]) (cursorRead : Inputs u [("i@1393",u64 cursor)]) :
    ScanProgress.Sync o t (PrivateProjection.config shapeScan.locals.length entry.state u) current cursor := by
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      t.frame.read t.state name = u.frame.read u.state name := by
    intro name member
    exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((sync.formals name member).trans
        ((PrivateProjection.named_read shapeScan inlineScan v entry.state scan_original_locals
          live.shape live.distinct name (ScanProjection.parameter_declarations name member)).trans
          (effectV.2.2.2.2.2.2.2.1 name (by rw [scan_params,ScanProgress.params_eq]; exact member) (by simp)).symm))
  exact ScanSync.of_frozen o entry t u current cursor originFrame entryLive (Split.live_after live effectV)
    (Split.live_after sync.frozenLive effectF) inv sync.flags endRead
    (sync.frozenEffect.trans ((effectF.weaken (fun _ h => h.elim)).allow_mutable (by simp)))
    (immutable_trans sync.frozenImmutable immutableF)
    (cumulative.trans ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp))) formals cursorRead memory
#print axioms after_call
end SInline.ScanScalarSync
