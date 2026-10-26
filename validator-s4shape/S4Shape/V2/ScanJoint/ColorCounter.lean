import S4Shape.V2.ScanJoint.ColorPostCuts
import S4Shape.V2.ScanJoint.ColorJoin

-- @ref LLP 0002.003#118-s4-the-route — execute both checked count prefixes before the common color refusal selector.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def PostPoint.count {o : ScanProgress.Origin} {b : BodyPoint o} {r : LoadedPoint o b}
    {q : Point o b r .color (arm false .color) (arm true .color)} (pp : PostPoint q) := pp.next-b.cursor-1

theorem coordinates_after (input : Inputs f (coordinates begin next finish base))
    (frame : t.frame = f.frame) (localEffect : LocalEffect f.frame postKeep f.state t.state) :
    Inputs t (coordinates begin next finish base) := by
  apply ScanSplit.Quoted.inputs_of_read input frame (ReadEffect.localUpdate localEffect)
  intro nv member
  simp only [coordinates,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl <;>
    simp [postKeep,ScanSplit.Quoted.routeKeep,Scan.scanKeep,Scan.scanReadonly]

structure CounterPoint {o : ScanProgress.Origin} {b : BodyPoint o} {r : LoadedPoint o b}
    {q : Point o b r .color (arm false .color) (arm true .color)} (pp : PostPoint q) where
  frozen : Config
  variant : Config
  path : PairedPath o pp.frozen pp.variant frozen variant
  invariant : ScanInvariant o.af frozen o.initial b.current o.start o.finish pp.next o.available
  frozenEffect : Effect LaserFragment.fn_934 pp.frozen frozen (fun _ => False)
  variantEffect : Effect shapeScan pp.variant variant (fun _ => False)
  frozenKnown : Inputs frozen (coordinates b.cursor pp.next o.finish o.initial.base)
  variantKnown : Inputs variant (coordinates b.cursor pp.next o.finish o.initial.base)
  frozenAgrees : Agrees frozen.frame frozen.state (countOut false b.cursor pp.next o.finish pp.count)
  variantAgrees : Agrees variant.frame variant.state (countOut true b.cursor pp.next o.finish pp.count)
  frozenTodo : frozen.todo = .stmt (refuse false) :: .stmt (kindCode false) :: Identifier.commitRest false o b
  variantTodo : variant.todo = .stmt (refuse true) :: .stmt (kindCode true) :: Identifier.commitRest true o b

theorem counter_point (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .color (arm false .color) (arm true .color)) (pp : PostPoint q) :
    Nonempty (CounterPoint pp) := by
  have relation : pp.next = b.cursor+pp.count+1 := by have := pp.lower; dsimp [PostPoint.count]; omega
  have small : pp.next ≤ 16777214 := by
    have := pp.upper; have := q.sync.finish_bound; have : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1; omega
  let restF := .stmt (kindCode false) :: Identifier.commitRest false o b
  let restV := .stmt (kindCode true) :: Identifier.commitRest true o b
  let afterF := Stmt.seq (.seq (countSet false) (refuse false)) (kindCode false)
  let afterV := Stmt.seq (.seq (countSet true) (refuse true)) (kindCode true)
  let f0 := {pp.frozen with todo := .stmt (countInit false) :: .stmt afterF :: Identifier.commitRest false o b}
  let v0 := {pp.variant with todo := .stmt (countInit true) :: .stmt afterV :: Identifier.commitRest true o b}
  have p0 : PairedPath o pp.frozen pp.variant f0 v0 := seq_pair o pp.frozen pp.variant
    (pp.frozenTodo.trans (congrArg (fun stmt => Task.stmt stmt :: Identifier.commitRest false o b) (post_shape false)))
    (pp.variantTodo.trans (congrArg (fun stmt => Task.stmt stmt :: Identifier.commitRest true o b) (post_shape true)))
  have liveF := Split.live_after q.sync.frozenLive pp.frozenEffect
  have liveV := Split.live_after q.sync.variantLive pp.variantEffect
  obtain ⟨f,p1,liveF1,frameF,localF,agreeF,todoF⟩ := control_path
    (p := lexerS3) (a := o.af) (Split.live_todo liveF f0.todo) (Simple.agrees_of_inputs pp.frozenInput) rfl
    (count_init_certificate false b.cursor pp.next o.finish pp.count relation small)
  obtain ⟨v,p2,liveV1,frameV,localV,agreeV,todoV⟩ := control_path
    (p := shapeProgram) (a := o.av) (Split.live_todo liveV v0.todo) (Simple.agrees_of_inputs pp.variantInput) rfl
    (count_init_certificate true b.cursor pp.next o.finish pp.count relation small)
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ postKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effF := effect_of_local liveF frameF p1.callers (localF.restrict names)
  have effV := effect_of_local liveV frameV p2.callers
    (localV.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have initPath := paired_read p1 p2 effF effV
  let f3 := {f with todo := .stmt (.seq (countSet false) (refuse false)) :: restF}
  let v3 := {v with todo := .stmt (.seq (countSet true) (refuse true)) :: restV}
  have p3 : PairedPath o f v f3 v3 := seq_pair o f v todoF todoV
  let f4 := {f with todo := .stmt (countSet false) :: .stmt (refuse false) :: restF}
  let v4 := {v with todo := .stmt (countSet true) :: .stmt (refuse true) :: restV}
  have p4 : PairedPath o f3 v3 f4 v4 := seq_pair o f3 v3 rfl rfl
  obtain ⟨t,p5,_,frameT,localT,agreeT,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) (Split.live_todo liveF1 f4.todo) agreeF rfl
    (count_set_certificate false b.cursor pp.next o.finish pp.count relation small)
  obtain ⟨u,p6,_,frameU,localU,agreeU,todoU⟩ := control_path
    (p := shapeProgram) (a := o.av) (Split.live_todo liveV1 v4.todo) agreeV rfl
    (count_set_certificate true b.cursor pp.next o.finish pp.count relation small)
  have effT := effect_of_local (Split.live_todo liveF1 f4.todo) frameT p5.callers (localT.restrict names)
  have effU := effect_of_local (Split.live_todo liveV1 v4.todo) frameU p6.callers
    (localU.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have setPath := paired_read p5 p6 effT effU
  have prefix_ := p0.trans (initPath.trans (p3.trans (p4.trans setPath)))
  have invF := Scan.invariant_of_local pp.invariant frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
  have invT := Scan.invariant_of_local invF frameT (localT.restrict (fun _ h => List.mem_append_left _ h))
  have knownF := coordinates_after pp.frozenKnown frameF localF
  have knownV := coordinates_after pp.variantKnown frameV localV
  exact ⟨⟨t,u,prefix_,invT,effF.trans effT,effV.trans effU,
    coordinates_after knownF frameT localT,coordinates_after knownV frameU localU,agreeT,agreeU,todoT,todoU⟩⟩

#print axioms counter_point
end S4Shape.V2.ScanJoint.Quoted.Color
