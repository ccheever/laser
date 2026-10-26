import S4Shape.V2.ScanJoint.ColorAcceptTotal
import S4Shape.V2.ScanJoint.ColorAcceptPoint

-- @ref LLP 0002.003#118-s4-the-route — close the color arm in the same replay; only the string and template arms remain quoted hypotheses.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem post_of_accept (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .color (arm false .color) (arm true .color)) (pp : PostPoint q)
    (ap : AcceptPoint pp selected) :
    ∃ f v, PairedPath o pp.frozen pp.variant f v ∧ PostData pp f v := by
  cases selected
  · let f0 := {ap.frozen with todo := .stmt (kindCode false) :: Identifier.commitRest false o b}
    let v0 := {ap.variant with todo := .stmt (kindCode true) :: Identifier.commitRest true o b}
    have skipPath : PairedPath o ap.frozen ap.variant f0 v0 := todo_pair o ap.frozen ap.variant
      (by simp [step,perform,ap.frozenTodo,performStmt,f0,Pure.pure,Except.pure])
      (by simp [step,perform,ap.variantTodo,performStmt,v0,Pure.pure,Except.pure])
    have liveF := Split.live_after (Split.live_after q.sync.frozenLive pp.frozenEffect) ap.frozenEffect
    have liveV := Split.live_after (Split.live_after q.sync.variantLive pp.variantEffect) ap.variantEffect
    obtain ⟨outF,runF,kindF⟩ := kind_code_certificate false []
    obtain ⟨outV,runV,kindV⟩ := kind_code_certificate true []
    obtain ⟨f,pf,_,frameF,localF,agreeF,todoF⟩ := control_path
      (p := lexerS3) (a := o.af) (Split.live_todo liveF f0.todo)
      (show Symbolic.Agrees f0.frame f0.state [] from by intro name value h; contradiction) rfl runF
    obtain ⟨v,pv,_,frameV,localV,agreeV,todoV⟩ := control_path
      (p := shapeProgram) (a := o.av) (Split.live_todo liveV v0.todo)
      (show Symbolic.Agrees v0.frame v0.state [] from by intro name value h; contradiction) rfl runV
    have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ postKeep :=
      List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
    have effF := effect_of_local liveF frameF pf.callers (localF.restrict names)
    have effV := effect_of_local liveV frameV pv.callers
      (localV.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
    have inv := Scan.invariant_of_local ap.invariant frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
    exact ⟨f,v,ap.path.trans (skipPath.trans (paired_read pf pv effF effV)),
      ⟨ap.frozenEffect.trans effF,ap.variantEffect.trans effV,inv,
        coordinates_after ap.frozenKnown frameF localF,coordinates_after ap.variantKnown frameV localV,
        Or.inr ⟨agreeF _ _ kindF,agreeV _ _ kindV,todoF,todoV⟩⟩⟩
  · exact ⟨ap.frozen,ap.variant,ap.path,
      ⟨ap.frozenEffect,ap.variantEffect,ap.invariant,ap.frozenKnown,ap.variantKnown,
        Or.inl ⟨_,_,ap.frozenTodo,ap.variantTodo⟩⟩⟩

theorem valid_post : ValidCountPost := by
  intro o b r q pp valid
  obtain ⟨cp⟩ := counter_point o b r q pp
  have memF : cp.frozen.state.mem = pp.frozen.state.mem :=
    funext (fun a => (cp.frozenEffect.2.2.2.2.1 a (by simp)).1)
  have memV : cp.variant.state.mem = pp.variant.state.mem :=
    funext (fun a => (cp.variantEffect.2.2.2.2.1 a (by simp)).1)
  have limit := q.sync.finish_bound
  have upper := pp.upper
  have nbound : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1
  have equalN := o.same.2.2.2.2.1
  have bytes : byteAt o.af cp.frozen.state.mem pp.next = byteAt o.av cp.variant.state.mem pp.next := by
    rw [memF,memV]
    exact pp.facts.bytes pp.next (by omega)
  obtain ⟨selected,outF,outV,runF,runV,testF,testV⟩ := accept_certificates o.af o.av
    cp.frozen.state.mem cp.variant.state.mem b.cursor pp.next o.finish pp.count
    (by omega) (by omega) (by omega) bytes valid
  obtain ⟨ap⟩ := accept_point o b r q pp cp runF runV testF testV
  exact post_of_accept o b r q pp ap

theorem post_replay : PostReplay := post_of_valid_count valid_post

theorem color (emit : EmitRefines) (emits : EmitCalls) : ArmReplay .color := color_of_post emit emits post_replay

#print axioms post_replay
#print axioms color
end S4Shape.V2.ScanJoint.Quoted.Color

namespace S4Shape.V2.ScanJoint.Quoted
structure Remaining : Prop where
  stringLiteral : S4Shape.V2.EmitRefines → ArmReplay .stringLiteral
  template : S4Shape.V2.EmitRefines → ArmReplay .template

def Remaining.subrows (rows : Remaining) : Subrows :=
  ⟨rows.stringLiteral,rows.template,Color.post_replay⟩
end S4Shape.V2.ScanJoint.Quoted
