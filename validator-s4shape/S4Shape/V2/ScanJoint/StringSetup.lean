import S4Shape.V2.ScanJoint.StringCode

-- @ref LLP 0002.003#118-s4-the-route — execute both actual string initializers before the sole remaining string-loop obligation.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure SetupPoint (q : Point o b r .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)) where
  frozen : Config
  variant : Config
  path : PairedPath o q.frozen q.variant frozen variant
  facts : Color.Facts o frozen variant (b.cursor+1) o.finish
  frozenRead : ReadEffect Color.keep q.frozen.frame q.frozen.state frozen.state
  variantRead : ReadEffect Color.keep q.variant.frame q.variant.state variant.state
  closedF : frozen.frame.read frozen.state "closed@2835" = .ok (.bool false)
  closedV : variant.frame.read variant.state "closed@2835" = .ok (.bool false)
  frozenTodo : frozen.todo = .stmt (loop false) :: .stmt (after false) :: Identifier.commitRest false o b
  variantTodo : variant.todo = .stmt (loop true) :: .stmt (after true) :: Identifier.commitRest true o b

theorem setup (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)) :
    Nonempty (SetupPoint q) := by
  let tailF := Stmt.seq (.seq (closedInit false) (loop false)) (after false)
  let tailV := Stmt.seq (.seq (closedInit true) (loop true)) (after true)
  let f0 := {q.frozen with todo := .stmt (initialization false) :: .stmt tailF :: Identifier.commitRest false o b}
  let v0 := {q.variant with todo := .stmt (initialization true) :: .stmt tailV :: Identifier.commitRest true o b}
  have p0 : PairedPath o q.frozen q.variant f0 v0 := seq_pair o q.frozen q.variant
    (q.frozenTodo.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest false o b) (arm_shape false)))
    (q.variantTodo.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest true o b) (arm_shape true)))
  have hn : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1
  have hnV : o.av.n ≤ 16777214 := by simpa only [o.same.2.2.2.2.1] using hn
  have bound := q.sync.finish_bound
  have boundV : o.finish ≤ o.av.n := by simpa only [o.same.2.2.2.2.1] using bound
  have runF := ScanSplit.Quoted.quote_init_run (a := o.af) (pos := b.cursor) (finish := o.finish)
    (fetch := Symbolic.byteFetch "b" o.af.source (o.af.n+64) q.frozen.state.mem) (by have := b.inside; omega)
  obtain ⟨outV,runV,cursorV⟩ := init_certificate o.av q.variant.state.mem b.cursor o.finish hnV b.inside boundV
  obtain ⟨f,v,initPath,initFacts,frameF,frameV,readF,readV,agreeF,agreeV,todoF,todoV⟩ :=
    Color.read_exec_pair ((Color.Facts.of_sync q.sync).with_todo f0.todo v0.todo) rfl rfl runF runV
      (show Symbolic.read (ScanSplit.Quoted.initEnv b.cursor o.finish) "i@1393" = .ok (u64 (b.cursor+1)) from rfl) cursorV
  let f1 := {f with todo := .stmt (.seq (closedInit false) (loop false)) :: .stmt (after false) :: Identifier.commitRest false o b}
  let v1 := {v with todo := .stmt (.seq (closedInit true) (loop true)) :: .stmt (after true) :: Identifier.commitRest true o b}
  have p1 : PairedPath o f v f1 v1 := seq_pair o f v todoF todoV
  let f2 := {f with todo := .stmt (closedInit false) :: .stmt (loop false) :: .stmt (after false) :: Identifier.commitRest false o b}
  let v2 := {v with todo := .stmt (closedInit true) :: .stmt (loop true) :: .stmt (after true) :: Identifier.commitRest true o b}
  have p2 : PairedPath o f1 v1 f2 v2 := seq_pair o f1 v1 rfl rfl
  have inputF : Inputs f2 (ScanSplit.Quoted.closedInput b.cursor o.finish) := by
    apply inputs_of_agrees agreeF
    intro nv member
    simp only [ScanSplit.Quoted.closedInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl <;> rfl
  obtain ⟨closedOutV,closedRunV,closedV,nextV⟩ := closed_certificate o.av v.state.mem b.cursor o.finish
  have closedRunF := ScanSplit.Quoted.quote_closed_run (a := o.af) (pos := b.cursor) (finish := o.finish)
    (fetch := Symbolic.byteFetch "b" o.af.source (o.af.n+64) f.state.mem)
  obtain ⟨t,u,closedPath,closedFacts,frameT,frameU,readT,readU,agreeT,agreeU,todoT,todoU⟩ :=
    Color.read_exec_pair_env (initFacts.with_todo f2.todo v2.todo) inputF initFacts.variant.inputs rfl rfl
      closedRunF closedRunV
      (show Symbolic.read (ScanSplit.Quoted.closedEnv b.cursor o.finish) "i@1393" = .ok (u64 (b.cursor+1)) from rfl) nextV
  have readT' : ReadEffect Color.keep q.frozen.frame f.state t.state := by simpa only [frameF] using readT
  have readU' : ReadEffect Color.keep q.variant.frame v.state u.state := by simpa only [frameV] using readU
  exact ⟨⟨t,u,p0.trans (initPath.trans (p1.trans (p2.trans closedPath))),closedFacts,
    readF.trans readT',readV.trans readU',agreeT _ _ rfl,agreeU _ _ closedV,todoT,todoU⟩⟩

#print axioms setup
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
