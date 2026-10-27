import SInline.ScanStringSetup
import S4Shape.V2.ScanJoint.StringFailure
import S4Shape.V2.ScanJoint.StringReturnSyntax
import S4Shape.V2.ScanJoint.StringRefusalRow

-- @ref LLP 0002.003#118-s4-the-route — reuse the closed string body row and the existing joint cursor-rank induction with the actual inline continuation.
namespace SInline.ScanStringLoop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2
open ScanJoint
open ScanJoint.Quoted
open ScanJoint.Quoted.StringLiteral
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral))
    (sp : ScanStringSetup.Point q) :
    ∃ f v next, PairedPath o sp.frozen sp.variant f v ∧ Color.Facts o f v next o.finish ∧
      b.logical.cursor+1 ≤ next ∧ next ≤ o.finish ∧
      ReadEffect Color.keep sp.frozen.frame sp.frozen.state f.state ∧
      ReadEffect Color.keep sp.variant.frame sp.variant.state v.state ∧
      Stopped (.stmt (after false) :: Identifier.commitRest false o b.logical)
        (.stmt (after true) :: ScanNondash.commitRest o entry b) f v := by
  have row : BodyReplay := body_of_refusal (refusal_of_sites refusal_return_sites)
  let tailF := .stmt (after false) :: Identifier.commitRest false o b.logical
  let tailV := .stmt (after true) :: ScanNondash.commitRest o entry b
  let tasksF := .loopHead ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody none :: tailF
  let tasksV := .loopHead prep condition annotation body none :: tailV
  have enter : PairedPath o sp.frozen sp.variant {sp.frozen with todo := tasksF} {sp.variant with todo := tasksV} := todo_pair o _ _
    (by
      have step := step_while (prep := ScanSplit.Quoted.quotePrep) (cond := ScanSplit.Quoted.quoteCondition)
        (ann := ScanSplit.Quoted.quoteAnnotation) (body := ScanSplit.Quoted.quoteBody) lexerS3 {sp.frozen with todo := tailF}
      rw [←ScanSplit.Quoted.quote_loop_shape] at step
      change Showcase.FragmentV1.step lexerS3 {sp.frozen with todo := .stmt (loop false) :: tailF} = _ at step
      rwa [Split.restore_todo sp.frozenTodo] at step)
    (by
      have step := step_while (prep := prep) (cond := condition) (ann := annotation) (body := body) shapeProgram {sp.variant with todo := tailV}
      rwa [←loop_shape,Split.restore_todo sp.variantTodo] at step)
  have facts : Facts o sp.frozen sp.variant (b.logical.cursor+1) := ⟨sp.facts,sp.closedF,sp.closedV⟩
  obtain ⟨f,v,next,path,lastFacts,lower,upper,readF,readV,stopped⟩ := head_pair row o tailF tailV q.sync.finish_bound
    (o.finish-(b.logical.cursor+1)) (b.logical.cursor+1) {sp.frozen with todo := tasksF} {sp.variant with todo := tasksV} none
    rfl (facts.with_todo tasksF tasksV) (by have := b.logical.inside; omega) rfl rfl (Or.inl rfl)
  exact ⟨f,v,next,enter.trans path,lastFacts,lower,upper,readF,readV,stopped⟩

#print axioms run
end SInline.ScanStringLoop
