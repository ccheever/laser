import SInline.ScanQuotedFacts
import S4Shape.V2.ScanJoint.ColorPrefix

-- @ref LLP 0002.003#118-s4-the-route — reuse color initialization and the existing joint hex-loop induction against the inline continuation.
namespace SInline.ScanColorPrefix
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2
open ScanJoint
open ScanJoint.Quoted
open ScanJoint.Quoted.Color
set_option maxRecDepth 1000000
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem arm_unchanged : ScanCode.rewrite (arm true .color) = arm true .color := by rfl

structure Point {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry} {startF startV : Config}
    (q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)) where
  frozen : Config
  variant : Config
  next : Nat
  path : PairedPath o q.frozen (Projection.config shapeScan.locals.length q.actual) frozen variant
  facts : Facts o frozen variant next o.finish
  lower : b.logical.cursor+1 ≤ next
  upper : next ≤ o.finish
  frozenRead : ReadEffect keep q.frozen.frame q.frozen.state frozen.state
  variantRead : ReadEffect keep (Projection.config shapeScan.locals.length q.actual).frame (Projection.config shapeScan.locals.length q.actual).state variant.state
  frozenTodo : frozen.todo = .stmt ScanSplit.Quoted.colorCapture :: .stmt ScanSplit.Quoted.colorGuard ::
    .stmt (ScanSplit.Quoted.right ScanSplit.Quoted.colorArm) :: Identifier.commitRest false o b.logical
  variantTodo : variant.todo = .stmt capture :: .stmt guard :: .stmt post :: ScanNondash.commitRest o entry b

theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)) : Nonempty (Point q) := by
  have targetTodo : (Projection.config shapeScan.locals.length q.actual).todo = .stmt (arm true .color) :: ScanNondash.commitRest o entry b := by
    change q.actual.todo = _
    simpa only [arm_unchanged] using q.actualTodo
  let afterInitF := Stmt.seq (.seq ScanSplit.Quoted.colorLoop ScanSplit.Quoted.colorCapture) ScanSplit.Quoted.colorGuard
  let afterInitV := Stmt.seq (.seq loop capture) guard
  let postRestF := .stmt (ScanSplit.Quoted.right ScanSplit.Quoted.colorArm) :: Identifier.commitRest false o b.logical
  let postRestV := .stmt post :: ScanNondash.commitRest o entry b
  let f0 := {q.frozen with todo := .stmt (.seq ScanSplit.Quoted.colorInit afterInitF) :: postRestF}
  let v0 := {(Projection.config shapeScan.locals.length q.actual) with todo := .stmt (.seq init afterInitV) :: postRestV}
  have p0 : PairedPath o q.frozen (Projection.config shapeScan.locals.length q.actual) f0 v0 := seq_pair o q.frozen (Projection.config shapeScan.locals.length q.actual)
    (q.frozenTodo.trans (congrArg (fun stmt => Task.stmt stmt :: Identifier.commitRest false o b.logical)
      ScanSplit.Quoted.color_arm_shape))
    (targetTodo.trans (congrArg (fun stmt => Task.stmt stmt :: ScanNondash.commitRest o entry b) arm_shape))
  let f1 := {q.frozen with todo := .stmt ScanSplit.Quoted.colorInit :: .stmt afterInitF :: postRestF}
  let v1 := {(Projection.config shapeScan.locals.length q.actual) with todo := .stmt init :: .stmt afterInitV :: postRestV}
  have p1 : PairedPath o f0 v0 f1 v1 := seq_pair o f0 v0 rfl rfl
  have hn : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1
  have hnV : o.av.n ≤ 16777214 := by simpa only [o.same.2.2.2.2.1] using hn
  have bound := q.sync.finish_bound
  have boundV : o.finish ≤ o.av.n := by simpa only [o.same.2.2.2.2.1] using bound
  have runF := ScanSplit.Quoted.color_init_run (a := o.af) (pos := b.logical.cursor) (finish := o.finish)
    (fetch := Symbolic.byteFetch "b" o.af.source (o.af.n+64) q.frozen.state.mem) (by have := b.logical.inside; omega)
  obtain ⟨initOutV,runV,readV⟩ := init_certificate o.av (Projection.config shapeScan.locals.length q.actual).state.mem b.logical.cursor o.finish hnV b.logical.inside boundV
  obtain ⟨f,v,initPath,initFacts,frameF,frameV,readF,readV,agreeF,agreeV,todoF,todoV⟩ :=
    read_exec_pair ((ScanQuotedFacts.facts q.live q.sync).with_todo f1.todo v1.todo) rfl rfl runF runV
      (show Symbolic.read (ScanSplit.Quoted.colorInitEnv b.logical.cursor o.finish) "i@1393" = .ok (u64 (b.logical.cursor+1)) from rfl) readV
  let f2 := {f with todo := .stmt (.seq ScanSplit.Quoted.colorLoop ScanSplit.Quoted.colorCapture) :: .stmt ScanSplit.Quoted.colorGuard :: postRestF}
  let v2 := {v with todo := .stmt (.seq loop capture) :: .stmt guard :: postRestV}
  have p2 : PairedPath o f v f2 v2 := seq_pair o f v todoF todoV
  let f3 := {f with todo := .stmt ScanSplit.Quoted.colorLoop :: .stmt ScanSplit.Quoted.colorCapture :: .stmt ScanSplit.Quoted.colorGuard :: postRestF}
  let v3 := {v with todo := .stmt loop :: .stmt capture :: .stmt guard :: postRestV}
  have p3 : PairedPath o f2 v2 f3 v3 := seq_pair o f2 v2 rfl rfl
  obtain ⟨lf,lv,next,path,after,todoLF,todoLV,lower,upper,loopReadF,loopReadV⟩ := loop_pair
    (initFacts.with_todo f3.todo v3.todo) (by have := b.logical.inside; omega) bound rfl rfl
  have loopReadF' : ReadEffect keep q.frozen.frame f.state lf.state := by simpa only [frameF] using loopReadF
  have loopReadV' : ReadEffect keep (Projection.config shapeScan.locals.length q.actual).frame v.state lv.state := by simpa only [frameV] using loopReadV
  exact ⟨⟨lf,lv,next,p0.trans (p1.trans (initPath.trans (p2.trans (p3.trans path)))),after,
    lower,upper,readF.trans loopReadF',readV.trans loopReadV',todoLF,todoLV⟩⟩

#print axioms run
end SInline.ScanColorPrefix
