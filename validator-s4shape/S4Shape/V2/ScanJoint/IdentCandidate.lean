import S4Shape.V2.ScanJoint.IdentCode
import S4Shape.V2.ScanJoint.Commit
import Validator.Showcase.LexerCore.ScanIdentPunct.Candidate

-- @ref LLP 0002.003#118-s4-the-route — join actual identifier assignments to the shared candidate boundary without a second scan simulation.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem assign_formals (name : Name)
    (formal : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ assignKeep := by
  simp only [Scan.scan_params,paramNames,List.flatMap_cons,List.flatMap_nil,List.cons_append,
    List.nil_append,List.append_assoc,List.mem_cons,List.mem_nil_iff,or_false] at formal
  rcases formal with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [assignKeep,ScanSplit.IdentPunct.postRO,ScanSplit.IdentPunct.extra,Scan.scanReadonly]

theorem assigned_candidate (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (sync : Sync o f v b.current b.cursor)
    (carryF : Inputs f (carry byte b.cursor o.finish (b.cursor-b.current.base+1)))
    (carryV : Inputs v (carry byte b.cursor o.finish (b.cursor-b.current.base+1)))
    (inputF : Inputs f [("$assignmentRhs72",u64 next)])
    (inputV : Inputs v [("$ifResult66",u64 next)])
    (advance : b.cursor < next) (bound : next ≤ o.finish)
    (todoF : f.todo = .stmt (identAssign false) :: commitRest false o b)
    (todoV : v.todo = .stmt (identAssign true) :: commitRest true o b) :
    ∃ c : CandidatePoint o b r, PairedPath o f v c.frozen c.variant := by
  obtain ⟨outF,execF,readsF⟩ := ident_assign_certificate false next
  obtain ⟨outV,execV,readsV⟩ := ident_assign_certificate true next
  obtain ⟨t,pathF,liveF,frameF,localF,agreeF,todoT⟩ := ScanValues.Lockstep.scalar_path
    (p := lexerS3) (a := o.af) sync.frozenLive (Simple.agrees_of_inputs inputF) todoF execF
  obtain ⟨u,pathV,liveV,frameV,localV,agreeV,todoU⟩ := ScanValues.Lockstep.scalar_path
    (p := shapeProgram) (a := o.av) sync.variantLive (Simple.agrees_of_inputs inputV) todoV execV
  have effectF := effect_of_local sync.frozenLive frameF pathF.callers (localF.restrict assign_formals)
  have effectV := effect_of_local sync.variantLive frameV pathV.callers
    (localV.restrict (by intro name formal; apply assign_formals name; rwa [ScanProgress.params_eq] at formal))
  have paired := paired_read pathF pathV effectF effectV
  have outputsF := inputs_of_agrees agreeF readsF
  have outputsV := inputs_of_agrees agreeV readsV
  have keepF (name : Name) (member : name ∈ assignKeep) :
      t.frame.read t.state name = f.frame.read f.state name := by
    rw [frameF]; exact localF.2.2.2.2.2 name member
  have keepV (name : Name) (member : name ∈ assignKeep) :
      u.frame.read u.state name = v.frame.read v.state name := by
    rw [frameV]; exact localV.2.2.2.2.2 name member
  have base : b.current.base = o.initial.base := sync.frozenInv.2.2.2.2.2.2.2.2.2.1
  have carriedF : Inputs f (ScanSplit.IdentPunct.carry byte b.cursor o.finish (b.cursor-o.initial.base+1)) := by
    change Inputs f (carry byte b.cursor o.finish (b.cursor-o.initial.base+1))
    rw [← base]
    exact carryF
  have initialBounds : o.initial.depth ≤ o.start ∧ o.initial.base ≤ o.start :=
    ⟨o.ready.2.2.2.2.2.2.2.2.1,o.ready.2.2.2.2.2.1⟩
  have candidate := ScanSplit.IdentPunct.candidate_local o.af f t o.initial b.current
    o.start o.finish b.cursor next o.available 1 b.current.depth byte sync.frozenInv sync.flags.1
    initialBounds liveF frameF (localF.restrict (by intro name member; exact List.mem_append_left _ member))
    carriedF (by
      intro nv member
      simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl
      · exact outputsF _ (by simp)
      · exact outputsF _ (by simp)
      · exact (keepF "s@1319.depth" (by simp [assignKeep])).trans
          (frozen_state_inputs sync ("s@1319.depth",u64 b.current.depth) (by simp [LexState.values])))
    advance bound (by omega) (by omega)
  have carriedV := ScanSplit.IdentPunct.inputs_local carryV frameV localV (by
    intro nv member
    simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;>
      simp [assignKeep,ScanSplit.IdentPunct.postRO,ScanSplit.IdentPunct.extra,Scan.scanReadonly])
  have stateV : Inputs u (b.current.values "s@1319") := by
    intro nv member
    exact (keepV nv.1 (assign_formals _ (state_formal _ nv member))).trans
      (variant_state_inputs sync nv (List.mem_append_left _ member))
  have inputsV : Inputs u (({b.current with depth := b.current.depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next b.cursor o.finish 1 (b.cursor-o.initial.base+1)) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact stateV nv member
    · simp only [ScanSplit.Commit.extras,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl
      · exact outputsV _ (by simp)
      · exact carriedV _ (by simp [carry])
      · exact outputsV _ (by simp)
      · exact carriedV _ (by simp [carry])
      · simpa only [base] using carriedV ("bad_col@1360",u32 (b.cursor-b.current.base+1)) (by simp [carry])
  exact ⟨⟨f,v,sync,t,u,next,1,b.current.depth,candidate,
    effectF.allow_mutable (by simp),effectV.allow_mutable (by simp),inputsV,todoT,todoU⟩,paired⟩

#print axioms assigned_candidate
end S4Shape.V2.ScanJoint.Identifier
