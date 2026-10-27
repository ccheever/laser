import SInline.ScanCandidate
import SInline.MaskEffect
import SInline.PureRewrite
import SInline.CallerDeclarations
import S4Shape.V2.ScanJoint.IdentCandidate

-- @ref LLP 0002.003#118-s4-the-route — connect actual identifier result assignment to the existing source candidate and the shared cloned commit.
namespace SInline.ScanIdentAssign
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2 S4Shape.V2.ScanJoint.Identifier
open S4Shape.V2.ScanProgress (Sync)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem assign (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (r : ScanLoaded.Point o entry b) (f v : Config)
    (sync : Sync o f (PrivateProjection.config shapeScan.locals.length entry.state v) b.logical.current b.logical.cursor)
    (live : LiveFrame inlineScan v)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (carryF : Inputs f (carry byte b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)))
    (carryV : Inputs v (carry byte b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)))
    (inputF : Inputs f [("$assignmentRhs72",u64 next)])
    (inputV : Inputs v [("$ifResult66",u64 next)])
    (advance : b.logical.cursor < next) (bound : next ≤ o.finish)
    (todoF : f.todo = .stmt (identAssign false) :: commitRest false o b.logical)
    (todoV : v.todo = .stmt (ScanCode.rewrite (identAssign true)) :: ScanNondash.commitRest o entry b) :
    ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o f v c.logical.frozen c.actual := by
  obtain ⟨outF,execF,readsF⟩ := ident_assign_certificate false next
  obtain ⟨outV,execV,readsV⟩ := ident_assign_certificate true next
  obtain ⟨t,pathF,liveF,frameF,localF,agreeF,todoT⟩ := ScanValues.Lockstep.scalar_path
    (p := lexerS3) (a := o.af) sync.frozenLive (Simple.agrees_of_inputs inputF) todoF execF
  obtain ⟨u,pathV,liveV,frameV,localV,agreeV,todoU⟩ := ScanValues.Lockstep.scalar_path
    (p := inlineProgram) (a := o.av) live (Simple.agrees_of_inputs inputV) todoV
    (PureRewrite.extend ScanCode.rewrite (CodeContext.inline_homomorphic shapeProgram.functions)
      shapeScan.locals inlineScan.locals CallerDeclarations.scan assignKeep noLengths (identAssign true) _ _ _ execV)
  have effectF := effect_of_local sync.frozenLive frameF pathF.callers (localF.restrict assign_formals)
  have effectV := effect_of_local live frameV pathV.callers
    (localV.restrict (by intro name formal; apply assign_formals name; rwa [scan_params,ScanProgress.params_eq] at formal))
  have paired : ScanRelation.PairedPath o f v t u :=
    ⟨pathF,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩
  have outputsF := inputs_of_agrees agreeF readsF
  have outputsV := inputs_of_agrees agreeV readsV
  have keepF (name : Name) (member : name ∈ assignKeep) :
      t.frame.read t.state name = f.frame.read f.state name := by
    rw [frameF]; exact localF.2.2.2.2.2 name member
  have keepV (name : Name) (member : name ∈ assignKeep) :
      u.frame.read u.state name = v.frame.read v.state name := by
    rw [frameV]; exact localV.2.2.2.2.2 name member
  have base : b.logical.current.base = o.initial.base := sync.frozenInv.2.2.2.2.2.2.2.2.2.1
  have carriedF : Inputs f (ScanSplit.IdentPunct.carry byte b.logical.cursor o.finish (b.logical.cursor-o.initial.base+1)) := by
    change Inputs f (carry byte b.logical.cursor o.finish (b.logical.cursor-o.initial.base+1))
    rw [← base]
    exact carryF
  have initialBounds : o.initial.depth ≤ o.start ∧ o.initial.base ≤ o.start :=
    ⟨o.ready.2.2.2.2.2.2.2.2.1,o.ready.2.2.2.2.2.1⟩
  have candidate := ScanSplit.IdentPunct.candidate_local o.af f t o.initial b.logical.current
    o.start o.finish b.logical.cursor next o.available 1 b.logical.current.depth byte sync.frozenInv sync.flags.1
    initialBounds liveF frameF (localF.restrict (by intro name member; exact List.mem_append_left _ member))
    carriedF (by
      intro nv member
      simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl
      · exact outputsF _ (by simp)
      · exact outputsF _ (by simp)
      · exact (keepF "s@1319.depth" (by simp [assignKeep])).trans
          (frozen_state_inputs sync ("s@1319.depth",u64 b.logical.current.depth) (by simp [LexState.values])))
    advance bound (by omega) (by omega)
  have carriedV := ScanSplit.IdentPunct.inputs_local carryV frameV localV (by
    intro nv member
    simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;>
      simp [assignKeep,ScanSplit.IdentPunct.postRO,ScanSplit.IdentPunct.extra,Scan.scanReadonly])
  have stateV : Inputs u (b.logical.current.values "s@1319") := by
    intro nv member
    exact (keepV nv.1 (assign_formals _ (state_formal _ nv member))).trans
      (ProjectionObservations.reads shapeScan.locals.length v.frame entry.state v.state live.distinct nv.1 nv.2
        (variant_state_inputs sync nv (List.mem_append_left _ member)))
  have inputsV : Inputs u (({b.logical.current with depth := b.logical.current.depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next b.logical.cursor o.finish 1 (b.logical.cursor-o.initial.base+1)) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact stateV nv member
    · simp only [ScanSplit.Commit.extras,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl
      · exact outputsV _ (by simp)
      · exact carriedV _ (by simp [carry])
      · exact outputsV _ (by simp)
      · exact carriedV _ (by simp [carry])
      · simpa only [base] using carriedV ("bad_col@1360",u32 (b.logical.cursor-b.logical.current.base+1)) (by simp [carry])
  have masked := MaskEffect.effect shapeScan inlineScan entry.state v u (fun _ => False) []
    scan_params scan_original_locals ScanProjection.parameter_declarations live effectV
  have declared : ∀ nv ∈ (({b.logical.current with depth := b.logical.current.depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next b.logical.cursor o.finish 1 (b.logical.cursor-o.initial.base+1)),
      nv.1 ∈ shapeScan.locals.map (·.name) := by
    intro nv member
    simp only [LexState.values,ScanSplit.Commit.extras,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl | rfl) <;> (dsimp only; decide +kernel)
  have projectedInputs : Inputs (ScanRelation.shadow entry u (commitRest true o b.logical))
      (({b.logical.current with depth := b.logical.current.depth} : LexState).values "s@1319" ++
        ScanSplit.Commit.extras next b.logical.cursor o.finish 1 (b.logical.cursor-o.initial.base+1)) := by
    intro nv member
    change (PrivateProjection.config shapeScan.locals.length entry.state u).frame.read
      (PrivateProjection.config shapeScan.locals.length entry.state u).state nv.1 = .ok nv.2
    rw [PrivateProjection.named_read shapeScan inlineScan u entry.state scan_original_locals liveV.shape liveV.distinct nv.1 (declared nv member)]
    exact inputsV nv member
  let logical : S4Shape.V2.ScanJoint.CandidatePoint o b.logical r.logical :=
    ⟨f,PrivateProjection.config shapeScan.locals.length entry.state v,sync,t,
      ScanRelation.shadow entry u (commitRest true o b.logical),next,1,b.logical.current.depth,candidate,
      effectF.allow_mutable (by simp),masked.allow_mutable (by simp),projectedInputs,todoT,rfl⟩
  let c : ScanCandidate.Point o entry b r := ⟨logical,u,rfl,todoU,liveV,
    cumulative.trans ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp))⟩
  exact ⟨c,paired⟩

#print axioms assign
end SInline.ScanIdentAssign
