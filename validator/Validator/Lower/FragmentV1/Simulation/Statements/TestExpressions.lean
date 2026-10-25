import Validator.Lower.FragmentV1.Simulation.Statements.BranchExpression
import Validator.Lower.FragmentV1.Simulation.Statements.LoopTestExpression

/-!
[inferred] A successful source Boolean test supplies its canonical scalar
value to the shared expression theorem. These are expression prefixes; the
following branch word and structural destination are separate obligations.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve conditional and loop-test evaluation timing.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem evalBool_eval {frame : Frame} {state : State} {expr : Expr} {value : Bool}
    (evaluated : evalBool frame state expr = .ok value) :
    Showcase.FragmentV1.eval frame state expr = .ok (.bool value) := by
  unfold evalBool at evaluated
  obtain ⟨actual, evalResult, boolResult⟩ := (bind_ok _ _ _).mp evaluated
  cases actual <;> cases boolResult <;> exact evalResult

theorem branch_condition_prefix {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (condition : Expr) (yes no : Stmt)
    (rest : List Task) (todo : ir.todo = .branch condition yes no::rest) {value : Bool}
    (evaluated : evalBool ir.frame ir.state condition = .ok value) :
    ∃ ctx endByte t, ContextAt p image ir ctx ∧ Word.Segment image s t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 endByte ∧
      t.machine.x 0 = valueBits (.bool value) ∧ DataRel p image a ir t ∧ EvaluationFrame a ctx 0 s t := by
  obtain ⟨ctx, startByte, endByte, context, slice, pc⟩ := branch_expression_slice h related condition yes no rest todo
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨t, segment, endPC, result, data', frame, _⟩ :=
    expressions a ir s ctx 0 condition startByte endByte (.bool value) context data slice pc (evalBool_eval evaluated)
  exact ⟨ctx, endByte, t, context, segment, endPC, result, data', frame⟩

theorem loop_condition_prefix {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (previous : Option (List Nat)) (rest : List Task) (todo : ir.todo = .loopTest prep condition ann body previous::rest)
    {value : Bool} (evaluated : evalBool ir.frame ir.state condition = .ok value) :
    ∃ ctx endByte t, ContextAt p image ir ctx ∧ Word.Segment image s t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 endByte ∧
      t.machine.x 0 = valueBits (.bool value) ∧ DataRel p image a ir t ∧ EvaluationFrame a ctx 0 s t := by
  obtain ⟨ctx, startByte, endByte, context, slice, pc⟩ := loop_test_expression_slice h related prep body condition ann previous rest todo
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨t, segment, endPC, result, data', frame, _⟩ :=
    expressions a ir s ctx 0 condition startByte endByte (.bool value) context data slice pc (evalBool_eval evaluated)
  exact ⟨ctx, endByte, t, context, segment, endPC, result, data', frame⟩

#print axioms branch_condition_prefix
#print axioms loop_condition_prefix
end Validator.Lower.FragmentV1.Simulation.Statements
