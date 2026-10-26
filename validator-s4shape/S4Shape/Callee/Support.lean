import S4Shape.Callee.Expressions

-- @ref LLP 0002.003#118-s4-the-route — retain declared buffer support for pending returns through unchanged structured control.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1
open V2.ScanValues (exprBuffers DeclaredBuffer)

def returnBuffers : Stmt → List Name
  | .ret es => es.flatMap exprBuffers
  | .seq a b => returnBuffers a ++ returnBuffers b
  | .ite prep _ yes no => returnBuffers prep ++ returnBuffers yes ++ returnBuffers no
  | .while prep _ _ body => returnBuffers prep ++ returnBuffers body
  | _ => []

def taskReturnBuffers : Task → List Name
  | .stmt s => returnBuffers s
  | .branch _ yes no => returnBuffers yes ++ returnBuffers no
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    returnBuffers prep ++ returnBuffers body
  | .loopBreak _ => []

def TasksSupported (fn : Function) (tasks : List Task) : Prop :=
  ∀ task ∈ tasks, ∀ name ∈ taskReturnBuffers task, DeclaredBuffer fn name

def BodySupported (fn : Function) : Prop :=
  ∀ name ∈ returnBuffers fn.body, DeclaredBuffer fn name

/-- A small syntax certificate; no expression evaluator or well-founded
expression traversal is reduced in the kernel. -/
def directReturnExpr : Expr → Bool
  | .local _ | .lit _ => true
  | _ => false

def directReturns : Stmt → Bool
  | .ret es => es.all directReturnExpr
  | .seq a b => directReturns a && directReturns b
  | .ite prep _ yes no => directReturns prep && directReturns yes && directReturns no
  | .while prep _ _ body => directReturns prep && directReturns body
  | _ => true

theorem returnBuffers_empty_of_direct (stmt : Stmt) (direct : directReturns stmt = true) :
    returnBuffers stmt = [] := by
  induction stmt <;> simp only [directReturns,Bool.and_eq_true] at direct
  all_goals try {simp only [returnBuffers]}
  case seq a b left right => simp only [returnBuffers,left direct.1,right direct.2,List.nil_append]
  case ite prep cond yes no prepIH yesIH noIH =>
    simp only [returnBuffers,prepIH direct.1.1,yesIH direct.1.2,noIH direct.2,List.nil_append]
  case «while» prep cond ann body prepIH bodyIH =>
    simp only [returnBuffers,prepIH direct.1,bodyIH direct.2,List.nil_append]
  case ret es =>
    simp only [returnBuffers]
    induction es with
    | nil => rfl
    | cons e es ih =>
      have parts : directReturnExpr e = true ∧ es.all directReturnExpr = true := by
        simpa only [List.all_cons,Bool.and_eq_true] using direct
      have empty : exprBuffers e = [] := by
        cases e <;> simp_all [directReturnExpr,exprBuffers]
      simp only [List.flatMap_cons,empty,ih parts.2,List.nil_append]

theorem tasksSupported_cons (h : TasksSupported fn (task :: tasks)) :
    (∀ name ∈ taskReturnBuffers task, DeclaredBuffer fn name) ∧ TasksSupported fn tasks := by
  exact ⟨h task (by simp),fun t member => h t (by simp [member])⟩

theorem bodySupported_of_no_return_buffers (empty : returnBuffers fn.body = []) : BodySupported fn := by
  intro name member
  rw [empty] at member
  cases member

#print axioms tasksSupported_cons
end S4Shape.Callee
