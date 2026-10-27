import SInline.ScanColorPost
import S4Shape.V2.ScanJoint.ColorCounter

-- @ref LLP 0002.003#118-s4-the-route — reuse the finite color count certificates and retain one full read-only path for frame extension.
namespace SInline.ScanColorCounter
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2
open ScanJoint
open ScanJoint.Quoted
open ScanJoint.Quoted.Color
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Point {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry} {startF startV : Config}
    {q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)} (pp : ScanColorPost.Point q) where
  frozen : Config
  variant : Config
  path : PairedPath o q.frozen (Projection.config shapeScan.locals.length q.actual) frozen variant
  invariant : ScanInvariant o.af frozen o.initial b.logical.current o.start o.finish pp.next o.available
  frozenEffect : Effect LaserFragment.fn_934 q.frozen frozen (fun _ => False)
  variantEffect : Effect shapeScan (Projection.config shapeScan.locals.length q.actual) variant (fun _ => False)
  frozenRead : ReadEffect keep q.frozen.frame q.frozen.state frozen.state
  variantRead : ReadEffect keep (Projection.config shapeScan.locals.length q.actual).frame q.actual.state variant.state
  frozenKnown : Inputs frozen (coordinates b.logical.cursor pp.next o.finish o.initial.base)
  variantKnown : Inputs variant (coordinates b.logical.cursor pp.next o.finish o.initial.base)
  frozenAgrees : Agrees frozen.frame frozen.state (countOut false b.logical.cursor pp.next o.finish (pp.next-b.logical.cursor-1))
  variantAgrees : Agrees variant.frame variant.state (countOut true b.logical.cursor pp.next o.finish (pp.next-b.logical.cursor-1))
  frozenTodo : frozen.todo = .stmt (refuse false) :: .stmt (kindCode false) :: Identifier.commitRest false o b.logical
  variantTodo : variant.todo = .stmt (refuse true) :: .stmt (kindCode true) :: ScanNondash.commitRest o entry b

theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)) (pp : ScanColorPost.Point q) :
    Nonempty (Point pp) := by
  have relation : pp.next = b.logical.cursor+(pp.next-b.logical.cursor-1)+1 := by have := pp.lower;  omega
  have small : pp.next ≤ 16777214 := by
    have := pp.upper; have := q.sync.finish_bound; have : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1; omega
  let restF := .stmt (kindCode false) :: Identifier.commitRest false o b.logical
  let restV := .stmt (kindCode true) :: ScanNondash.commitRest o entry b
  let afterF := Stmt.seq (.seq (countSet false) (refuse false)) (kindCode false)
  let afterV := Stmt.seq (.seq (countSet true) (refuse true)) (kindCode true)
  let f0 := {pp.frozen with todo := .stmt (countInit false) :: .stmt afterF :: Identifier.commitRest false o b.logical}
  let v0 := {pp.variant with todo := .stmt (countInit true) :: .stmt afterV :: ScanNondash.commitRest o entry b}
  have p0 : PairedPath o pp.frozen pp.variant f0 v0 := seq_pair o pp.frozen pp.variant
    (pp.frozenTodo.trans (congrArg (fun stmt => Task.stmt stmt :: Identifier.commitRest false o b.logical) (post_shape false)))
    (pp.variantTodo.trans (congrArg (fun stmt => Task.stmt stmt :: ScanNondash.commitRest o entry b) (post_shape true)))
  have liveF := Split.live_after q.sync.frozenLive pp.frozenEffect
  have liveV := Split.live_after (Projection.scan_live q.actual q.live) pp.variantEffect
  obtain ⟨f,p1,liveF1,frameF,localF,agreeF,todoF⟩ := control_path
    (p := lexerS3) (a := o.af) (Split.live_todo liveF f0.todo) (Simple.agrees_of_inputs pp.frozenInput) rfl
    (count_init_certificate false b.logical.cursor pp.next o.finish (pp.next-b.logical.cursor-1) relation small)
  obtain ⟨v,p2,liveV1,frameV,localV,agreeV,todoV⟩ := control_path
    (p := shapeProgram) (a := o.av) (Split.live_todo liveV v0.todo) (Simple.agrees_of_inputs pp.variantInput) rfl
    (count_init_certificate true b.logical.cursor pp.next o.finish (pp.next-b.logical.cursor-1) relation small)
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
    (count_set_certificate false b.logical.cursor pp.next o.finish (pp.next-b.logical.cursor-1) relation small)
  obtain ⟨u,p6,_,frameU,localU,agreeU,todoU⟩ := control_path
    (p := shapeProgram) (a := o.av) (Split.live_todo liveV1 v4.todo) agreeV rfl
    (count_set_certificate true b.logical.cursor pp.next o.finish (pp.next-b.logical.cursor-1) relation small)
  have effT := effect_of_local (Split.live_todo liveF1 f4.todo) frameT p5.callers (localT.restrict names)
  have effU := effect_of_local (Split.live_todo liveV1 v4.todo) frameU p6.callers
    (localU.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have setPath := paired_read p5 p6 effT effU
  have prefix_ := p0.trans (initPath.trans (p3.trans (p4.trans setPath)))
  have invF := Scan.invariant_of_local pp.invariant frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
  have invT := Scan.invariant_of_local invF frameT (localT.restrict (fun _ h => List.mem_append_left _ h))
  have knownF := coordinates_after pp.frozenKnown frameF localF
  have knownV := coordinates_after pp.variantKnown frameV localV
  have keepSmall : ∀ name ∈ keep, name ∈ postKeep := by
    intro name member
    simp only [keep,ScanSplit.Quoted.quoteKeep,List.mem_append] at member
    rcases member with member | member
    · exact List.mem_append_left _ (List.mem_append_left _ member)
    · exact List.mem_append_right _ member
  have totalLocalF := localF.trans (by simpa only [frameF] using localT)
  have totalLocalV := localV.trans (by simpa only [frameV] using localU)
  have readF := pp.frozenRead.trans (ReadEffect.localUpdate (by
    simpa only [pp.path.frozen.frame] using totalLocalF.restrict keepSmall))
  have readV := pp.variantRead.trans (ReadEffect.localUpdate (by
    simpa only [pp.path.variant.frame] using totalLocalV.restrict keepSmall))
  exact ⟨⟨t,u,pp.path.trans prefix_,invT,
    pp.frozenEffect.trans (effF.trans effT),pp.variantEffect.trans (effV.trans effU),readF,readV,
    coordinates_after knownF frameT localT,coordinates_after knownV frameU localU,agreeT,agreeU,todoT,todoU⟩⟩

#print axioms run
end SInline.ScanColorCounter
