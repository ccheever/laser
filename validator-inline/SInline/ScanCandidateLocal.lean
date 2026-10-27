import SInline.ScanCandidate
import SInline.MaskEffect
import S4Shape.V2.ScanJoint.Candidate

-- @ref LLP 0002.003#118-s4-the-route — lift a local cursor/depth token tail into the reused joint source candidate and actual enlarged scanner frame.
namespace SInline.ScanCandidateLocal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.ScanProgress (Sync Path)
open S4Shape.V2.ScanJoint.Identifier (carry)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem of_local (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (f v t u : Config) (live : LiveFrame inlineScan v)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (sync : Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) b.logical.current b.logical.cursor)
    (carryF : Inputs f (carry byte b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)))
    (carryV : Inputs v (carry byte b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)))
    (pathF : Path lexerS3 o.af f t) (pathV : Path inlineProgram o.av v u)
    (localF : LocalEffect f.frame ScanSplit.IdentPunct.postRO f.state t.state)
    (localV : LocalEffect v.frame ScanSplit.IdentPunct.postRO v.state u.state)
    (readsF : Inputs t [("i@1393",u64 next),("kind@1773",u32 kind),("s@1319.depth",u64 depth)])
    (readsV : Inputs u [("i@1393",u64 next),("kind@1773",u32 kind),("s@1319.depth",u64 depth)])
    (advance : b.logical.cursor < next) (bound : next ≤ o.finish) (kb : kind ≤ 41) (db : depth ≤ b.logical.current.depth+1)
    (todoF : t.todo = S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical) (todoV : u.todo = ScanNondash.commitRest o entry b) :
    ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o f v c.logical.frozen c.actual := by
  have protects (name : Name) (formal : name ∈ LaserFragment.fn_934.params.flatMap paramNames)
      (fixed : name ∉ ["s@1319.depth"]) : name ∈ ScanSplit.IdentPunct.postRO := by
    apply List.mem_append_left
    apply List.mem_filter.mpr
    exact ⟨Scan.scan_readonly ▸ formal,by simpa using fixed⟩
  have effectF : Effect LaserFragment.fn_934 f t (fun _ => False) ["s@1319.depth"] :=
    effect_of_local_except sync.frozenLive pathF.frame pathF.callers localF protects
  have effectV : Effect inlineScan v u (fun _ => False) ["s@1319.depth"] :=
    effect_of_local_except live pathV.frame pathV.callers localV
      (by intro name formal fixed; apply protects name; rwa [scan_params,S4Shape.V2.ScanProgress.params_eq] at formal; exact fixed)
  have liveU := live.after pathV.frame pathV.callers effectV.2.2.1 effectV.2.2.2.1
  have paired : ScanRelation.PairedPath o f v t u :=
    ⟨pathF,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes
      (effectV.weaken (fun _ h => h.elim))⟩
  have base : b.logical.current.base = o.initial.base := sync.frozenInv.2.2.2.2.2.2.2.2.2.1
  have carriedF : Inputs f (ScanSplit.IdentPunct.carry byte b.logical.cursor o.finish (b.logical.cursor-o.initial.base+1)) := by
    change Inputs f (carry byte b.logical.cursor o.finish (b.logical.cursor-o.initial.base+1))
    rw [← base]; exact carryF
  have initialBounds : o.initial.depth ≤ o.start ∧ o.initial.base ≤ o.start :=
    ⟨o.ready.2.2.2.2.2.2.2.2.1,o.ready.2.2.2.2.2.1⟩
  have candidate := ScanSplit.IdentPunct.candidate_local o.af f t o.initial b.logical.current
    o.start o.finish b.logical.cursor next o.available kind depth byte sync.frozenInv sync.flags.1
    initialBounds (Split.live_after sync.frozenLive effectF) pathF.frame localF carriedF readsF advance bound kb db
  have carriedV := ScanSplit.IdentPunct.inputs_local carryV pathV.frame localV (by
    intro nv member
    simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;>
      simp [ScanSplit.IdentPunct.postRO,ScanSplit.IdentPunct.extra,Scan.scanReadonly])
  have stateV : Inputs u (({b.logical.current with depth := depth} : LexState).values "s@1319") := by
    intro nv member
    simp only [LexState.values,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals first
      | exact readsV ("s@1319.depth",u64 depth) (by simp)
      | (rw [pathV.frame,localV.2.2.2.2.2 _ (by simp [ScanSplit.IdentPunct.postRO,ScanSplit.IdentPunct.extra,Scan.scanReadonly])]
         exact ProjectionObservations.reads _ _ _ _ live.distinct _ _
           (S4Shape.V2.ScanJoint.Identifier.variant_state_inputs sync _ (by simp [LexState.values])))
  have inputsV : Inputs u (({b.logical.current with depth := depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact stateV nv member
    · simp only [ScanSplit.Commit.extras,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl
      · exact readsV _ (by simp)
      · exact carriedV _ (by simp [carry])
      · exact readsV _ (by simp)
      · exact carriedV _ (by simp [carry])
      · simpa only [base] using carriedV ("bad_col@1360",u32 (b.logical.cursor-b.logical.current.base+1)) (by simp [carry])
  have masked := MaskEffect.effect S4Shape.V2.shapeScan inlineScan entry.state v u (fun _ => False) ["s@1319.depth"]
    scan_params scan_original_locals ScanProjection.parameter_declarations live effectV
  have declared : ∀ nv ∈ (({b.logical.current with depth := depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)),
      nv.1 ∈ S4Shape.V2.shapeScan.locals.map (·.name) := by
    intro nv member
    simp only [LexState.values,ScanSplit.Commit.extras,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl | rfl) <;> (dsimp only; decide +kernel)
  have projectedInputs : Inputs (ScanRelation.shadow entry u (S4Shape.V2.ScanJoint.Identifier.commitRest true o b.logical))
      (({b.logical.current with depth := depth} : LexState).values "s@1319" ++
        ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)) := by
    intro nv member
    change (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u).frame.read
      (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u).state nv.1 = .ok nv.2
    rw [PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan u entry.state scan_original_locals
      liveU.shape liveU.distinct nv.1 (declared nv member)]
    exact inputsV nv member
  let logical : S4Shape.V2.ScanJoint.CandidatePoint o b.logical r.logical :=
    ⟨f,PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v,sync,t,
      ScanRelation.shadow entry u (S4Shape.V2.ScanJoint.Identifier.commitRest true o b.logical),next,kind,depth,candidate,
      effectF.allow_mutable (by simp [scanMutable]),masked.allow_mutable (by simp [scanMutable]),projectedInputs,todoF,rfl⟩
  let c : ScanCandidate.Point o entry b r := ⟨logical,u,rfl,todoV,liveU,
    cumulative.trans ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp [scanMutable]))⟩
  exact ⟨c,paired⟩

#print axioms of_local
end SInline.ScanCandidateLocal
