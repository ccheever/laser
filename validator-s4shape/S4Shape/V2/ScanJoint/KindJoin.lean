import S4Shape.V2.ScanJoint.ColorCounter

-- @ref LLP 0002.003#118-s4-the-route — reuse one scalar token-kind and emit join for read-only quoted routes.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint Header)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem extras_of_coordinates (known : Inputs f (Quoted.Color.coordinates begin next finish base))
    (kind : f.frame.read f.state "kind@1773" = .ok (u32 code)) :
    Inputs f (ScanSplit.Commit.extras next begin finish code (begin-base+1)) := by
  intro nv member
  simp only [ScanSplit.Commit.extras,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl
  all_goals first | exact kind | exact known _ (by simp [Quoted.Color.coordinates])

theorem kind_join (emit : EmitRefines) (emits : EmitCalls)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (sync : ScanProgress.Sync o beforeF beforeV b.current b.cursor)
    (effectF : Effect LaserFragment.fn_934 beforeF f (fun _ => False))
    (effectV : Effect shapeScan beforeV v (fun _ => False))
    (inv : ScanInvariant o.af f o.initial b.current o.start o.finish next o.available)
    (knownF : Inputs f (Quoted.Color.coordinates b.cursor next o.finish o.initial.base))
    (knownV : Inputs v (Quoted.Color.coordinates b.cursor next o.finish o.initial.base))
    (advance : b.cursor < next) (bound : next ≤ o.finish) (codeBound : code ≤ 41)
    (todoF : f.todo = .stmt codeF :: Identifier.commitRest false o b)
    (todoV : v.todo = .stmt codeV :: Identifier.commitRest true o b)
    (runF : pureExec LaserFragment.fn_934.locals Quoted.Color.postKeep [] codeF = .ok (outF,.normal))
    (runV : pureExec shapeScan.locals Quoted.Color.postKeep [] codeV = .ok (outV,.normal))
    (kindF : Symbolic.read outF "kind@1773" = .ok (u32 code))
    (kindV : Symbolic.read outV "kind@1773" = .ok (u32 code)) :
    ∃ h : Header o, PairedPath o f v h.frozen h.variant ∧ b.cursor < h.cursor := by
  have liveF := Split.live_after sync.frozenLive effectF
  have liveV := Split.live_after sync.variantLive effectV
  obtain ⟨t,pf,_,frameF,localF,agreeF,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) liveF
    (show Symbolic.Agrees f.frame f.state [] from by intro name value h; contradiction) todoF runF
  obtain ⟨u,pv,_,frameV,localV,agreeV,todoU⟩ := control_path
    (p := shapeProgram) (a := o.av) liveV
    (show Symbolic.Agrees v.frame v.state [] from by intro name value h; contradiction) todoV runV
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ Quoted.Color.postKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effF := effect_of_local liveF frameF pf.callers (localF.restrict names)
  have effV := effect_of_local liveV frameV pv.callers
    (localV.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have invT := Scan.invariant_of_local inv frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
  obtain ⟨candidate,atF,atV⟩ := candidate_of_effect o b r sync (effectF.trans effF) (effectV.trans effV) invT
    (extras_of_coordinates (Quoted.Color.coordinates_after knownF frameF localF) (agreeF _ _ kindF))
    (extras_of_coordinates (Quoted.Color.coordinates_after knownV frameV localV) (agreeV _ _ kindV))
    advance bound codeBound todoT todoU
  obtain ⟨h,committed,larger⟩ := commit_pair emit emits o b r candidate
  rw [atF,atV] at committed
  exact ⟨h,(paired_read pf pv effF effV).trans committed,larger⟩

#print axioms kind_join
end S4Shape.V2.ScanJoint
