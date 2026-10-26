import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Origin

/-!
[inferred] Structural lowering preserves witnesses for old recipeCall nodes and
introduces a witness for each new recipeCall. Scope membership retains the complete
rank-erased tail rather than only the next source task.
-- @ref LLP 0002.003#34-producers — extract recipeCall setup at its actual structural position.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false

theorem keeps_expression (ctx : Context) (scope : List ControlContext.Node)
    (depth : Nat) (expr : Expr) : Keeps ctx scope (recipeExpression ctx depth expr) :=
  keeps_noNodes ctx scope _ (tail_expression _ _ _) (nodes_expression _ _ _)

theorem keeps_slot (ctx : Context) (scope : List ControlContext.Node)
    (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) :
    Keeps ctx scope (slot load r frame offset) :=
  keeps_noNodes ctx scope _ (tail_slot _ _ _ _) (nodes_slot _ _ _ _)

theorem keeps_writeHome (ctx : Context) (scope : List ControlContext.Node)
    (frame : FunctionFrame) (home : Home) (src : Arm64.Reg) :
    Keeps ctx scope (writeHome ctx.options frame home src) :=
  keeps_noNodes ctx scope _ (tail_writeHome _ _ _ _) (nodes_writeHome _ _ _ _)

theorem keeps_memoryAt (ctx : Context) (scope : List ControlContext.Node)
    (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg) (offset : Nat) :
    Keeps ctx scope (memoryAt load size rt base offset) :=
  keeps_noNodes ctx scope _ (tail_memoryAt _ _ _ _ _) (nodes_memoryAt _ _ _ _ _)

theorem keeps_fieldAddress (ctx : Context) (scope : List ControlContext.Node)
    (buffer : Name) (layout : Layout) (field : Field) :
    Keeps ctx scope (fieldAddress ctx buffer layout field) :=
  keeps_noNodes ctx scope _ (tail_fieldAddress _ _ _ _) (nodes_fieldAddress _ _ _ _)

theorem keeps_error (ctx : Context) (scope : List ControlContext.Node) (error : CompileError) :
    Keeps ctx scope (throw error : Build α) := by
  intro input value output run
  cases run

set_option maxHeartbeats 1000000
attribute [local irreducible] Keeps
set_option backward.isDefEq.respectTransparency true

theorem statement_keeps (ctx : Context) (scope : List ControlContext.Node)
    (stmt : Stmt) (path : List Nat) (tail : List ControlPoint) (exits : Exits)
    (cover : ∀ node ∈ ControlContext.statement path tail stmt, node ∈ scope) :
    Keeps ctx scope (recipeStatement ctx path exits (tail.headD .endFunction) stmt) := by
  induction stmt generalizing path tail exits
  case call destinations name args site =>
    apply call_statement_keeps
    exact cover _ (by simp [ControlContext.statement])
  case seq first second firstIH secondIH =>
    have firstKeeps := firstIH (path ++ [0]) (.statement second :: tail) exits (by
      intro node member
      exact cover node (List.mem_cons_of_mem _ (List.mem_append_left _ member)))
    have secondKeeps := secondIH (path ++ [1]) tail exits (by
      intro node member
      exact cover node (List.mem_cons_of_mem _ (List.mem_append_right _ member)))
    rw [recipeStatement.eq_def]
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun start => ?_)
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun finish => ?_)
    refine keeps_bind _ _ _ _ (keeps_emit _ _ _) (fun _ => ?_)
    refine keeps_bind _ _ _ _ (keeps_node _ _ _ _ _ _ _ (by intro destinations name args site h; cases h)) (fun _ => ?_)
    dsimp only
    exact keeps_bind _ _ _ _ firstKeeps (fun _ =>
      keeps_bind _ _ _ _ secondKeeps (fun _ => keeps_emit _ _ _))
  case ite prep condition yes no prepIH yesIH noIH =>
    have prepKeeps := prepIH (path ++ [0]) (.branch condition yes no :: tail) exits (by
      intro node member
      exact cover node (by
        simp only [ControlContext.statement, List.mem_cons, List.mem_append]
        exact Or.inr (Or.inl (Or.inl (Or.inl member)))))
    have yesKeeps := yesIH (path ++ [2]) tail exits (by
      intro node member
      exact cover node (by
        simp only [ControlContext.statement, List.mem_cons, List.mem_append]
        exact Or.inr (Or.inl (Or.inr member))))
    have noKeeps := noIH (path ++ [3]) tail exits (by
      intro node member
      exact cover node (List.mem_cons_of_mem _ (List.mem_append_right _ member)))
    rw [recipeStatement.eq_def]
    dsimp only
    repeat' first
      | exact prepKeeps
      | exact yesKeeps
      | exact noKeeps
      | exact keeps_emit _ _ _
      | exact keeps_fresh _ _
      | exact keeps_node _ _ _ _ _ _ _ (by intro destinations name args site h; cases h)
      | exact keeps_expression _ _ _ _
      | refine keeps_bind _ _ _ _ ?_ (fun value => ?_) <;> (try dsimp only)
  case «while» prep condition annotation body prepIH bodyIH =>
    rw [recipeStatement.eq_def]
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun start => ?_)
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun finish => ?_)
    refine keeps_bind _ _ _ _ (keeps_emit _ _ _) (fun _ => ?_)
    refine keeps_bind _ _ _ _ (keeps_node _ _ _ _ _ _ _ (by intro destinations name args site h; cases h)) (fun _ => ?_)
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun head => ?_)
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun test => ?_)
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun next => ?_)
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun broken => ?_)
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun bodyLabel => ?_)
    have prepKeeps := prepIH (path ++ [1]) (.loopTest prep condition annotation body :: tail)
      {exits with broken, continued := head} (by
        intro node member
        exact cover node (by
          simp only [ControlContext.statement, List.mem_cons, List.mem_append]
          exact Or.inr (Or.inl (Or.inl (Or.inl (Or.inr member))))))
    have bodyKeeps := bodyIH (path ++ [3]) (.loopNext prep condition annotation body :: tail)
      {exits with broken, continued := head} (by
        intro node member
        exact cover node (by
          simp only [ControlContext.statement, List.mem_cons, List.mem_append]
          exact Or.inr (Or.inl (Or.inr member))))
    repeat' first
      | exact prepKeeps
      | exact bodyKeeps
      | exact keeps_emit _ _ _
      | exact keeps_node _ _ _ _ _ _ _ (by intro destinations name args site h; cases h)
      | exact keeps_expression _ _ _ _
      | refine keeps_bind _ _ _ _ ?_ (fun value => ?_) <;> (try dsimp only)
  all_goals
    rw [recipeStatement.eq_def]
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun start => ?_)
    refine keeps_bind _ _ _ _ (keeps_fresh _ _) (fun finish => ?_)
    refine keeps_bind _ _ _ _ (keeps_emit _ _ _) (fun _ => ?_)
    refine keeps_bind _ _ _ _ (keeps_node _ _ _ _ _ _ _ (by intro destinations name args site h; cases h)) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact keeps_pure _ _ _
      | exact keeps_emit _ _ _
      | exact keeps_lift _ _ _
      | exact keeps_error _ _ _
      | exact keeps_expression _ _ _ _
      | exact keeps_slot _ _ _ _ _ _
      | exact keeps_writeHome _ _ _ _ _
      | exact keeps_fieldAddress _ _ _ _ _
      | exact keeps_memoryAt _ _ _ _ _ _ _
      | refine keeps_forIn _ _ _ _ _ (fun value acc => ?_)
      | refine keeps_bind _ _ _ _ ?_ (fun value => ?_) <;> (try dsimp only)
      | split

#print axioms statement_keeps
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
