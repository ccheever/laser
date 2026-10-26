import S4Shape.V2.Scan.State
import S4Shape.V2.Scan.Spine
import Validator.Showcase.LexerCore.ScanLoop

/-!
[inferred] Real V2 outer-header execution. V2's simplified annotations are checked
at the target state; the rank/decrease checks are used only on the true branch.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked loop admission without normalizing a function.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

variable {o : Origin} {f v : Config} {current : LexState} {cursor : Nat}

theorem target_checks (h : Sync o f v current cursor) :
    checkClauses v.frame v.state annotation.invariants = .ok none := by
  have hi := h.header_inputs ("i@1393",u64 cursor) (by simp)
  have he := h.header_inputs ("end@1289",u64 o.finish) (by simp)
  have hn : o.af.n ≤ 16777214 := h.frozenInv.1.1.1.1
  have cur64 : cursor < 2^64 := by have := h.cursor_bound; have := h.finish_bound; omega
  have end64 : o.finish < 2^64 := by have := h.finish_bound; omega
  have len64 : o.av.n+64 < 2^64 := by have := o.same.2.2.2.2.1; omega
  have ordered := h.cursor_bound
  have finishBound : o.finish ≤ o.av.n+64 := by have := h.finish_bound; have := o.same.2.2.2.2.1; omega
  rw [annotation_eq]
  simp [expectedAnnotation,checkClauses,evalBool,eval,hi,he,
    h.variant_source,len64,u64,unsigned_le .w64,Value.asBool,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt cur64,Nat.mod_eq_of_lt end64,Nat.mod_eq_of_lt len64,ordered,finishBound,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem target_rank_checks (h : Sync o f v current cursor) :
    checkClauses v.frame v.state annotation.rankChecks = .ok none := by
  have hi := h.header_inputs ("i@1393",u64 cursor) (by simp)
  have he := h.header_inputs ("end@1289",u64 o.finish) (by simp)
  have hn : o.af.n ≤ 16777214 := h.frozenInv.1.1.1.1
  have safe := safe_size_sub o.finish cursor h.cursor_bound (by have := h.finish_bound; omega)
  rw [annotation_eq]
  simp [expectedAnnotation,checkClauses,evalBool,eval,hi,he,u64,safe,
    Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem target_rank (h : Sync o f v current cursor) :
    eval v.frame v.state annotation.rank = .ok (u64 (o.finish-cursor)) := by
  have hi := h.header_inputs ("i@1393",u64 cursor) (by simp)
  have he := h.header_inputs ("end@1289",u64 o.finish) (by simp)
  have hn : o.af.n ≤ 16777214 := h.frozenInv.1.1.1.1
  rw [annotation_eq]
  simp [expectedAnnotation,eval,hi,he,u64,unsigned_sub .w64,
    ofNat64_sub o.finish cursor (by have := h.finish_bound; omega) h.cursor_bound,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem target_condition (code : CodeRows) (h : Sync o f v current cursor) :
    evalBool v.frame v.state condition = .ok (decide (cursor < o.finish)) := by
  have hi := h.header_inputs ("i@1393",u64 cursor) (by simp)
  have he := h.header_inputs ("end@1289",u64 o.finish) (by simp)
  have hn : o.af.n ≤ 16777214 := h.frozenInv.1.1.1.1
  have cur64 : cursor < 2^64 := by have := h.cursor_bound; have := h.finish_bound; omega
  have end64 : o.finish < 2^64 := by have := h.finish_bound; omega
  rw [code.condition_shape]
  simp [evalBool,eval,hi,he,u64,unsigned_lt .w64,Value.asBool,Width.bits,
    Nat.mod_eq_of_lt cur64,Nat.mod_eq_of_lt end64,Bind.bind,Except.bind,Pure.pure,Except.pure]

/-- The optimized condition preparation consists only of the actual three
administrative steps, and changes neither cells nor bytes. -/
theorem target_prep (code : CodeRows) (a : EntryInput) (c : Config) :
    Path shapeProgram a {c with todo := .stmt prep :: c.todo} c := by
  rw [code.prep_shape]
  have first := Path.todoStep shapeProgram a
    {c with todo := .stmt (.seq .skip .skip) :: c.todo} (step_seq shapeProgram c .skip .skip)
  have second := Path.todoStep shapeProgram a
    {c with todo := .stmt .skip :: .stmt .skip :: c.todo} (step_skip shapeProgram {c with todo := .stmt .skip :: c.todo})
  have third := Path.todoStep shapeProgram a
    {c with todo := .stmt .skip :: c.todo} (step_skip shapeProgram c)
  exact first.trans (second.trans third)

theorem target_admission (code : CodeRows) (h : Sync o f v current cursor)
    (previous : Option (List Nat)) (tail : List Task)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ o.finish-cursor < old) :
    Path shapeProgram o.av
      {v with todo := headTasks previous tail}
      {v with todo := if cursor < o.finish then .stmt body :: marker o.finish cursor tail else tail} := by
  have invChecks := target_checks h
  have rankChecks := target_rank_checks h
  have rank := target_rank h
  let test := {v with todo := .loopTest prep condition annotation body previous :: tail}
  have head := step_loopHead (prep := prep) (cond := condition) (body := body) (previous := previous)
    shapeProgram {v with todo := tail} invChecks
  have first := Path.todoStep shapeProgram o.av {v with todo := headTasks previous tail} head
  have prepare := target_prep code o.av test
  have front := first.trans prepare
  by_cases inside : cursor < o.finish
  · have conditionTrue : evalBool v.frame v.state condition = .ok true := by
      simpa only [inside,decide_true] using target_condition code h
    have step := step_loopTest_true (prep := prep) (cond := condition) (body := body) (previous := previous)
      shapeProgram {v with todo := tail} (o.finish-cursor) conditionTrue
      (by rw [annotation_eq]; rfl) rankChecks
      (by rw [annotation_eq]; rfl) (by rw [annotation_eq]; rfl)
      rank (by have := h.finish_bound; have hn : o.af.n ≤ 16777214 := h.frozenInv.1.1.1.1; omega) decrease
    simpa only [inside,ite_true,marker] using front.trans (Path.todoStep shapeProgram o.av test step)
  · have conditionFalse : evalBool v.frame v.state condition = .ok false := by
      simpa only [inside,decide_false] using target_condition code h
    have step := step_loopTest_false (prep := prep) (cond := condition) (body := body)
      (ann := annotation) (previous := previous) shapeProgram {v with todo := tail} conditionFalse
    simpa only [inside,ite_false] using front.trans (Path.todoStep shapeProgram o.av test step)

#print axioms target_admission
end S4Shape.V2.ScanProgress
