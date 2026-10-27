import SInline.ScanColorPoint
import SInline.ColorAtExec
import SInline.ScanTaskPair

-- @ref LLP 0002.003#118-s4-the-route — execute the existing color acceptance certificates under the extended inline scanner frame.
namespace SInline.ScanColorAccept
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2 ScanJoint ScanJoint.Quoted ScanJoint.Quoted.Color
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Point {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry}
    {q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)} (cp : ScanColorPoint.Point q) (selected : Bool) where
  frozen : Config
  actual : Config
  path : ScanRelation.PairedPath o q.frozen q.actual frozen actual
  invariant : ScanInvariant o.af frozen o.initial b.logical.current o.start o.finish cp.next o.available
  frozenEffect : Effect LaserFragment.fn_934 q.frozen frozen (fun _ => False)
  actualEffect : Effect inlineScan q.actual actual (fun _ => False)
  frozenKnown : Inputs frozen (coordinates b.logical.cursor cp.next o.finish o.initial.base)
  actualKnown : Inputs actual (coordinates b.logical.cursor cp.next o.finish o.initial.base)
  frozenTodo : frozen.todo = .stmt (if selected then .ret [.lit (u32 7)] else .skip) :: .stmt (kindCode false) :: Identifier.commitRest false o b.logical
  actualTodo : actual.todo = .stmt (if selected then .ret [.lit (u32 7)] else .skip) :: .stmt (kindCode true) :: ScanNondash.commitRest o entry b

 theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)) (cp : ScanColorPoint.Point q)
    (runF : CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom o.af cp.frozen.state.mem)
      LaserFragment.fn_934.locals postKeep CoreRules.Symbolic.noLengths
      (countOut false b.logical.cursor cp.next o.finish cp.count) (acceptPrep false) = .ok (outF,.normal))
    (runV : Symbolic.execControl (atAtom o.av cp.actual.state.mem) shapeScan.locals postKeep Symbolic.noLengths
      (countOut true b.logical.cursor cp.next o.finish cp.count) (acceptPrep true) = .ok (outV,.normal))
    (testF : CoreRules.Symbolic.eval outF CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool selected))
    (testV : Symbolic.eval outV Symbolic.noLengths (acceptCondition true) = .ok (.bool selected)) :
    Nonempty (Point cp selected) := by
  have liveF := Split.live_after q.sync.frozenLive cp.frozenEffect
  have liveV := Split.live_after q.live cp.actualEffect
  let restF := .stmt (kindCode false) :: Identifier.commitRest false o b.logical
  let restV := .stmt (kindCode true) :: ScanNondash.commitRest o entry b
  let beforeF := {cp.frozen with todo := .branch (acceptCondition false) (.ret [.lit (u32 7)]) .skip :: restF}
  let beforeV := {cp.actual with todo := .branch (acceptCondition true) (.ret [.lit (u32 7)]) .skip :: restV}
  obtain ⟨t,checkedF,frameF,readF,agreeF⟩ := ScanSplit.Quoted.color_at_exec o.af (helper_summaries o.af)
    beforeF o.initial b.logical.current o.start o.finish cp.next o.available
    (Split.live_todo liveF _) cp.invariant cp.frozenInput runF
  obtain ⟨u,checkedV,frameV,readV,agreeV,_⟩ := ColorAt.at_exec_sound beforeV (Split.live_todo liveV _) cp.source cp.distinctBuffers
    cp.actualInput (ColorAt.extend runV)
  have evalF : evalBool t.frame t.state (acceptCondition false) = .ok selected := by
    unfold evalBool
    rw [CoreRules.Symbolic.eval_sound agreeF (CoreRules.Symbolic.noLengths_sound _ _) _ _ testF]
    rfl
  have evalV : evalBool u.frame u.state (acceptCondition true) = .ok selected := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeV (Symbolic.noLengths_sound _ _) _ _ testV]
    rfl
  have pf := checked_select_path
    (cp.frozenTodo.trans (congrArg (fun s => Task.stmt s :: restF) (refuse_shape false))) checkedF frameF evalF
  have pv := checked_select_path
    (cp.actualTodo.trans (congrArg (fun s => Task.stmt s :: restV) (refuse_shape true))) checkedV frameV evalV
  have namesF (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ postKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effF := ScanValues.Lockstep.effect_of_alloc_read liveF frameF pf.callers (alloc_read_restrict readF namesF)
  have effV := ScanValues.Lockstep.effect_of_alloc_read liveV frameV pv.callers
    (alloc_read_restrict readV (by intro name member; apply namesF name; rwa [scan_params,ScanProgress.params_eq] at member))
  have inv := invariant_alloc_read cp.invariant frameF readF (fun _ h => List.mem_append_left _ h)
  exact ⟨⟨_,_,cp.path.trans (ScanTaskPair.read pf pv effF effV),inv,
    cp.frozenEffect.trans effF,cp.actualEffect.trans effV,
    coordinates_alloc cp.frozenKnown frameF readF,coordinates_alloc cp.actualKnown frameV readV,rfl,rfl⟩⟩

#print axioms run
end SInline.ScanColorAccept
