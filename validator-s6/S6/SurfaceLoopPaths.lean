import S6.SurfacePaths

-- @ref LLP 0002.003#4-sequence-gates-and-cost — finite loop replay checks actual annotations at Pilot's timing.
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def ClausesHold (layouts : List Layout) (p : Program) (inv : List Expr) (s : Scope) : Prop :=
  ∀ clause ∈ inv, ExprPath layouts p clause s (.bool true) s

theorem invariants_control (s : Scope) (a b : Control) (stack : List Kont) :
    beginInvariants (s.machine a stack) e inv remaining rank body rest previous flow =
    beginInvariants (s.machine b stack) e inv remaining rank body rest previous flow := by
  cases remaining <;> cases flow <;> rfl

theorem invariants_path (holds : ClausesHold layouts p remaining s) :
    ∀ stack, MachineSteps layouts p
      (beginInvariants (s.machine (.value .unit) stack) e inv remaining rank body rest previous flow)
      (afterInvariants (s.machine (.value .unit) stack) e inv rank body rest previous flow) := by
  induction remaining with
  | nil => intro stack; exact .refl
  | cons clause remaining ih =>
    intro stack
    have value := holds clause (by simp)
    have restHolds : ClausesHold layouts p remaining s := by
      intro clause member
      exact holds clause (by simp [member])
    change MachineSteps layouts p (s.machine (.expression clause)
      (.whileInvariant e inv remaining rank body rest previous flow :: stack)) _
    apply path_trans (value _)
    have step : machineStep layouts p (s.machine (.value (.bool true))
        (.whileInvariant e inv remaining rank body rest previous flow :: stack)) =
        beginInvariants (s.machine (.value .unit) stack) e inv remaining rank body rest previous flow := by
      simp only [machineStep,Scope.machine,Val.asBool]
      exact invariants_control _ _ _ _
    exact .next step (ih restHolds stack)

/-- Starts immediately before the condition, after a successful invariant check.
The previous rank is retained across the body and checked on the next true test. -/
def LoopTestPath (layouts : List Layout) (p : Program) (e : Expr) (inv : List Expr) (rank : Expr)
    (body rest : List Stmt) (previous : Option Int) (s : Scope) (flow : Flow) (t : Scope) : Prop :=
  ∀ stack, MachineSteps layouts p
    (s.machine (.expression e) (.whileTest e inv rank body rest previous :: stack))
    (t.machine (.flow flow) stack)

namespace LoopTestPath

theorem stop (test : ExprPath layouts p e s (.bool false) s)
    (tail : BodyPath layouts p rest s flow final) :
    LoopTestPath layouts p e inv rank body rest previous s flow final := by
  intro stack
  exact path_trans (test _) (.next rfl (tail stack))

theorem next (test : ExprPath layouts p e s (.bool true) s)
    (measure : ExprPath layouts p rank s value s) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : BodyPath layouts p body s mode middle)
    (back : mode = .normal ∨ mode = .continueLoop)
    (invariants : ClausesHold layouts p inv middle)
    (tail : LoopTestPath layouts p e inv rank body rest (some current) middle flow final) :
    LoopTestPath layouts p e inv rank body rest previous s flow final := by
  intro stack
  apply path_trans (test _)
  refine .next rfl (path_trans (measure (.whileRank e inv rank body rest previous :: stack)) ?_)
  have enter : machineStep layouts p (s.machine (.value value) (.whileRank e inv rank body rest previous :: stack)) =
      s.machine (.statements body) (.whileBody e inv rank body rest (some current) :: stack) := by
    simp [machineStep,Scope.machine,integer,valid]
  refine .next enter (path_trans (bodyRun _) ?_)
  rcases back with rfl | rfl
  · refine .next ?_ (path_trans (invariants_path (e := e) (inv := inv) (rank := rank)
      (body := body) (rest := rest) (previous := some current) (flow := .normal) invariants stack) (tail stack))
    simp only [machineStep,Scope.machine,Id.run]
    exact invariants_control _ _ _ _
  · refine .next ?_ (path_trans (invariants_path (e := e) (inv := inv) (rank := rank)
      (body := body) (rest := rest) (previous := some current) (flow := .continueLoop) invariants stack) (tail stack))
    simp only [machineStep,Scope.machine,Id.run]
    exact invariants_control _ _ _ _

theorem return_ (test : ExprPath layouts p e s (.bool true) s)
    (measure : ExprPath layouts p rank s value s) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : BodyPath layouts p body s (.returned result) final) :
    LoopTestPath layouts p e inv rank body rest previous s (.returned result) final := by
  intro stack
  apply path_trans (test _)
  refine .next rfl (path_trans (measure (.whileRank e inv rank body rest previous :: stack)) ?_)
  have enter : machineStep layouts p (s.machine (.value value) (.whileRank e inv rank body rest previous :: stack)) =
      s.machine (.statements body) (.whileBody e inv rank body rest (some current) :: stack) := by
    simp [machineStep,Scope.machine,integer,valid]
  exact .next enter (path_trans (bodyRun _) (.next rfl .refl))

theorem break_ (test : ExprPath layouts p e s (.bool true) s)
    (measure : ExprPath layouts p rank s value s) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : BodyPath layouts p body s .breakLoop middle)
    (invariants : ClausesHold layouts p inv middle)
    (tail : BodyPath layouts p rest middle flow final) :
    LoopTestPath layouts p e inv rank body rest previous s flow final := by
  intro stack
  apply path_trans (test _)
  refine .next rfl (path_trans (measure (.whileRank e inv rank body rest previous :: stack)) ?_)
  have enter : machineStep layouts p (s.machine (.value value) (.whileRank e inv rank body rest previous :: stack)) =
      s.machine (.statements body) (.whileBody e inv rank body rest (some current) :: stack) := by
    simp [machineStep,Scope.machine,integer,valid]
  refine .next enter (path_trans (bodyRun _) ?_)
  refine .next ?_ (path_trans (invariants_path (e := e) (inv := inv) (rank := rank)
    (body := body) (rest := rest) (previous := some current) (flow := .breakLoop) invariants stack) (tail stack))
  simp only [machineStep,Scope.machine,Id.run]
  exact invariants_control _ _ _ _

end LoopTestPath

namespace BodyPath

theorem loop (invariants : ClausesHold layouts p [inv] s)
    (run : LoopTestPath layouts p e [inv] rank body rest none s flow final) :
    BodyPath layouts p (.loop e inv rank body :: rest) s flow final := by
  intro stack
  have enter : machineStep layouts p (s.machine (.statements (.loop e inv rank body :: rest)) stack) =
      beginInvariants (s.machine (.value .unit) stack) e [inv] [inv] rank body rest none .normal := by
    simp only [machineStep,Scope.machine,Id.run]
    exact invariants_control _ _ _ _
  exact .next enter (path_trans (invariants_path invariants stack) (run stack))

theorem annotatedLoop (invariants : ClausesHold layouts p inv s)
    (run : LoopTestPath layouts p e inv rank body rest none s flow final) :
    BodyPath layouts p (.annotatedLoop e inv rank body :: rest) s flow final := by
  intro stack
  have enter : machineStep layouts p (s.machine (.statements (.annotatedLoop e inv rank body :: rest)) stack) =
      beginInvariants (s.machine (.value .unit) stack) e inv inv rank body rest none .normal := by
    simp only [machineStep,Scope.machine,Id.run]
    exact invariants_control _ _ _ _
  exact .next enter (path_trans (invariants_path invariants stack) (run stack))

end BodyPath
end S6.Surface
