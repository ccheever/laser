import S6.SurfacePaths

-- @ref LLP 0002.003#4-sequence-gates-and-cost — exact argument preparation, callee permissions and caller restoration.
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def readonlyParams (fn : Function) : List String := (fn.params.filter (fun p => !p.inout_)).map (·.name)

def calleeScope (fn : Function) (caller : Context) (bindings : List (String × Val)) : Scope :=
  ⟨callEntry caller bindings,[],readonlyParams fn⟩

/-- Preparation includes argument effects and reservations in written order.
The saved lists are the caller's lists, not fresh empty lists. -/
def ArgumentsPath (layouts : List Layout) (p : Program) (fn : Function)
    (params : List Param) (args : List Expr) (bindings : List (String × Val))
    (copies : List (String × String)) (reservations : List (String × Bool))
    (loans : List String) (s entry : Scope) (caller : Context) (allCopies : List (String × String)) : Prop :=
  ∀ stack, MachineSteps layouts p
    (beginArguments (s.machine (.value .unit) stack) fn params args bindings copies reservations loans)
    (entry.machine (.statements fn.body) (.callReturn caller allCopies loans s.readonly :: stack))

theorem arguments_control (s : Scope) (a b : Control) (stack : List Kont) :
    beginArguments (s.machine a stack) fn params args bindings copies reservations loans =
    beginArguments (s.machine b stack) fn params args bindings copies reservations loans := by
  cases params <;> cases args <;> rfl

namespace ArgumentsPath

theorem nil : ArgumentsPath layouts p fn [] [] bindings copies reservations loans s
    (calleeScope fn {s.context with reservations := reservations} bindings)
    {s.context with reservations := reservations} copies := by
  intro stack
  exact .refl

theorem cons (value : ExprPath layouts p arg s v t) (readonly : t.readonly = s.readonly)
    (prepared : prepareArgument t.context t.loans t.readonly param arg v = .ok (pv,root,borrowed,borrowedLocals))
    (rest : ArgumentsPath layouts p fn params args (bindings ++ [(param.name,pv)])
      (match root with | none => copies | some root => copies ++ [(param.name,root)])
      reservations loans {t with context := {t.context with reservations := borrowed},loans := borrowedLocals}
      entry caller allCopies) :
    ArgumentsPath layouts p fn (param :: params) (arg :: args) bindings copies reservations loans
      s entry caller allCopies := by
  intro stack
  have evaluated := value (.argument fn param arg params args bindings copies reservations loans :: stack)
  change MachineSteps layouts p (s.machine (.expression arg)
    (.argument fn param arg params args bindings copies reservations loans :: stack)) _
  apply path_trans evaluated
  have step : machineStep layouts p
      (t.machine (.value v) (.argument fn param arg params args bindings copies reservations loans :: stack)) =
      beginArguments ({t with context := {t.context with reservations := borrowed},loans := borrowedLocals}.machine
        (.value .unit) stack) fn params args (bindings ++ [(param.name,pv)])
        (match root with | none => copies | some root => copies ++ [(param.name,root)]) reservations loans := by
    simp only [machineStep,Scope.machine,prepared]
    cases root <;> cases params <;> cases args <;> rfl
  refine .next step ?_
  cases root <;> simpa only [readonly] using rest stack

end ArgumentsPath

namespace ExprPath

theorem call (lookup : p.find? (·.name == fn.name) = some fn)
    (arguments : ArgumentsPath layouts p fn fn.params args [] [] s.context.reservations s.loans s entry caller copies)
    (body : BodyPath layouts p fn.body entry (.returned result) middle)
    (copy : copyOut caller middle.context copies = .ok final) :
    ExprPath layouts p (.call fn.name args) s result {s with context := final} := by
  intro stack
  have first : machineStep layouts p (s.machine (.expression (.call fn.name args)) stack) =
      beginArguments (s.machine (.value .unit) stack) fn fn.params args [] [] s.context.reservations s.loans := by
    simp only [machineStep,Scope.machine,lookup]
    exact arguments_control _ _ _ _
  refine .next first (path_trans (arguments stack) (path_trans
    (body (.callReturn caller copies s.loans s.readonly :: stack)) ?_))
  exact .next (by simp [machineStep,Scope.machine,copy]) .refl

theorem callNormal (lookup : p.find? (·.name == fn.name) = some fn)
    (arguments : ArgumentsPath layouts p fn fn.params args [] [] s.context.reservations s.loans s entry caller copies)
    (body : BodyPath layouts p fn.body entry .normal middle)
    (copy : copyOut caller middle.context copies = .ok final) :
    ExprPath layouts p (.call fn.name args) s .unit {s with context := final} := by
  intro stack
  have first : machineStep layouts p (s.machine (.expression (.call fn.name args)) stack) =
      beginArguments (s.machine (.value .unit) stack) fn fn.params args [] [] s.context.reservations s.loans := by
    simp only [machineStep,Scope.machine,lookup]
    exact arguments_control _ _ _ _
  refine .next first (path_trans (arguments stack) (path_trans
    (body (.callReturn caller copies s.loans s.readonly :: stack)) ?_))
  exact .next (by simp [machineStep,Scope.machine,copy]) .refl

/-- Default scalar arguments are copies; callee readonly metadata is installed
from the signature and survives the separately proved body. -/
theorem callScalar (lookup : p.find? (·.name == fn.name) = some fn)
    (params : fn.params = [⟨name,ty,false⟩])
    (value : ExprPath layouts p actual s (.scalar kind v) s)
    (body : BodyPath layouts p fn.body (calleeScope fn s.context [(name,.scalar kind v)])
      (.returned result) middle)
    (heap : middle.context.heap = s.context.heap) :
    ExprPath layouts p (.call fn.name [actual]) s result s := by
  have args : ArgumentsPath layouts p fn fn.params [actual] [] [] s.context.reservations s.loans s
      (calleeScope fn s.context [(name,.scalar kind v)]) s.context [] := by
    rw [params]
    apply ArgumentsPath.cons value rfl (by rfl)
    exact ArgumentsPath.nil
  have copy : copyOut s.context middle.context [] = .ok s.context := by
    simp [copyOut,callExit,heap,List.foldlM,Pure.pure,Except.pure]
  simpa using call lookup args body copy

theorem andThen (left : ExprPath layouts p lhs s (.bool a) s)
    (right : ExprPath layouts p rhs s (.bool b) s) :
    ExprPath layouts p (.binary .andThen lhs rhs) s (.bool (a && b)) s := by
  cases a
  · exact shortStop left (Or.inl rfl) rfl
  · exact shortNext left right (Or.inl rfl) rfl

theorem orElse (left : ExprPath layouts p lhs s (.bool a) s)
    (right : ExprPath layouts p rhs s (.bool b) s) :
    ExprPath layouts p (.binary .orElse lhs rhs) s (.bool (a || b)) s := by
  cases a
  · exact shortNext left right (Or.inr rfl) rfl
  · exact shortStop left (Or.inr rfl) rfl

end ExprPath
end S6.Surface
