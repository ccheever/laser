import S6.SurfaceFlow

/-!
[inferred] Fuel searches finite paths of the generic source machine. The semantic
relation itself has no fuel bound. Failures retain their actual final context.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — full surface witnesses.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1

def executeOutcome (layouts : List Layout) (p : Program) (fuel : Nat)
    (statements : List Stmt) (c : Context) : EvalM Machine :=
  runMachine layouts p fuel {control := .statements statements,context := c}

def execute (layouts : List Layout) (p : Program) (fuel : Nat)
    (statements : List Stmt) (c : Context) : EvalM (Flow × Context) := do
  let m ← executeOutcome layouts p fuel statements c
  match m.control,m.stack with
  | .flow flow,[] => pure (flow,m.context)
  | .failed e,[] => throw e
  | _,_ => throw (.invalid "unfinished source machine")

/-- Every successful search constructs a finite source path and hence an ErasedExec
witness. No named source function is recognized by the machine or this proof. -/
theorem execute_erased (run : execute layouts p fuel statements c = .ok (flow,final)) :
    ErasedExec layouts p statements c flow final := by
  unfold execute at run
  cases hr : executeOutcome layouts p fuel statements c with
  | error e => simp [hr,Bind.bind,Except.bind] at run
  | ok m =>
    simp only [hr,Bind.bind,Except.bind] at run
    cases m with | mk control context stack loans readonly =>
      cases control <;> cases stack <;> try cases run
      next =>
        have steps : MachineExec layouts p statements c flow context := ⟨loans,readonly,runMachine_sound hr⟩
        cases flow with
        | normal => simpa using ErasedExec.machineNormal steps (ErasedExec.nil (layouts := layouts) (p := p))
        | returned v => exact .machineExit steps (by intro h; cases h)
        | breakLoop => exact .machineExit steps (by intro h; cases h)
        | continueLoop => exact .machineExit steps (by intro h; cases h)

/-- Exact soundness retains the entire permission state; no reconstruction from
an annotation-erased body is used. -/
theorem execute_sound (run : executeOutcome layouts p fuel statements c = .ok final) :
    Exec layouts p {control := .statements statements,context := c} final :=
  Exact.execute_sound run

theorem execute_complete (execution : Exec layouts p initial final) :
    ∃ fuel, runMachine layouts p fuel initial = .ok final := Exact.execute_complete execution

theorem execute_deterministic (first : Exec layouts p initial a) (second : Exec layouts p initial b) :
    a = b := Exact.deterministic first second

theorem execute_traps (run : executeOutcome layouts p fuel statements c =
    .ok {control := .failed (.trap code),context := final,localLoans := loans,readonly := readonly}) : MachineTraps layouts p statements c code final :=
  ⟨loans,readonly,runMachine_sound run⟩

#print axioms execute_erased
#print axioms execute_traps
end S6.Surface
