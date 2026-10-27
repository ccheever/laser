import SInline.ScanInitialization
import SInline.ProjectionObservations
import S4Shape.V2.Scan.Admission

-- @ref LLP 0002.003#118-s4-the-route — replay actual inline outer-loop admission using V2's unchanged invariant, rank and condition proofs.
namespace SInline.ScanHeader
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem reads (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (h : ScanRelation.Header o entry) :
    Operational.Reads id h.logical.variant.frame h.logical.variant.state h.actual.frame h.actual.state := by
   rw [h.projected]
   exact ProjectionObservations.reads _ _ _ _ h.live.distinct

 theorem lengths (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (h : ScanRelation.Header o entry) (n : Name) :
    Hoare.Symbolic.Sound (eval h.logical.variant.frame h.logical.variant.state (.len n))
      (eval h.actual.frame h.actual.state (.len n)) := by
   rw [h.projected]
   exact .refl _

 theorem target_admission (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (h : ScanRelation.Header o entry) :
    Path inlineProgram o.av h.actual
      {h.actual with todo := if h.logical.cursor < o.finish then
        (.stmt ScanCode.body :: ScanCode.marker o.finish h.logical.cursor (ScanCode.tail entry))
      else ScanCode.tail entry} := by
   let tail := ScanCode.tail entry
   let previous := h.logical.previous
   let test := {h.actual with todo := .loopTest ScanCode.prep condition annotation ScanCode.body previous::tail}
   have invariants := CodeContext.clauses_same (reads o entry h) (lengths o entry h) _ _ (target_checks h.logical.sync)
   have rankChecks := CodeContext.clauses_same (reads o entry h) (lengths o entry h) _ _ (target_rank_checks h.logical.sync)
   have rank := CodeContext.eval_same (reads o entry h) (lengths o entry h) _ _ (target_rank h.logical.sync)
   have cond := CodeContext.bool_same (reads o entry h) (lengths o entry h) _ _ (target_condition code_rows h.logical.sync)
   have first : Path inlineProgram o.av h.actual {test with todo := .stmt ScanCode.prep::test.todo} := by
     have law := step_loopHead (prep := ScanCode.prep) (cond := condition) (body := ScanCode.body)
       (previous := previous) inlineProgram {h.actual with todo := tail} invariants
     change step inlineProgram {h.actual with todo := ScanCode.headTasks previous tail} = _ at law
     rw [Split.restore_todo h.actualTodo] at law
     exact Path.todoStep inlineProgram o.av h.actual law
   have prepare : Path inlineProgram o.av {test with todo := .stmt ScanCode.prep::test.todo} test := by
     rw [ScanCode.prep_shape]
     exact (Path.todoStep inlineProgram o.av _ (step_seq inlineProgram test .skip .skip)).trans
       ((Path.todoStep inlineProgram o.av _ (step_skip inlineProgram {test with todo := .stmt .skip::test.todo})).trans
         (Path.todoStep inlineProgram o.av _ (step_skip inlineProgram test)))
   by_cases inside : h.logical.cursor < o.finish
   · have conditionTrue : evalBool h.actual.frame h.actual.state condition = .ok true := by
       simpa only [inside,decide_true] using cond
     have law := step_loopTest_true (prep := ScanCode.prep) (cond := condition) (body := ScanCode.body)
       (previous := previous) inlineProgram {h.actual with todo := tail} (o.finish-h.logical.cursor) conditionTrue
       (by rw [annotation_eq]; rfl) rankChecks (by rw [annotation_eq]; rfl) (by rw [annotation_eq]; rfl)
       rank (by have := h.logical.sync.finish_bound; have hn : o.af.n ≤ 16777214 := h.logical.sync.frozenInv.1.1.1.1; omega) h.logical.decrease
     simpa only [inside,ite_true,ScanCode.marker,tail,test] using first.trans (prepare.trans (Path.todoStep inlineProgram o.av test law))
   · have conditionFalse : evalBool h.actual.frame h.actual.state condition = .ok false := by
       simpa only [inside,decide_false] using cond
     have law := step_loopTest_false (prep := ScanCode.prep) (cond := condition) (body := ScanCode.body)
       (ann := annotation) (previous := previous) inlineProgram {h.actual with todo := tail} conditionFalse
     simpa only [inside,ite_false,tail,test] using first.trans (prepare.trans (Path.todoStep inlineProgram o.av test law))

#print axioms target_admission
end SInline.ScanHeader
