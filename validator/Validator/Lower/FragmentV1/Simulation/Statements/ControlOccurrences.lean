import Validator.Lower.FragmentV1.Simulation.Statements.Extraction

/-!
[inferred] The complete control relation identifies source expressions that
occur in the declared function. Combining that fact with certificate extraction
provides exact slices for every non-frame evaluation point.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — use complete structural continuations when selecting source evaluations.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

inductive PointExpr : ControlPoint → Nat → Expr → Prop where
  | assign (name : Name) (expr : Expr) : PointExpr (.statement (.assign name expr)) 0 expr
  | load (destination buffer : Name) (index : Expr) (field : Name) (check : Check) :
      PointExpr (.statement (.load destination buffer index field check)) 0 index
  | storeIndex (buffer : Name) (index : Expr) (field : Name) (value : Expr) (check : Check) :
      PointExpr (.statement (.store buffer index field value check)) 0 index
  | storeValue (buffer : Name) (index : Expr) (field : Name) (value : Expr) (check : Check) :
      PointExpr (.statement (.store buffer index field value check)) 1 value
  | branch (condition : Expr) (yes no : Stmt) : PointExpr (.branch condition yes no) 0 condition
  | loopTest (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) :
      PointExpr (.loopTest prep condition ann body) 0 condition

theorem statement_point_occurs {stmt : Stmt} {path : List Nat} {tail : List ControlPoint}
    {node : ControlContext.Node} {depth : Nat} {expr : Expr}
    (hm : node ∈ ControlContext.statement path tail stmt) (he : PointExpr node.source depth expr) :
    ExprOccurs depth expr stmt := by
  induction stmt generalizing path tail with
  | seq first second ihFirst ihSecond =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at hm
    rcases hm with root | left | right
    · subst node; cases he
    · exact .seqFirst (ihFirst left) second
    · exact .seqSecond first (ihSecond right)
  | ite prep condition yes no ihPrep ihYes ihNo =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at hm
    rcases hm with root | prepared | tested | chosenYes | chosenNo
    · subst node; cases he
    · exact .itePrep (ihPrep prepared) condition yes no
    · subst node; cases he; exact .branch _ _ _ _
    · exact .iteYes prep condition (ihYes chosenYes) no
    · exact .iteNo prep condition yes (ihNo chosenNo)
  | «while» prep condition annotation body ihPrep ihBody =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false, or_assoc] at hm
    rcases hm with root | header | prepared | tested | bodyNode | next | broken
    · subst node; cases he
    · subst node; cases he
    · exact .loopPrep (ihPrep prepared) condition annotation body
    · subst node; cases he; exact .loopTest _ _ _ _
    · exact .loopBody prep condition annotation (ihBody bodyNode)
    · subst node; cases he
    · subst node; cases he
  | skip | assign destination value | guard condition site code | fact fact
  | invariant clause | checkAccess buffer index fields write check
  | loadLane destination buffer offset check | storeLane buffer offset value check
  | load destination buffer index field check | store buffer index field value check
  | call destinations function args site | ret values | breakLoop | continueLoop =>
    all_goals simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at hm
    all_goals subst node
    all_goals cases he <;> constructor

theorem function_point_occurs {fn : Function} {node : ControlContext.Node} {depth : Nat} {expr : Expr}
    (hm : node ∈ ControlContext.function fn) (he : PointExpr node.source depth expr) :
    ExprOccurs depth expr fn.body := by
  rcases List.mem_append.mp hm with hm | hm
  · exact statement_point_occurs hm he
  · have eq : node = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp hm
    subst node
    cases he

theorem point_eq_head (point : ControlPoint) (task : Task) (rest : List Task)
    (h : point.matches (task::rest)) : point = ControlContext.point task := by
  cases point <;> cases task <;> simp_all [ControlPoint.matches, ControlContext.point]

theorem current_expression_slice {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) {task : Task} {rest : List Task} (todo : ir.todo = task::rest)
    {depth : Nat} {expr : Expr} (evaluated : PointExpr (ControlContext.point task) depth expr) :
    ∃ ctx startByte endByte, ContextAt p image ir ctx ∧
      ExpressionSlice image ctx depth expr startByte endByte := by
  obtain ⟨fn, lookup, source, member, node, _, _, _, _, matching, _⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have same := point_eq_head source.source task rest head
  have occurs := function_point_occurs member (same.symm ▸ evaluated)
  exact expressionSlice_of_occurs h lookup occurs

#print axioms current_expression_slice
end Validator.Lower.FragmentV1.Simulation.Statements
