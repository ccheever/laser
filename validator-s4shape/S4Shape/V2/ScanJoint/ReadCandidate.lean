import S4Shape.V2.ScanJoint.Commit
import Validator.Showcase.LexerCore.ScanDecimal.Transport

-- @ref LLP 0002.003#118-s4-the-route — a read-only numeric/string prefix can advance the cursor while retaining the shared commit interface.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Sync BodyPoint LoadedPoint Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem candidate_of_read (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (sync : Sync o f v b.current b.cursor)
    (pathF : Path lexerS3 o.af f t) (pathV : Path shapeProgram o.av v u)
    (readF : ReadEffect readonly f.frame f.state t.state)
    (readV : ReadEffect readonly v.frame v.state u.state)
    (names : ∀ name ∈ Scan.scanReadonly, name ∈ readonly)
    (readsF : Inputs t (ScanSplit.Commit.extras next b.cursor o.finish kind (b.cursor-o.initial.base+1)))
    (readsV : Inputs u (ScanSplit.Commit.extras next b.cursor o.finish kind (b.cursor-o.initial.base+1)))
    (advance : b.cursor < next) (bound : next ≤ o.finish) (kb : kind ≤ 41)
    (todoF : t.todo = Identifier.commitRest false o b) (todoV : u.todo = Identifier.commitRest true o b) :
    ∃ c : CandidatePoint o b r, PairedPath o f v c.frozen c.variant ∧ c.frozen = t ∧ c.variant = u := by
  have formalNames (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) :
      name ∈ readonly := names name (Scan.scan_readonly ▸ member)
  have effectF := effect_of_read sync.frozenLive pathF.frame pathF.callers
    ⟨readF.1.restrict formalNames,readF.2⟩
  have effectV := effect_of_read sync.variantLive pathV.frame pathV.callers
    ⟨readV.1.restrict (by intro name member; apply formalNames name; rwa [ScanProgress.params_eq] at member),readV.2⟩
  have paired := paired_read pathF pathV effectF effectV
  have cursorRead : t.frame.read t.state "i@1393" = .ok (u64 next) :=
    readsF ("i@1393",u64 next) (by simp [ScanSplit.Commit.extras])
  have inv := ScanDecimal.invariant_after_read sync.frozenInv pathF.frame readF names
    (Nat.le_of_lt advance) bound cursorRead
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
    · rw [pathV.frame]
      have keep : v.frame.read u.state nv.1 = v.frame.read v.state nv.1 :=
        readV.1.2.2.2.2.2 nv.1 (names nv.1 (ScanDecimal.values_names nv member))
      exact keep.trans (Identifier.variant_state_inputs sync nv (List.mem_append_left _ member))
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
    effectF.allow_mutable (by simp),effectV.allow_mutable (by simp),inputsV,todoF,todoV⟩,paired,rfl,rfl⟩

#print axioms candidate_of_read
end S4Shape.V2.ScanJoint
