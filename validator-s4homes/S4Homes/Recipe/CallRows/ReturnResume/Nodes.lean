import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.Build
import S4Homes.Recipe.Functions
import S4Homes.Recipe.Resolution
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.SourceControl

/-!
[observed] Port of S3's node-coverage induction over actual configured builds; the
source continuation lemma is reused unchanged. No legacy certificate enters.
-- @ref LLP 0002.003#118-s4-the-route — preserve complete suspended continuations.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Frames (resumed lookup_function)
open Encode (Item Label)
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

attribute [local irreducible] HasNode S4Homes.recipeExpression

theorem statement_has_root (ctx : Context) (stmt : Stmt) (path : List Nat) (tail : List ControlPoint)
    (exits : Exits) (continuation : ControlPoint) :
    HasNode ctx.fn.name ⟨path, .statement stmt, tail⟩ (S4Homes.recipeStatement ctx path exits continuation stmt) := by
  rw [S4Homes.recipeStatement.eq_def]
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
    | exact tail_writeHome _ _ _ _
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
    HasNode ctx.fn.name source (S4Homes.recipeStatement ctx path exits continuation stmt) := by
  induction stmt generalizing path tail exits continuation with
  | seq first second firstIH secondIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with rfl | hfirst | hsecond
    · exact statement_has_root ctx _ _ _ exits continuation
    · have child := fun ex co => firstIH _ _ ex co hfirst
      rw [S4Homes.recipeStatement.eq_def]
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
      rw [S4Homes.recipeStatement.eq_def]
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
      rw [S4Homes.recipeStatement.eq_def]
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
    · rw [S4Homes.recipeStatement.eq_def]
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
      rw [S4Homes.recipeStatement.eq_def]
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
      rw [S4Homes.recipeStatement.eq_def]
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
    · rw [S4Homes.recipeStatement.eq_def]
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
      rw [S4Homes.recipeStatement.eq_def]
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
    · rw [S4Homes.recipeStatement.eq_def]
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
      rw [S4Homes.recipeStatement.eq_def]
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
    · rw [S4Homes.recipeStatement.eq_def]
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
    · rw [S4Homes.recipeStatement.eq_def]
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


attribute [local irreducible] S4Homes.recipeStatement

theorem function_has_source (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (source : ControlContext.Node) (member : source ∈ ControlContext.function fn) :
    HasNode fn.name source (S4Homes.recipeFunction atomicWide p allocation fn) := by
  unfold S4Homes.recipeFunction
  apply hasNode_right; intro layout
  apply hasNode_right; intro types
  dsimp only
  let ctx := Context.mk atomicWide p allocation fn layout types
    (layout.homes.foldl (fun map h => map.insert h.name h) {})
  rcases List.mem_append.mp member with body | finish
  · have child := statement_has_source ctx fn.body [] []
      (Exits.mk (returnLabel fn.name) (returnLabel fn.name) (returnLabel fn.name)) .endFunction source body
    repeat' first
      | exact child
      | (apply hasNode_left child; intro _;
          repeat' first
            | exact tail_pure _
            | exact tail_emit _
            | exact tail_addNode _ _ _ _ _ _
            | exact tail_slot _ _ _ _
            | exact tail_memoryAt _ _ _ _ _
            | exact tail_error _
            | refine tail_bind _ _ ?_ (fun _ => ?_)
            | apply tail_if
            | (apply tail_forIn; intro _ _)
            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
            | (dsimp only; split))
      | (apply hasNode_right; intro _)
      | (refine hasNode_if _ _ _ _ _ ?_ ?_)
  · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp finish
    rw [same]
    repeat' first
      | (apply hasNode_left (hasNode_add ctx _ _ _ _); intro _;
          repeat' first
            | exact tail_pure _
            | exact tail_emit _
            | exact tail_slot _ _ _ _
            | exact tail_memoryAt _ _ _ _ _
            | exact tail_error _
            | refine tail_bind _ _ ?_ (fun _ => ?_)
            | apply tail_if
            | (apply tail_forIn; intro _ _)
            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
            | (dsimp only; split))
      | (apply hasNode_right; intro _)
      | (refine hasNode_if _ _ _ _ _ ?_ ?_)

theorem except_bind_ok {action : Except ε α} {next : α → Except ε β} {result : β}
    (run : (action >>= next) = .ok result) : ∃ value, action = .ok value ∧ next value = .ok result := by
  cases action with
  | error e => cases run
  | ok value => exact ⟨value, rfl, run⟩

theorem mapM_result (f : α → Except ε β) (xs : List α) (ys : List β)
    (run : xs.mapM f = .ok ys) (x : α) (member : x ∈ xs) : ∃ y ∈ ys, f x = .ok y := by
  induction xs generalizing ys with
  | nil => cases member
  | cons head xs ih =>
    rw [List.mapM_cons] at run
    obtain ⟨value, first, rest⟩ := except_bind_ok run
    obtain ⟨tail, last, same⟩ := except_bind_ok rest
    have same : ys = value :: tail := (Except.ok.inj same).symm
    rw [same]
    rcases List.mem_cons.mp member with rfl | tailMember
    · exact ⟨value, List.mem_cons_self, first⟩
    · obtain ⟨other, otherMember, otherRun⟩ := ih tail last tailMember
      exact ⟨other, List.mem_cons_of_mem _ otherMember, otherRun⟩

theorem resolved_node_metadata (labels : Labels) (source : SymbolicNode) (node : NodeBoundary)
    (run : resolveNode labels source = .ok node) :
    node.function = source.function ∧ node.path = source.path ∧ node.source = source.source := by
  unfold resolveNode at run
  obtain ⟨start, _, h1⟩ := except_bind_ok run
  obtain ⟨finish, _, h2⟩ := except_bind_ok h1
  obtain ⟨returned, _, h3⟩ := except_bind_ok h2
  obtain ⟨broken, _, h4⟩ := except_bind_ok h3
  obtain ⟨continued, _, h5⟩ := except_bind_ok h4
  split at h5
  · cases h5
  · cases h5
    exact ⟨rfl, rfl, rfl⟩

theorem static_source_node (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (ir : Config) (fn : Function)
    (lookup : p.function ir.frame.function = .ok fn)
    (source : ControlContext.Node) (member : source ∈ ControlContext.function fn) :
    ∃ node ∈ image.nodes, node.function = ir.frame.function ∧
      node.path = source.path ∧ node.source = source.source := by
  obtain ⟨symbolic, labels, _, _, lowered, _, _, nodes, _⟩ := Validator.Lower.FragmentV1.S4Homes.Recipe.static_resolution static
  obtain ⟨fresh, output, _, _, functionRun, _, functionNodes, _⟩ := recipeProgram_member lowered lookup
  have run : (S4Homes.recipeFunction atomicWide p image.allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (S4Homes.recipeFunction atomicWide p image.allocation fn).run {fresh} with
    | error e => simp [recipeFunctionState, actual, bind, Except.bind] at functionRun
    | ok pair =>
      rcases pair with ⟨unitValue, state⟩
      cases unitValue
      have same : state = output := by
        simpa [recipeFunctionState, actual, bind, Except.bind, pure, Except.pure] using functionRun
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  have covered := function_has_source p image.allocation fn source member
  unfold HasNode at covered
  obtain ⟨symbolicNode, symbolicMember, function, path, sourceEq⟩ := covered {fresh} () output run
  obtain ⟨node, nodeMember, nodeRun⟩ := mapM_result (resolveNode labels) symbolic.nodes image.nodes nodes
    symbolicNode (functionNodes symbolicNode symbolicMember)
  have fields := resolved_node_metadata labels symbolicNode node nodeRun
  exact ⟨node, nodeMember, fields.1.trans (function.trans (lookup_function lookup).2),
    fields.2.1.trans path, fields.2.2.trans sourceEq⟩

theorem resumed_control_ghost (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (caller : Caller) (rest : List Caller)
    (callers : ir.callers = caller :: rest) :
    ∃ pc, ControlContext.Current p image a (resumed ir caller rest) (withPC t pc) := by
  have suspended := related.suspendedControl
  rw [callers] at suspended
  obtain ⟨fn, lookup, source, member, destinations, args, location, recipeCall, _, tail, _⟩ := suspended
  obtain ⟨target, targetMember, matched⟩ := Simulation.Frames.caller_continuation_node fn source member destinations
    ir.frame.function args location recipeCall caller.rest tail
  obtain ⟨node, nodeMember, function, path, sourceEq⟩ := static_source_node p candidate image static
    (resumed ir caller rest) fn lookup target targetMember
  exact ⟨a.imageBase + BitVec.ofNat 64 node.code.startByte,
    fn, lookup, target, targetMember, node, nodeMember, function, path, sourceEq, matched, rfl⟩


#print axioms static_source_node
#print axioms resumed_control_ghost
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
