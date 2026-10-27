import SInline.ScanColorSelect
import SInline.ScanCandidateEffect
import SInline.ScanFinishEffect
import SInline.ScanTokenRows

-- @ref LLP 0002.003#118-s4-the-route — close the color arm through its local refusal or the common cloned-emitter candidate.
namespace SInline.ScanColor
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2 ScanJoint ScanJoint.Quoted ScanJoint.Quoted.Color
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
 theorem execute (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)) :
    (∃ f v, ScanRelation.PairedPath o q.frozen q.actual f v ∧ ScanFinished.Finished o entry f v) ∨
      ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o q.frozen q.actual c.logical.frozen c.actual := by
  obtain ⟨cp⟩ := ScanColorPoint.run o entry b q
  obtain ⟨selected,⟨ap⟩⟩ := ScanColorSelect.run o entry b q cp
  cases selected with
  | true => exact Or.inl ⟨ap.frozen,ap.actual,ap.path,ScanFinishEffect.finish q.sync q.live q.effect
      ap.frozenEffect ap.actualEffect ⟨7,_,_,ap.frozenTodo,ap.actualTodo⟩⟩
  | false =>
    let f0 := {ap.frozen with todo := .stmt (kindCode false) :: Identifier.commitRest false o b.logical}
    let v0 := {ap.actual with todo := .stmt (kindCode true) :: ScanNondash.commitRest o entry b}
    have skips : ScanRelation.PairedPath o ap.frozen ap.actual f0 v0 := ScanTaskPair.pair o ap.frozen ap.actual
      (by simp [step,perform,ap.frozenTodo,performStmt,f0,Pure.pure,Except.pure])
      (by simp [step,perform,ap.actualTodo,performStmt,v0,Pure.pure,Except.pure])
    have liveF := Split.live_after q.sync.frozenLive ap.frozenEffect
    have liveV := Split.live_after q.live ap.actualEffect
    obtain ⟨outF,runF,kindF⟩ := kind_code_certificate false []
    obtain ⟨outV,runV,kindV⟩ := kind_code_certificate true []
    obtain ⟨f,pf,_,frameF,localF,agreeF,todoF⟩ := control_path (p := lexerS3) (a := o.af)
      (Split.live_todo liveF f0.todo) (show Symbolic.Agrees f0.frame f0.state [] from by intro name value h; contradiction) rfl runF
    obtain ⟨v,pv,_,frameV,localV,agreeV,todoV⟩ := ScanPure.path (a := o.av)
      (Split.live_todo liveV v0.todo) (show Symbolic.Agrees v0.frame v0.state [] from by intro name value h; contradiction) rfl runV
    have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ postKeep :=
      List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
    have effF := effect_of_local liveF frameF pf.callers (localF.restrict names)
    have effV := effect_of_local liveV frameV pv.callers
      (localV.restrict (by intro name member; apply names name; rwa [scan_params,ScanProgress.params_eq] at member))
    have inv := Scan.invariant_of_local ap.invariant frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
    obtain ⟨c,eqF,eqV⟩ := ScanCandidateEffect.candidate o entry b r q.live q.effect q.sync
      (ap.frozenEffect.trans effF) (ap.actualEffect.trans effV) inv
      (Color.extras_of_coordinates (coordinates_after ap.frozenKnown frameF localF) (agreeF _ _ kindF))
      (Color.extras_of_coordinates (coordinates_after ap.actualKnown frameV localV) (agreeV _ _ kindV))
      cp.lower cp.upper (by decide) todoF todoV
    exact Or.inr ⟨c,by simpa only [eqF,eqV] using ap.path.trans (skips.trans (ScanTaskPair.read pf pv effF effV))⟩
#print axioms execute
end SInline.ScanColor
