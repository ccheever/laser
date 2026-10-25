import Validator.Lower.FragmentV1.Simulation.Statements.DataMetadata

/-!
[inferred] Structural node identities are exactly the control-context tree,
independently of instruction sizes and fresh-label values. The key retains
function, path and source point; byte offsets are supplied by label resolution.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — tie structural labels to the complete source-control tree.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

abbrev NodeKey := Name × List Nat × ControlPoint

def nodeKey (node : SymbolicNode) : NodeKey := (node.function, node.path, node.source)

def statementKeys (fn : Name) (path : List Nat) (stmt : Stmt) : List NodeKey :=
  (fn, path, .statement stmt) ::
  match stmt with
  | .seq first second => statementKeys fn (path++[0]) first ++ statementKeys fn (path++[1]) second
  | .ite prep condition yes no =>
    statementKeys fn (path++[0]) prep ++ [(fn, path++[1], .branch condition yes no)] ++
    statementKeys fn (path++[2]) yes ++ statementKeys fn (path++[3]) no
  | .while prep condition ann body =>
    [(fn, path++[0], .loopHead prep condition ann body)] ++
    statementKeys fn (path++[1]) prep ++ [(fn, path++[2], .loopTest prep condition ann body)] ++
    statementKeys fn (path++[3]) body ++
    [(fn, path++[4], .loopNext prep condition ann body), (fn, path++[5], .loopBreak ann)]
  | _ => []
termination_by structural stmt

theorem statementKeys_control (fn : Name) (path : List Nat) (tail : List ControlPoint) (stmt : Stmt) :
    statementKeys fn path stmt =
      (ControlContext.statement path tail stmt).map (fun node => (fn, node.path, node.source)) := by
  induction stmt generalizing path tail with
  | seq first second ihFirst ihSecond =>
    simp only [statementKeys, ControlContext.statement, List.map_cons, List.map_append]
    rw [← ihFirst (path++[0]) (.statement second::tail), ← ihSecond (path++[1]) tail]
  | ite prep condition yes no ihPrep ihYes ihNo =>
    simp only [statementKeys, ControlContext.statement, List.map_cons, List.map_append, List.map_nil]
    rw [← ihPrep (path++[0]) (.branch condition yes no::tail),
      ← ihYes (path++[2]) tail, ← ihNo (path++[3]) tail]
  | «while» prep condition ann body ihPrep ihBody =>
    simp only [statementKeys, ControlContext.statement, List.map_cons, List.map_append, List.map_nil]
    rw [← ihPrep (path++[1]) (.loopTest prep condition ann body::tail),
      ← ihBody (path++[3]) (.loopNext prep condition ann body::tail)]
  | skip | assign destination value | guard condition site code | fact fact
  | invariant clause | checkAccess buffer index fields write check
  | loadLane destination buffer offset check | storeLane buffer offset value check
  | load destination buffer index field check | store buffer index field value check
  | call destinations function args site | ret values | breakLoop | continueLoop =>
    all_goals rfl

def NodeCode (action : Build α) (keys : List NodeKey) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) →
    output.nodes.map nodeKey = keys.reverse ++ input.nodes.map nodeKey

theorem nodeCode_of_noNodes {action : Build α} (h : NoNodes action) : NodeCode action [] := by
  intro input value output hr
  simp only [h input value output hr, List.reverse_nil, List.nil_append]

theorem nodeCode_bind (first : Build α) (next : α → Build β) (head tail : List NodeKey)
    (hf : NodeCode first head) (hn : ∀ value, NodeCode (next value) tail) :
    NodeCode (first >>= next) (head++tail) := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, hh, ht⟩ := (bind_ok _ _ _).mp h
  simp only [hn pair.1 pair.2 value output ht, hf input pair.1 pair.2 hh,
    List.reverse_append, List.append_assoc]

theorem nodeCode_prefix (first : Build α) (next : α → Build β) (keys : List NodeKey)
    (hf : NoNodes first) (hn : ∀ value, NodeCode (next value) keys) : NodeCode (first >>= next) keys :=
  nodeCode_bind first next [] keys (nodeCode_of_noNodes hf) hn

theorem nodeCode_cons (first : Build α) (next : α → Build β) (key : NodeKey) (keys : List NodeKey)
    (hf : NodeCode first [key]) (hn : ∀ value, NodeCode (next value) keys) :
    NodeCode (first >>= next) (key::keys) := nodeCode_bind first next [key] keys hf hn

theorem nodeCode_suffix (first : Build α) (next : α → Build β) (keys : List NodeKey)
    (hf : NodeCode first keys) (hn : ∀ value, NoNodes (next value)) : NodeCode (first >>= next) keys := by
  simpa only [List.append_nil] using
    nodeCode_bind first next keys [] hf (fun value => nodeCode_of_noNodes (hn value))

theorem nodeCode_addNode (ctx : Context) (path : List Nat) (point : ControlPoint)
    (startLabel endLabel : Label) (exits : Exits) :
    NodeCode (addNode ctx path point startLabel endLabel exits) [(ctx.fn.name, path, point)] := by
  intro input value output h
  cases h
  rfl

theorem nodeCode_if (condition : Prop) [Decidable condition] (yes no : Build α) (keys : List NodeKey)
    (hy : NodeCode yes keys) (hn : NodeCode no keys) : NodeCode (if condition then yes else no) keys := by
  split <;> assumption

attribute [local irreducible] NodeCode NoNodes expression statement

theorem statement_nodeKeys (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) :
    NodeCode (statement ctx path exits continuation stmt) (statementKeys ctx.fn.name path stmt) := by
  induction stmt generalizing path exits continuation
  all_goals rw [statement, statementKeys]
  all_goals try simp only [List.append_assoc, List.nil_append, List.cons_append]
  all_goals (repeat' (first
    | contradiction
    | apply_assumption
    | (refine nodeCode_cons _ _ _ _ ?_ ?_
       · exact nodeCode_addNode _ _ _ _ _ _)
    | (refine nodeCode_prefix _ _ _ ?_ ?_
       · first
          | exact nodes_pure _
          | exact nodes_lift _
          | exact nodes_freshLabel
          | exact nodes_emit _
          | exact nodes_expression _ _ _
          | exact nodes_writeHome _ _ _
          | exact nodes_slot _ _ _ _
          | exact nodes_fieldAddress _ _ _ _
          | exact nodes_memoryAt _ _ _ _ _
          | exact nodes_call _ _ _ _ _ _)
    | (refine nodeCode_suffix _ _ _ ?_ ?_
       · apply_assumption)
    | (refine nodeCode_bind _ _ _ _ ?_ ?_
       · apply_assumption)
    | apply nodeCode_of_noNodes
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_emit _
    | exact nodes_freshLabel
    | exact nodes_expression _ _ _
    | exact nodes_writeHome _ _ _
    | exact nodes_slot _ _ _ _
    | exact nodes_memoryAt _ _ _ _ _
    | exact nodes_fieldAddress _ _ _ _
    | exact nodes_call _ _ _ _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | (refine nodes_forIn _ _ _ (fun value acc => ?_))
    | apply nodes_if
    | (intro value)
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl)))

#print axioms statement_nodeKeys
#print axioms statementKeys_control
end Validator.Lower.FragmentV1.Simulation.Statements
