import SInline.RootRead
import S4Shape.V2.Root.ProgressLiteralHeader

-- @ref LLP 0002.003#118-s4-the-route — replay the five actual inline outer-header steps using V2's program-independent literal invariant, condition and rank lemmas.
namespace SInline.RootHeader
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem admission (a : EntryInput) (h : RootSplit.Head) (d : Config)
    (inv : RootSplit.HeaderInv a h)
    (pair : Stages.StatePair a (.header h.previous) h.c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d) (todo : d.todo = RootCode.headTasks h.previous) :
    Steps inlineProgram 5 d {d with todo :=
      if h.s.base < a.n then (.stmt RootCode.body :: RootCode.marker h.s.base a.n) else RootCode.outerRest} := by
  have annEq : S4Shape.V2.RootProgress.Literal.annotation = Stages.annotation := rfl
  have current := RootPhysical.header_current inv
  have maximum : a.n ≤ 16777214 := current.1.1.1.1
  have baseBound : h.s.base ≤ a.n := inv.1.2.1.2.2.2.2.1
  have stack : IndentStack a h.c a.scratch h.count h.s.base := inv.1.2.2.2.2.2.2.2.2.2.1
  have reads : Inputs d [("s@5117.base",u64 h.s.base),("n@4773",u64 a.n),("count@5214",u64 h.count)] := by
    intro nv member
    have source : h.c.frame.read h.c.state nv.1 = .ok nv.2 := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl
      · exact current.2.2.2.2.1 _ (by simp [LexState.values])
      · exact current.2.2.2.2.1 _ (by simp)
      · exact current.2.2.2.2.1 _ (by simp)
    have name : nv.1 ∈ Stages.coreNames := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp [Stages.coreNames]
    exact ProjectionObservations.plain_reads _ _ _ nv.1 _ ((pair.reads nv.1 name).symm.trans source)
  have baseRead := reads ("s@5117.base",u64 h.s.base) (by simp)
  have lengthRead := reads ("n@4773",u64 a.n) (by simp)
  let test := {d with todo := .loopTest RootCode.prep Stages.condition Stages.annotation RootCode.body h.previous::RootCode.outerRest}
  have first : step inlineProgram d = .next {test with todo := .stmt RootCode.prep::test.todo} := by
    have law := step_loopHead inlineProgram {d with todo := RootCode.outerRest}
      (prep := RootCode.prep) (cond := Stages.condition) (body := RootCode.body) (previous := h.previous)
      (S4Shape.V2.RootProgress.Literal.header_checks d a.n h.s.base h.count maximum baseBound stack.1 stack.2.1 reads)
    change step inlineProgram {d with todo := RootCode.headTasks h.previous} = _ at law
    rw [Split.restore_todo todo] at law
    exact law
  have prepare : Steps inlineProgram 3 {test with todo := .stmt RootCode.prep::test.todo} test := by
    have prep : RootCode.prep = .seq .skip .skip := rfl
    rw [prep]
    exact .cons (by rfl) (.cons (by rfl) (.single (by rfl)))
  have tested := S4Shape.V2.RootProgress.Literal.header_test d a.n h.s.base maximum baseBound baseRead lengthRead
  by_cases inside : h.s.base < a.n
  · have yes : evalBool d.frame d.state Stages.condition = .ok true := by simpa only [S4Shape.V2.RootProgress.Literal.condition_shape,Stages.condition_shape,inside,decide_true] using tested
    have last := step_loopTest_true (prep := RootCode.prep) (body := RootCode.body) (previous := h.previous)
      inlineProgram {d with todo := RootCode.outerRest} (a.n-h.s.base) yes (by rfl)
      (S4Shape.V2.RootProgress.Literal.header_rank_checks d a.n h.s.base maximum baseBound baseRead lengthRead)
      (by rfl) (by rw [S4Shape.V2.RootProgress.Literal.annotation_rank]; rfl)
      (S4Shape.V2.RootProgress.Literal.header_rank_value d a.n h.s.base maximum baseBound baseRead lengthRead)
      (by omega) inv.2.2.2.2.2.2
    simpa only [annEq,RootCode.prep,RootCode.body,inside,ite_true,RootCode.marker,Stages.marker,RootCode.outerRest,CodeContext.task,List.map_cons,List.map_nil] using
      (Steps.single first).trans (prepare.trans (.single last))
  · have no : evalBool d.frame d.state Stages.condition = .ok false := by simpa only [S4Shape.V2.RootProgress.Literal.condition_shape,Stages.condition_shape,inside,decide_false] using tested
    have last := step_loopTest_false (prep := RootCode.prep) (body := RootCode.body) (ann := Stages.annotation)
      (previous := h.previous) inlineProgram {d with todo := RootCode.outerRest} no
    simpa only [inside,ite_false] using (Steps.single first).trans (prepare.trans (.single last))

#print axioms admission
end SInline.RootHeader
