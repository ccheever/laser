import S4Shape.V2.ScanJoint.IdentCandidate

-- @ref LLP 0002.003#118-s4-the-route — establish the shared commit boundary after actual scalar cursor/depth updates.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Sync BodyPoint LoadedPoint Path)
open Identifier (carry)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem candidate_of_local (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (sync : Sync o f v b.current b.cursor)
    (carryF : Inputs f (carry byte b.cursor o.finish (b.cursor-b.current.base+1)))
    (carryV : Inputs v (carry byte b.cursor o.finish (b.cursor-b.current.base+1)))
    (pathF : Path lexerS3 o.af f t) (pathV : Path shapeProgram o.av v u)
    (localF : LocalEffect f.frame ScanSplit.IdentPunct.postRO f.state t.state)
    (localV : LocalEffect v.frame ScanSplit.IdentPunct.postRO v.state u.state)
    (readsF : Inputs t [("i@1393",u64 next),("kind@1773",u32 kind),("s@1319.depth",u64 depth)])
    (readsV : Inputs u [("i@1393",u64 next),("kind@1773",u32 kind),("s@1319.depth",u64 depth)])
    (advance : b.cursor < next) (bound : next ≤ o.finish) (kb : kind ≤ 41) (db : depth ≤ b.current.depth+1)
    (todoF : t.todo = Identifier.commitRest false o b) (todoV : u.todo = Identifier.commitRest true o b) :
    ∃ c : CandidatePoint o b r, PairedPath o f v c.frozen c.variant := by
  have protects (name : Name) (formal : name ∈ LaserFragment.fn_934.params.flatMap paramNames)
      (fixed : name ∉ ["s@1319.depth"]) : name ∈ ScanSplit.IdentPunct.postRO := by
    apply List.mem_append_left
    apply List.mem_filter.mpr
    exact ⟨Scan.scan_readonly ▸ formal,by simpa using fixed⟩
  have effectF : Effect LaserFragment.fn_934 f t (fun _ => False) ["s@1319.depth"] :=
    effect_of_local_except sync.frozenLive pathF.frame pathF.callers localF protects
  have effectV : Effect shapeScan v u (fun _ => False) ["s@1319.depth"] :=
    effect_of_local_except sync.variantLive pathV.frame pathV.callers localV
      (by intro name formal fixed; apply protects name; rwa [ScanProgress.params_eq] at formal; exact fixed)
  have paired := paired_read pathF pathV effectF effectV
  have base : b.current.base = o.initial.base := sync.frozenInv.2.2.2.2.2.2.2.2.2.1
  have carriedF : Inputs f (ScanSplit.IdentPunct.carry byte b.cursor o.finish (b.cursor-o.initial.base+1)) := by
    change Inputs f (carry byte b.cursor o.finish (b.cursor-o.initial.base+1))
    rw [← base]; exact carryF
  have initialBounds : o.initial.depth ≤ o.start ∧ o.initial.base ≤ o.start :=
    ⟨o.ready.2.2.2.2.2.2.2.2.1,o.ready.2.2.2.2.2.1⟩
  have candidate := ScanSplit.IdentPunct.candidate_local o.af f t o.initial b.current
    o.start o.finish b.cursor next o.available kind depth byte sync.frozenInv sync.flags.1
    initialBounds (Split.live_after sync.frozenLive effectF) pathF.frame localF carriedF readsF advance bound kb db
  have carriedV := ScanSplit.IdentPunct.inputs_local carryV pathV.frame localV (by
    intro nv member
    simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;>
      simp [ScanSplit.IdentPunct.postRO,ScanSplit.IdentPunct.extra,Scan.scanReadonly])
  have stateV : Inputs u (({b.current with depth := depth} : LexState).values "s@1319") := by
    intro nv member
    simp only [LexState.values,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals first
      | exact readsV ("s@1319.depth",u64 depth) (by simp)
      | (rw [pathV.frame,localV.2.2.2.2.2 _ (by simp [ScanSplit.IdentPunct.postRO,ScanSplit.IdentPunct.extra,Scan.scanReadonly])]
         exact Identifier.variant_state_inputs sync _ (by simp [LexState.values]))
  have inputsV : Inputs u (({b.current with depth := depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next b.cursor o.finish kind (b.cursor-o.initial.base+1)) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact stateV nv member
    · simp only [ScanSplit.Commit.extras,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl
      · exact readsV _ (by simp)
      · exact carriedV _ (by simp [carry])
      · exact readsV _ (by simp)
      · exact carriedV _ (by simp [carry])
      · simpa only [base] using carriedV ("bad_col@1360",u32 (b.cursor-b.current.base+1)) (by simp [carry])
  exact ⟨⟨f,v,sync,t,u,next,kind,depth,candidate,
    effectF.allow_mutable (by simp [scanMutable]),effectV.allow_mutable (by simp [scanMutable]),inputsV,todoF,todoV⟩,paired⟩

#print axioms candidate_of_local
end S4Shape.V2.ScanJoint
