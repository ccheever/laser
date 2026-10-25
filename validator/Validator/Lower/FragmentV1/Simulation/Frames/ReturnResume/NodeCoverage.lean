import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.StaticSlice
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.SourceControl

/-!
[inferred] Every structural continuation has a certified image node.
The node's PC can be used as a DataRel ghost while actual result copies run.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reestablish complete caller control rather than only its head.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

def HasNode (name : Name) (source : ControlContext.Node) (action : Build α) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) →
    ∃ node ∈ output.nodes, node.function = name ∧ node.path = source.path ∧ node.source = source.source

theorem hasNode_add (ctx : Context) (source : ControlContext.Node) (start finish : Label) (exits : Exits) :
    HasNode ctx.fn.name source (addNode ctx source.path source.source start finish exits) := by
  intro input value output run
  cases run
  exact ⟨_, List.mem_cons_self, rfl, rfl, rfl⟩

theorem hasNode_left {name : Name} {source : ControlContext.Node} {action : Build α} {next : α → Build β}
    (h : HasNode name source action) (tail : ∀ value, Tail (next value)) : HasNode name source (action >>= next) := by
  intro input value output run
  obtain ⟨middleValue, middle, first, last⟩ := run_bind_ok run
  obtain ⟨node, member, function, path, sourceEq⟩ := h input middleValue middle first
  obtain ⟨suffix, _, same⟩ := isolate (tail middleValue) last
  exact ⟨node, same ▸ List.mem_append_right _ member, function, path, sourceEq⟩

theorem hasNode_right {name : Name} {source : ControlContext.Node} {action : Build α} {next : α → Build β}
    (h : ∀ value, HasNode name source (next value)) : HasNode name source (action >>= next) := by
  intro input value output run
  obtain ⟨middleValue, middle, _, last⟩ := run_bind_ok run
  exact h middleValue middle value output last

theorem hasNode_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (name : Name) (source : ControlContext.Node)
    (hy : HasNode name source yes) (hn : HasNode name source no) :
    HasNode name source (if condition then yes else no) := by
  split <;> assumption

attribute [local irreducible] HasNode Certificate.expression

theorem statement_has_root (ctx : Context) (stmt : Stmt) (path : List Nat) (tail : List ControlPoint)
    (exits : Exits) (continuation : ControlPoint) :
    HasNode ctx.fn.name ⟨path, .statement stmt, tail⟩ (Certificate.statement ctx path exits continuation stmt) := by
  rw [Certificate.statement.eq_def]
  apply hasNode_right; intro start
  apply hasNode_right; intro finish
  apply hasNode_right; intro _
  apply hasNode_left (hasNode_add ctx _ start finish exits)
  intro _
  cases stmt
  all_goals dsimp only
  all_goals repeat' first
    | exact tail_pure _
    | exact tail_emit _
    | exact tail_lift _
    | exact tail_error _
    | exact tail_expression _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_call _ _ _ _ _ _
    | exact tail_writeHome _ _ _
    | exact tail_fieldAddress _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | exact tail_freshLabel
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_statement _ _ _ _ _
    | refine tail_forIn _ _ _ (fun _ _ => ?_)
    | refine tail_bind _ _ ?_ (fun _ => ?_)
    | apply tail_if
    | (dsimp only; split)

theorem statement_has_source (ctx : Context) (stmt : Stmt) (path : List Nat) (tail : List ControlPoint)
    (exits : Exits) (continuation : ControlPoint) (source : ControlContext.Node)
    (member : source ∈ ControlContext.statement path tail stmt) :
    HasNode ctx.fn.name source (Certificate.statement ctx path exits continuation stmt) := by
  induction stmt generalizing path tail exits continuation with
  | seq first second firstIH secondIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with rfl | hfirst | hsecond
    · exact statement_has_root ctx _ _ _ exits continuation
    · have child := fun ex co => firstIH _ _ ex co hfirst
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
    · have child := fun ex co => secondIH _ _ ex co hsecond
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
  | ite prep condition yes no prepIH yesIH noIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | ((hprep | rfl) | hyes) | hno
    · exact statement_has_root ctx _ _ _ exits continuation
    · have child := fun ex co => prepIH _ _ ex co hprep
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
    · rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
    · have child := fun ex co => yesIH _ _ ex co hyes
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
    · have child := fun ex co => noIH _ _ ex co hno
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
  | «while» prep condition annotation body prepIH bodyIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | (((rfl | hprep) | rfl) | hbody) | (rfl | rfl)
    · exact statement_has_root ctx _ _ _ exits continuation
    · rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
    · have child := fun ex co => prepIH _ _ ex co hprep
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
    · rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
    · have child := fun ex co => bodyIH _ _ ex co hbody
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
    · rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
    · rw [Certificate.statement.eq_def]
      repeat' first
        | exact child _ _
        | (apply hasNode_left (child _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply hasNode_right; intro _)
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | call | ret | breakLoop | continueLoop =>
    all_goals
      simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
      subst source
      exact statement_has_root ctx _ _ _ exits continuation

end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
