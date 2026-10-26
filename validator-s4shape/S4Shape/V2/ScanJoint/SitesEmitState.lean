import S4Shape.V2.ScanJoint.SitesEmitResources

-- @ref LLP 0002.003#118-s4-the-route — rebuild the unchanged joint scan relation after token writes from actual caller effects and synchronized live scalar values.
namespace S4Shape.V2.ScanJoint.Sites.Emit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem sync_after_token_effects (sync : ScanProgress.Sync o c d before oldCursor)
    (effectF : Effect LaserFragment.fn_934 c f (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (effectV : Effect shapeScan d v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (inv : ScanInvariant o.af f o.initial current o.start o.finish cursor o.available)
    (flags : ScanHeaderFlags o.initial current o.start cursor)
    (endRead : Inputs f [("end@1289",u64 o.finish)])
    (cursorRead : Inputs v [("i@1393",u64 cursor)])
    (memory : PublicEqual (Public o.af) f v)
    (immutableF : ImmutablePreserved lexerS3 o.af c.state.mem f.state.mem)
    (immutableV : ImmutablePreserved shapeProgram o.av d.state.mem v.state.mem)
    (contract : InputContract shapeProgram o.av v.state.mem) (pools : PoolsReady o.av v)
    (changedReads : ∀ name ∈ scanMutable, f.frame.read f.state name = v.frame.read v.state name) :
    ScanProgress.Sync o f v current cursor := by
  refine ⟨Split.live_after sync.frozenLive effectF,Split.live_after sync.variantLive effectV,
    inv,flags,endRead,effectF.1.trans sync.frozenFrame,effectV.1.trans sync.variantFrame,
    effectF.2.1.trans sync.frozenCallers,effectV.2.1.trans sync.variantCallers,?_,cursorRead,memory,
    sync.frozenEffect.trans effectF,sync.variantEffect.trans effectV,
    immutable_trans sync.frozenImmutable immutableF,immutable_trans sync.variantImmutable immutableV,contract,pools⟩
  intro name formal
  by_cases changed : name ∈ scanMutable
  · exact changedReads name changed
  · exact (effectF.2.2.2.2.2.2.2.1 name formal changed).trans
      ((sync.formals name formal).trans
        (effectV.2.2.2.2.2.2.2.1 name (by rw [ScanProgress.params_eq]; exact formal) changed).symm)

#print axioms sync_after_token_effects
end S4Shape.V2.ScanJoint.Sites.Emit
