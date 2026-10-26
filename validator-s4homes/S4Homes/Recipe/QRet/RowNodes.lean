import S4Homes.Recipe.QRet.RowTail
import Validator.Lower.FragmentV1.Simulation.Statements.NodeUniqueness

/-!
[observed] S3 node-identity projection for configured recipes. Home widths
and omitted zeroing change instructions while preserving structural keys.
-- @ref LLP 0002.003#118-s4-the-route — identify each configured control node uniquely.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

abbrev NodeKey := Simulation.Statements.NodeKey
abbrev statementKeys := Simulation.Statements.statementKeys
abbrev resolvedKey := Simulation.Statements.resolvedKey
abbrev functionKeys := Simulation.Statements.functionKeys

def nodeKey (node : SymbolicNode) : NodeKey := (node.function,node.path,node.source)

 def NoNodes (action : Build α) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) → output.nodes = input.nodes

theorem nodes_pure (value : α) : NoNodes (pure value) := by
  intro input actual output h
  cases h
  rfl

theorem nodes_lift (action : LowerM α) : NoNodes (monadLift action) := by
  intro input actual output h
  cases action with
  | error e => cases h
  | ok value => cases h; rfl

theorem nodes_bind (action : Build α) (next : α → Build β)
    (ha : NoNodes action) (hb : ∀ value, NoNodes (next value)) : NoNodes (action >>= next) := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, hfirst, hnext⟩ := (bind_ok _ _ _).mp h
  exact (hb pair.1 pair.2 value output hnext).trans (ha input pair.1 pair.2 hfirst)

theorem nodes_emit (item : Item) : NoNodes (emit item) := by
  intro input value output h
  cases h
  rfl

theorem nodes_freshLabel : NoNodes freshLabel := by
  intro input value output h
  cases h
  rfl

theorem nodes_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (hy : NoNodes yes) (hn : NoNodes no) : NoNodes (if condition then yes else no) := by
  split <;> assumption

theorem nodes_forIn (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (h : ∀ value acc, NoNodes (body value acc)) : NoNodes (forIn xs initial body) := by
  induction xs generalizing initial with
  | nil => exact nodes_pure _
  | cons value xs ih =>
    rw [List.forIn_cons]
    exact nodes_bind _ _ (h value initial) (fun step => by
      cases step with
      | done result => exact nodes_pure _
      | yield result => exact ih result)

theorem nodes_constant (dst : Arm64.Reg) (value : Addr) : NoNodes (constant dst value) := by
  unfold constant
  apply nodes_bind _ _ (nodes_emit _)
  intro _
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply nodes_bind
  · apply nodes_forIn
    intro k acc
    split
    · exact nodes_bind _ _ (nodes_emit _) (fun _ => nodes_pure _)
    · exact nodes_pure _
  · intro _; exact nodes_pure _

theorem nodes_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg)
    (offset : Nat) : NoNodes (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact nodes_emit _
  · exact nodes_bind _ _ (nodes_constant _ _) (fun _ =>
      nodes_bind _ _ (nodes_emit _) (fun _ => nodes_emit _))

theorem nodes_slot (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) :
    NoNodes (slot load r frame offset) := nodes_memoryAt _ _ _ _ _

theorem nodes_normalize (r : Arm64.Reg) (ty : Ty) : NoNodes (normalize r ty) := by
  unfold normalize
  split
  · exact nodes_emit _
  · exact nodes_pure _

theorem nodes_signedExtend (r : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    NoNodes (signedExtend r ty sign) := by
  unfold signedExtend
  split
  · exact nodes_emit _
  · exact nodes_pure _

theorem nodes_readHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    NoNodes (readHome options frame home dst) := by
  unfold readHome
  repeat' first
    | exact nodes_pure _
    | exact nodes_emit _
    | exact nodes_lift _
    | exact nodes_slot _ _ _ _
    | exact nodes_memoryAt _ _ _ _ _
    | refine nodes_bind _ _ ?_ (fun value => ?_)
    | apply nodes_if
    | split

theorem nodes_writeHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (src : Arm64.Reg) :
    NoNodes (writeHome options frame home src) := by
  unfold writeHome
  repeat' first
    | exact nodes_pure _
    | exact nodes_emit _
    | exact nodes_lift _
    | exact nodes_slot _ _ _ _
    | exact nodes_memoryAt _ _ _ _ _
    | refine nodes_bind _ _ ?_ (fun value => ?_)
    | apply nodes_if
    | split

theorem nodes_bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    NoNodes (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  dsimp only
  split
  · intro input value output h; cases h
  · split
    · split
      · exact nodes_constant _ _
      · exact nodes_emit _
    · exact nodes_bind _ _ (nodes_lift _) (fun _ => nodes_slot _ _ _ _)

set_option maxHeartbeats 2000000
theorem nodes_operand (ctx : Context) (depth : Nat) (rhs : Expr) (fallback : Build Unit)
    (good : NoNodes fallback) : NoNodes (operandAction ctx depth rhs fallback) := by
  cases rhs
  all_goals try (cases ‹Value›)
  all_goals simp only [operandAction]
  all_goals repeat' first
    | assumption
    | exact nodes_pure _
    | exact nodes_emit _
    | exact nodes_lift _
    | exact nodes_constant _ _
    | exact nodes_normalize _ _
    | exact nodes_signedExtend _ _ _
    | exact nodes_slot _ _ _ _
    | exact nodes_readHome _ _ _ _
    | exact nodes_bufferPart _ _ _ _
    | refine nodes_bind _ _ ?_ (fun value => ?_)
    | split
    | (intro input value output h; cases h <;> rfl)

theorem nodes_binary (ty : Ty) (op : BinOp) (sign : Signedness) :
    NoNodes (R3.ExpressionProof.binaryAction ty op sign) := by
  cases op <;> simp only [R3.ExpressionProof.binaryAction]
  all_goals repeat' first
    | assumption
    | exact nodes_pure _
    | exact nodes_emit _
    | exact nodes_lift _
    | exact nodes_constant _ _
    | exact nodes_normalize _ _
    | exact nodes_signedExtend _ _ _
    | exact nodes_slot _ _ _ _
    | exact nodes_readHome _ _ _ _
    | exact nodes_bufferPart _ _ _ _
    | refine nodes_bind _ _ ?_ (fun value => ?_)
    | split
    | (intro input value output h; cases h <;> rfl)

attribute [local irreducible] recipeExpression

theorem nodes_expression (ctx : Context) (depth : Nat) (expr : Expr) :
    NoNodes (recipeExpression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · exact nodes_bind _ _ (nodes_lift _) (fun _ => nodes_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [recipeExpression] <;> split <;>
      first | exact nodes_constant _ _ | (intro input value output h; cases h)
  | len buffer =>
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · exact nodes_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := nodes_expression ctx (depth+1) arg
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact nodes_pure _
        | exact nodes_emit _
        | exact nodes_lift _
        | exact nodes_normalize _ _
        | exact nodes_signedExtend _ _ _
        | (refine nodes_bind _ _ ?_ (fun value => ?_))
        | apply nodes_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := nodes_expression ctx (depth+1) lhs
    have hb := nodes_expression ctx (depth+1) rhs
    rw [binary_recipe]
    repeat' first
    | assumption
    | exact nodes_operand _ _ _ _ hb
    | exact nodes_binary _ _ _
    | exact nodes_pure _
    | exact nodes_lift _
    | refine nodes_bind _ _ ?_ (fun value => ?_)
    | split
    | (intro input value output h; cases h <;> rfl)
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := nodes_expression ctx (depth+1) lhs
    all_goals have hb := nodes_expression ctx (depth+1) rhs
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact nodes_pure _
      | exact nodes_emit _
      | exact nodes_freshLabel
      | (refine nodes_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := nodes_expression ctx (depth+1) arg
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact nodes_pure _
      | exact nodes_emit _
      | exact nodes_lift _
      | exact nodes_constant _ _
      | exact nodes_normalize _ _
      | exact nodes_signedExtend _ _ _
      | exact nodes_freshLabel
      | (refine nodes_bind _ _ ?_ (fun value => ?_))
      | apply nodes_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [recipeExpression]
    all_goals split <;> (intro input value output h; cases h)
termination_by structural expr

theorem nodes_homePointer (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    NoNodes (homePointer frame home dst) := by
  unfold homePointer
  split
  · exact nodes_slot _ _ _ _
  · exact nodes_bind _ _ (nodes_constant _ _) (fun _ => nodes_emit _)

theorem nodes_fieldAddress (ctx : Context) (buffer : Name) (layout : Layout) (field : Field) :
    NoNodes (fieldAddress ctx buffer layout field) := by
  unfold fieldAddress
  repeat' (first
    | exact nodes_pure _
    | exact nodes_constant _ _
    | exact nodes_emit _
    | exact nodes_bufferPart _ _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | apply nodes_if)

theorem nodes_spill (frame : FunctionFrame) (load : Bool) : NoNodes (spill frame load) := by
  unfold spill
  apply nodes_bind
  · apply nodes_forIn
    intro home acc
    split
    · exact nodes_bind _ _ (nodes_slot _ _ _ _) (fun _ => nodes_pure _)
    · exact nodes_pure _
  · intro _; exact nodes_pure _

theorem nodes_prepareArgument (ctx : Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    NoNodes (recipePrepareArgument ctx callee param arg) := by
  unfold recipePrepareArgument
  split
  all_goals (repeat' (first
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_expression _ _ _
    | exact nodes_slot _ _ _ _
    | exact nodes_homePointer _ _ _
    | exact nodes_bufferPart _ _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | (refine nodes_forIn _ _ _ (fun value acc => ?_))
    | apply nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl)))

theorem nodes_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg) :
    NoNodes (S4Homes.recipeCall ctx path continuation destinations name args) := by
  unfold S4Homes.recipeCall
  repeat' (first
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_spill _ _
    | exact nodes_freshLabel
    | exact nodes_emit _
    | exact nodes_slot _ _ _ _
    | exact nodes_writeHome _ _ _ _
    | exact nodes_prepareArgument _ _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | (refine nodes_forIn _ _ _ (fun value acc => ?_))
    | apply nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl))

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

attribute [local irreducible] NodeCode NoNodes recipeStatement

theorem statement_nodeKeys (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) :
    NodeCode (recipeStatement ctx path exits continuation stmt) (statementKeys ctx.fn.name path stmt) := by
  induction stmt generalizing path exits continuation
  all_goals unfold statementKeys
  all_goals rw [recipeStatement, Simulation.Statements.statementKeys.eq_def]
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
          | exact nodes_writeHome _ _ _ _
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
    | exact nodes_writeHome _ _ _ _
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
