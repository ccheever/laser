import SInline.ScanQuotedFacts
import S4Shape.V2.ScanJoint.StringSetup

-- @ref LLP 0002.003#118-s4-the-route — reuse the frozen and V2 string initializers and facts before lifting the existing joint loop.
namespace SInline.ScanStringSetup
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2
open ScanJoint
open ScanJoint.Quoted
open ScanJoint.Quoted.StringLiteral
set_option maxRecDepth 1000000
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem arm_unchanged : ScanCode.rewrite (arm true .stringLiteral) = arm true .stringLiteral := by rfl

structure Point {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry}
    {startF startV : Config}
    (q : ScanQuotedEntry.Point o entry b startF startV .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)) where
  frozen : Config
  variant : Config
  path : ScanJoint.PairedPath o q.frozen (Projection.config shapeScan.locals.length q.actual) frozen variant
  facts : Color.Facts o frozen variant (b.logical.cursor+1) o.finish
  frozenRead : ReadEffect Color.keep q.frozen.frame q.frozen.state frozen.state
  variantRead : ReadEffect Color.keep (Projection.config shapeScan.locals.length q.actual).frame q.actual.state variant.state
  closedF : frozen.frame.read frozen.state "closed@2835" = .ok (.bool false)
  closedV : variant.frame.read variant.state "closed@2835" = .ok (.bool false)
  frozenTodo : frozen.todo = .stmt (loop false) :: .stmt (after false) :: ScanJoint.Identifier.commitRest false o b.logical
  variantTodo : variant.todo = .stmt (loop true) :: .stmt (after true) :: ScanNondash.commitRest o entry b

theorem setup (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)) :
    Nonempty (Point q) := by
  let target0 := Projection.config shapeScan.locals.length q.actual
  have targetTodo : target0.todo = .stmt (arm true .stringLiteral) :: ScanNondash.commitRest o entry b := by
    change q.actual.todo = _
    simpa only [arm_unchanged] using q.actualTodo
  let tailF := Stmt.seq (.seq (closedInit false) (loop false)) (after false)
  let tailV := Stmt.seq (.seq (closedInit true) (loop true)) (after true)
  let f0 := {q.frozen with todo := .stmt (initialization false) :: .stmt tailF :: ScanJoint.Identifier.commitRest false o b.logical}
  let v0 := {target0 with todo := .stmt (initialization true) :: .stmt tailV :: ScanNondash.commitRest o entry b}
  have p0 : PairedPath o q.frozen target0 f0 v0 := seq_pair o q.frozen target0
    (q.frozenTodo.trans (congrArg (fun s => Task.stmt s :: ScanJoint.Identifier.commitRest false o b.logical) (arm_shape false)))
    (targetTodo.trans (congrArg (fun s => Task.stmt s :: ScanNondash.commitRest o entry b) (arm_shape true)))
  have hn : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1
  have hnV : o.av.n ≤ 16777214 := by simpa only [o.same.2.2.2.2.1] using hn
  have bound := q.sync.finish_bound
  have boundV : o.finish ≤ o.av.n := by simpa only [o.same.2.2.2.2.1] using bound
  have runF := ScanSplit.Quoted.quote_init_run (a := o.af) (pos := b.logical.cursor) (finish := o.finish)
    (fetch := Symbolic.byteFetch "b" o.af.source (o.af.n+64) q.frozen.state.mem) (by have := b.logical.inside; omega)
  obtain ⟨outV,runV,cursorV⟩ := init_certificate o.av target0.state.mem b.logical.cursor o.finish hnV b.logical.inside boundV
  obtain ⟨f,v,initPath,initFacts,frameF,frameV,readF,readV,agreeF,agreeV,todoF,todoV⟩ :=
    Color.read_exec_pair ((ScanQuotedFacts.facts q.live q.sync).with_todo f0.todo v0.todo) rfl rfl runF runV
      (show Symbolic.read (ScanSplit.Quoted.initEnv b.logical.cursor o.finish) "i@1393" = .ok (u64 (b.logical.cursor+1)) from rfl) cursorV
  let f1 := {f with todo := .stmt (.seq (closedInit false) (loop false)) :: .stmt (after false) :: ScanJoint.Identifier.commitRest false o b.logical}
  let v1 := {v with todo := .stmt (.seq (closedInit true) (loop true)) :: .stmt (after true) :: ScanNondash.commitRest o entry b}
  have p1 : PairedPath o f v f1 v1 := seq_pair o f v todoF todoV
  let f2 := {f with todo := .stmt (closedInit false) :: .stmt (loop false) :: .stmt (after false) :: ScanJoint.Identifier.commitRest false o b.logical}
  let v2 := {v with todo := .stmt (closedInit true) :: .stmt (loop true) :: .stmt (after true) :: ScanNondash.commitRest o entry b}
  have p2 : PairedPath o f1 v1 f2 v2 := seq_pair o f1 v1 rfl rfl
  have inputF : Inputs f2 (ScanSplit.Quoted.closedInput b.logical.cursor o.finish) := by
    apply inputs_of_agrees agreeF
    intro nv member
    simp only [ScanSplit.Quoted.closedInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl <;> rfl
  obtain ⟨closedOutV,closedRunV,closedV,nextV⟩ := closed_certificate o.av v.state.mem b.logical.cursor o.finish
  have closedRunF := ScanSplit.Quoted.quote_closed_run (a := o.af) (pos := b.logical.cursor) (finish := o.finish)
    (fetch := Symbolic.byteFetch "b" o.af.source (o.af.n+64) f.state.mem)
  obtain ⟨t,u,closedPath,closedFacts,frameT,frameU,readT,readU,agreeT,agreeU,todoT,todoU⟩ :=
    Color.read_exec_pair_env (initFacts.with_todo f2.todo v2.todo) inputF initFacts.variant.inputs rfl rfl
      closedRunF closedRunV
      (show Symbolic.read (ScanSplit.Quoted.closedEnv b.logical.cursor o.finish) "i@1393" = .ok (u64 (b.logical.cursor+1)) from rfl) nextV
  have readT' : ReadEffect Color.keep q.frozen.frame f.state t.state := by simpa only [frameF] using readT
  have readU' : ReadEffect Color.keep target0.frame v.state u.state := by simpa only [frameV] using readU
  exact ⟨⟨t,u,p0.trans (initPath.trans (p1.trans (p2.trans closedPath))),closedFacts,
    readF.trans readT',readV.trans readU',agreeT _ _ rfl,agreeU _ _ closedV,todoT,todoU⟩⟩

#print axioms setup
end SInline.ScanStringSetup
