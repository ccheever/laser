import S4Shape.V2.ScanJoint.StringLoopState

-- @ref LLP 0002.003#118-s4-the-route — execute the actual empty string loop, including its invariant and false test.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem empty_loop (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral))
    (sp : SetupPoint q) (empty : b.cursor+1 = o.finish) : Nonempty (LoopPoint sp) := by
  let tailF := .stmt (after false) :: Identifier.commitRest false o b
  let tailV := .stmt (after true) :: Identifier.commitRest true o b
  let headF := .loopHead ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody none :: tailF
  let headV := .loopHead prep condition annotation body none :: tailV
  have enter : PairedPath o sp.frozen sp.variant {sp.frozen with todo := headF} {sp.variant with todo := headV} :=
    todo_pair o sp.frozen sp.variant
      (by
        have step := step_while (prep := ScanSplit.Quoted.quotePrep) (cond := ScanSplit.Quoted.quoteCondition)
          (ann := ScanSplit.Quoted.quoteAnnotation) (body := ScanSplit.Quoted.quoteBody) lexerS3 {sp.frozen with todo := tailF}
        rw [←ScanSplit.Quoted.quote_loop_shape] at step
        change Showcase.FragmentV1.step lexerS3 {sp.frozen with todo := .stmt (loop false) :: tailF} = _ at step
        rwa [Split.restore_todo sp.frozenTodo] at step)
      (by
        have step := step_while (prep := prep) (cond := condition) (ann := annotation) (body := body) shapeProgram {sp.variant with todo := tailV}
        rwa [←loop_shape,Split.restore_todo sp.variantTodo] at step)
  have facts : Facts o sp.frozen sp.variant (b.cursor+1) := ⟨sp.facts,sp.closedF,sp.closedV⟩
  have bound := q.sync.finish_bound
  have ordered : b.cursor+1 ≤ o.finish := by omega
  have checksF := ScanSplit.Quoted.quote_checks facts.color.frozen.source (b.cursor+1) o.finish ordered bound facts.color.frozen.inputs
  have checksV := target_checks facts.color.variant ordered (by simpa only [o.same.2.2.2.2.1] using bound)
  let testF := .loopTest ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody none :: tailF
  let testV := .loopTest prep condition annotation body none :: tailV
  let f0 := {sp.frozen with todo := .stmt ScanSplit.Quoted.quotePrep :: testF}
  let v0 := {sp.variant with todo := .stmt prep :: testV}
  have head : PairedPath o {sp.frozen with todo := headF} {sp.variant with todo := headV} f0 v0 :=
    todo_pair o _ _
      (by exact step_loopHead lexerS3 {sp.frozen with todo := tailF} checksF.1)
      (by exact step_loopHead shapeProgram {sp.variant with todo := tailV} checksV.1)
  obtain ⟨f,v,path,lastFacts,readF,readV,todoF,todoV,testF_,testV_⟩ :=
    prepare_pair (facts.with_todo f0.todo v0.todo) ordered bound rfl rfl
  have falseF : evalBool f.frame f.state ScanSplit.Quoted.quoteCondition = .ok false := by simpa [empty] using testF_
  have falseV : evalBool v.frame v.state condition = .ok false := by simpa [empty] using testV_
  have exit : PairedPath o f v {f with todo := tailF} {v with todo := tailV} := todo_pair o f v
    (by
      have step := step_loopTest_false (prep := ScanSplit.Quoted.quotePrep) (cond := ScanSplit.Quoted.quoteCondition)
        (ann := ScanSplit.Quoted.quoteAnnotation) (body := ScanSplit.Quoted.quoteBody) (previous := none) lexerS3 {f with todo := tailF} falseF
      rwa [Split.restore_todo todoF] at step)
    (by
      have step := step_loopTest_false (prep := prep) (cond := condition) (ann := annotation) (body := body)
        (previous := none) shapeProgram {v with todo := tailV} falseV
      rwa [Split.restore_todo todoV] at step)
  exact ⟨⟨_,_,b.cursor+1,enter.trans (head.trans (path.trans exit)),
    lastFacts.color.with_todo _ _,readF,readV,Nat.le_refl _,ordered,
    Or.inr ⟨false,lastFacts.closedF,lastFacts.closedV,rfl,rfl⟩⟩⟩

def NonemptyLoopReplay : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)) (sp : SetupPoint q),
    b.cursor+1 < o.finish → Nonempty (LoopPoint sp)

theorem loop_of_nonempty (row : NonemptyLoopReplay) : LoopReplay := by
  intro o b r q sp
  by_cases more : b.cursor+1 < o.finish
  · exact row o b r q sp more
  · exact empty_loop o b r q sp (by have := b.inside; omega)

#print axioms empty_loop
#print axioms loop_of_nonempty
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
