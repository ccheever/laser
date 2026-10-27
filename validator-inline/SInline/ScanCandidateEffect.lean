import SInline.ScanCandidate
import SInline.MaskEffect
import S4Shape.V2.ScanJoint.EffectCandidate

-- @ref LLP 0002.003#118-s4-the-route — adapt read-only token interiors to the existing joint candidate once, including allocating helper results.
namespace SInline.ScanCandidateEffect
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2
open ScanProgress (Sync)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem candidate (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (live : LiveFrame inlineScan v)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (sync : Sync o f (PrivateProjection.config shapeScan.locals.length entry.state v) b.logical.current b.logical.cursor)
    (effectF : Effect LaserFragment.fn_934 f t (fun _ => False))
    (effectV : Effect inlineScan v u (fun _ => False))
    (inv : ScanInvariant o.af t o.initial b.logical.current o.start o.finish next o.available)
    (readsF : Inputs t (ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)))
    (readsV : Inputs u (ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)))
    (advance : b.logical.cursor < next) (bound : next ≤ o.finish) (kb : kind ≤ 41)
    (todoF : t.todo = S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical) (todoV : u.todo = ScanNondash.commitRest o entry b) :
    ∃ c : ScanCandidate.Point o entry b r, c.logical.frozen = t ∧ c.actual = u := by
  have inputsF : Inputs t (b.logical.current.values "s@1319" ++
      ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact ScanDecimal.invariant_inputs inv nv (List.mem_append_left _ member)
    · exact readsF nv member
  have inputsV : Inputs u (b.logical.current.values "s@1319" ++
      ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact (effectV.2.2.2.2.2.2.2.1 nv.1
        (by rw [scan_params,ScanProgress.params_eq]; exact S4Shape.V2.ScanJoint.Identifier.state_formal _ nv member) (by simp)).trans
        (ProjectionObservations.reads _ _ _ _ live.distinct nv.1 nv.2
          (S4Shape.V2.ScanJoint.Identifier.variant_state_inputs sync nv (List.mem_append_left _ member)))
    · exact readsV nv member
  have initialBounds : o.initial.depth ≤ o.start ∧ o.initial.base ≤ o.start :=
    ⟨o.ready.2.2.2.2.2.2.2.2.1,o.ready.2.2.2.2.2.1⟩
  have prefix_ : TokenPrefix o.af t b.logical.current.ntok := by
    rcases inv with ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,_⟩
    exact prefix_
  have candidate : ScanSplit.Candidate o.af f t o.initial b.logical.current o.start o.finish
      b.logical.cursor next o.available kind b.logical.current.depth :=
    ⟨sync.frozenInv,sync.flags.1,initialBounds,Split.live_after sync.frozenLive effectF,
      inv.1,inv.2.1,inv.2.2.1,prefix_,advance,bound,kb,Nat.le_succ _,inputsF⟩
  have liveU := Split.live_after live effectV
  have masked := MaskEffect.effect shapeScan inlineScan entry.state v u (fun _ => False) []
    scan_params scan_original_locals ScanProjection.parameter_declarations live effectV
  have declared : ∀ nv ∈ (b.logical.current.values "s@1319" ++
      ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)),
      nv.1 ∈ shapeScan.locals.map (·.name) := by
    intro nv member
    simp only [LexState.values,ScanSplit.Commit.extras,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl | rfl) <;> (dsimp only; decide +kernel)
  have projectedInputs : Inputs (ScanRelation.shadow entry u (S4Shape.V2.ScanJoint.Identifier.commitRest true o b.logical))
      (b.logical.current.values "s@1319" ++ ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)) := by
    intro nv member
    change (PrivateProjection.config shapeScan.locals.length entry.state u).frame.read
      (PrivateProjection.config shapeScan.locals.length entry.state u).state nv.1 = .ok nv.2
    rw [PrivateProjection.named_read shapeScan inlineScan u entry.state scan_original_locals
      liveU.shape liveU.distinct nv.1 (declared nv member)]
    exact inputsV nv member
  let logical : S4Shape.V2.ScanJoint.CandidatePoint o b.logical r.logical :=
    ⟨f,PrivateProjection.config shapeScan.locals.length entry.state v,sync,t,
      ScanRelation.shadow entry u (S4Shape.V2.ScanJoint.Identifier.commitRest true o b.logical),next,kind,b.logical.current.depth,candidate,
      effectF.allow_mutable (by simp),masked.allow_mutable (by simp),projectedInputs,todoF,rfl⟩
  exact ⟨⟨logical,u,rfl,todoV,liveU,
    cumulative.trans ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp))⟩,rfl,rfl⟩

#print axioms candidate
end SInline.ScanCandidateEffect
