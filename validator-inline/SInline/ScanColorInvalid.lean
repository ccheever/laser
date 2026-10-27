import SInline.ScanColorAccept
import SInline.ScanPure

-- @ref LLP 0002.003#118-s4-the-route — invalid color counts take their local refusal under the inline frame.
namespace SInline.ScanColorInvalid
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2 ScanJoint ScanJoint.Quoted ScanJoint.Quoted.Color
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
 theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)) (cp : ScanColorPoint.Point q)
    (invalid : ¬ ValidCount cp.count) : Nonempty (ScanColorAccept.Point cp true) := by
  have small : cp.count ≤ 16777214 := by
    have := cp.upper; have := q.sync.finish_bound
    have : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1
    dsimp [ScanColorPoint.Point.count]; omega
  obtain ⟨outF,execF,testF⟩ := invalid_certificate false b.logical.cursor cp.next o.finish cp.count small invalid
  obtain ⟨outV,execV,testV⟩ := invalid_certificate true b.logical.cursor cp.next o.finish cp.count small invalid
  have liveF := Split.live_after q.sync.frozenLive cp.frozenEffect
  have liveV := Split.live_after q.live cp.actualEffect
  obtain ⟨f,pf,_,frameF,localF,agreeF,todoF⟩ := control_select_path (p := lexerS3) (a := o.af) liveF (Simple.agrees_of_inputs cp.frozenInput)
    (cp.frozenTodo.trans (congrArg (fun s => Task.stmt s :: .stmt (kindCode false) :: Identifier.commitRest false o b.logical) (refuse_shape false))) execF testF
  obtain ⟨v,pv,_,frameV,localV,agreeV,todoV⟩ := ScanPure.select (a := o.av) liveV (Simple.agrees_of_inputs cp.actualInput)
    (cp.actualTodo.trans (congrArg (fun s => Task.stmt (ScanCode.rewrite s) :: .stmt (kindCode true) :: ScanNondash.commitRest o entry b) (refuse_shape true))) execV testV
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ postKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effF := effect_of_local liveF frameF pf.callers (localF.restrict names)
  have effV := effect_of_local liveV frameV pv.callers
    (localV.restrict (by intro name member; apply names name; rwa [scan_params,ScanProgress.params_eq] at member))
  have inv := Scan.invariant_of_local cp.invariant frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
  exact ⟨⟨f,v,cp.path.trans (ScanTaskPair.read pf pv effF effV),inv,
    cp.frozenEffect.trans effF,cp.actualEffect.trans effV,
    coordinates_after cp.frozenKnown frameF localF,coordinates_after cp.actualKnown frameV localV,todoF,todoV⟩⟩

#print axioms run
end SInline.ScanColorInvalid
