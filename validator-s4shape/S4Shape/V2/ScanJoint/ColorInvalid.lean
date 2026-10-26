import S4Shape.V2.ScanJoint.ColorInvalidCode
import S4Shape.V2.ScanJoint.ControlSelect

-- @ref LLP 0002.003#118-s4-the-route — an invalid color count reaches the same literal refusal in the single replay relation.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem invalid_post (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .color (arm false .color) (arm true .color)) (pp : PostPoint q)
    (invalid : ¬ ValidCount pp.count) :
    ∃ f v, PairedPath o pp.frozen pp.variant f v ∧ PostData pp f v := by
  obtain ⟨cp⟩ := counter_point o b r q pp
  have small : pp.count ≤ 16777214 := by
    have := pp.upper; have := q.sync.finish_bound
    have : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1
    dsimp [PostPoint.count]; omega
  obtain ⟨outF,execF,testF⟩ := invalid_certificate false b.cursor pp.next o.finish pp.count small invalid
  obtain ⟨outV,execV,testV⟩ := invalid_certificate true b.cursor pp.next o.finish pp.count small invalid
  have liveF := Split.live_after (Split.live_after q.sync.frozenLive pp.frozenEffect) cp.frozenEffect
  have liveV := Split.live_after (Split.live_after q.sync.variantLive pp.variantEffect) cp.variantEffect
  obtain ⟨f,pf,_,frameF,localF,agreeF,todoF⟩ := control_select_path (p := lexerS3) (a := o.af) liveF cp.frozenAgrees
    (cp.frozenTodo.trans (congrArg (fun s => Task.stmt s :: .stmt (kindCode false) :: Identifier.commitRest false o b) (refuse_shape false))) execF testF
  obtain ⟨v,pv,_,frameV,localV,agreeV,todoV⟩ := control_select_path (p := shapeProgram) (a := o.av) liveV cp.variantAgrees
    (cp.variantTodo.trans (congrArg (fun s => Task.stmt s :: .stmt (kindCode true) :: Identifier.commitRest true o b) (refuse_shape true))) execV testV
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ postKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effF := effect_of_local liveF frameF pf.callers (localF.restrict names)
  have effV := effect_of_local liveV frameV pv.callers
    (localV.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have inv := Scan.invariant_of_local cp.invariant frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
  exact ⟨f,v,cp.path.trans (paired_read pf pv effF effV),
    ⟨cp.frozenEffect.trans effF,cp.variantEffect.trans effV,inv,
      coordinates_after cp.frozenKnown frameF localF,coordinates_after cp.variantKnown frameV localV,
      Or.inl ⟨_,_,todoF,todoV⟩⟩⟩

def ValidCountPost : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .color (arm false .color) (arm true .color)) (pp : PostPoint q),
    ValidCount pp.count → ∃ f v, PairedPath o pp.frozen pp.variant f v ∧ PostData pp f v

theorem post_of_valid_count (row : ValidCountPost) : PostReplay := by
  intro o b r q pp
  by_cases valid : ValidCount pp.count
  · exact row o b r q pp valid
  · exact invalid_post o b r q pp valid

#print axioms invalid_post
#print axioms post_of_valid_count
end S4Shape.V2.ScanJoint.Quoted.Color
