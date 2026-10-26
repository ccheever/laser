import S4Shape.V2.ScanJoint.Commit
import S4Shape.V2.ScanJoint.Failure
import Validator.Showcase.LexerCore.ScanDecimal.Stages

-- @ref LLP 0002.003#118-s4-the-route — retain the same candidate and return interfaces across an allocating read-only helper.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Sync BodyPoint LoadedPoint)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem candidate_of_effect (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (sync : Sync o f v b.current b.cursor)
    (effectF : Effect LaserFragment.fn_934 f t (fun _ => False))
    (effectV : Effect shapeScan v u (fun _ => False))
    (inv : ScanInvariant o.af t o.initial b.current o.start o.finish next o.available)
    (readsF : Inputs t (ScanSplit.Commit.extras next b.cursor o.finish kind (b.cursor-o.initial.base+1)))
    (readsV : Inputs u (ScanSplit.Commit.extras next b.cursor o.finish kind (b.cursor-o.initial.base+1)))
    (advance : b.cursor < next) (bound : next ≤ o.finish) (kb : kind ≤ 41)
    (todoF : t.todo = Identifier.commitRest false o b) (todoV : u.todo = Identifier.commitRest true o b) :
    ∃ c : CandidatePoint o b r, c.frozen = t ∧ c.variant = u := by
  have inputsF : Inputs t (b.current.values "s@1319" ++
      ScanSplit.Commit.extras next b.cursor o.finish kind (b.cursor-o.initial.base+1)) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact ScanDecimal.invariant_inputs inv nv (List.mem_append_left _ member)
    · exact readsF nv member
  have inputsV : Inputs u (b.current.values "s@1319" ++
      ScanSplit.Commit.extras next b.cursor o.finish kind (b.cursor-o.initial.base+1)) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact (effectV.2.2.2.2.2.2.2.1 nv.1
        (by rw [ScanProgress.params_eq]; exact Identifier.state_formal _ nv member) (by simp)).trans
        (Identifier.variant_state_inputs sync nv (List.mem_append_left _ member))
    · exact readsV nv member
  have initialBounds : o.initial.depth ≤ o.start ∧ o.initial.base ≤ o.start :=
    ⟨o.ready.2.2.2.2.2.2.2.2.1,o.ready.2.2.2.2.2.1⟩
  have prefix_ : TokenPrefix o.af t b.current.ntok := by
    rcases inv with ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,_⟩
    exact prefix_
  have candidate : ScanSplit.Candidate o.af f t o.initial b.current o.start o.finish
      b.cursor next o.available kind b.current.depth :=
    ⟨sync.frozenInv,sync.flags.1,initialBounds,Split.live_after sync.frozenLive effectF,
      inv.1,inv.2.1,inv.2.2.1,prefix_,advance,bound,kb,Nat.le_succ _,inputsF⟩
  exact ⟨⟨f,v,sync,t,u,next,kind,b.current.depth,candidate,
    effectF.allow_mutable (by simp),effectV.allow_mutable (by simp),inputsV,todoF,todoV⟩,rfl,rfl⟩

theorem finish_after_read_effects (sync : Sync o f v current cursor) (site : ScanValues.ReturnSite)
    (effectF : Effect LaserFragment.fn_934 f t (fun _ => False))
    (effectV : Effect shapeScan v u (fun _ => False))
    (todoF : t.todo = .stmt (ScanValues.subtree LaserFragment.fn_934.body site.path.toList) :: restF)
    (todoV : u.todo = .stmt (ScanValues.subtree shapeScan.body site.path.toList) :: restV) : Finished o t u := by
  have returnedF : ScanProgress.Returned t := by
    rw [ScanValues.frozen_return_site] at todoF
    exact ⟨[.lit (u32 site.code)],restF,[u32 site.code],todoF,rfl⟩
  have returnedV : ScanProgress.Returned u := by
    rw [ScanValues.literal_return_site] at todoV
    exact ⟨[.lit (u32 site.code)],restV,[u32 site.code],todoV,rfl⟩
  have complete := sync.variantEffect.trans
    ((effectV.weaken (fun _ h => False.elim h)).allow_mutable (by simp))
  refine ⟨⟨⟨site,⟨restF,todoF⟩,⟨restV,todoV⟩⟩,?_⟩,
    ScanMemory.RouteReplay.finish_of_read_effects sync returnedF returnedV effectF effectV,
    ScanMemory.CellEffect.of_effect complete⟩
  intro name member
  have formal := ScanValues.Replay.mutable_is_formal name member
  exact (effectF.2.2.2.2.2.2.2.1 name formal (by simp)).trans
    ((sync.formals name formal).trans (effectV.2.2.2.2.2.2.2.1 name
      (by rw [ScanProgress.params_eq]; exact formal) (by simp)).symm)

#print axioms candidate_of_effect
#print axioms finish_after_read_effects
end S4Shape.V2.ScanJoint
