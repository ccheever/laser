import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.Simulation.Statements.ErasedSource

/-!
[inferred] Four independent obligations at the frozen StatementSteps boundary.
Selectors describe source syntax and successful false-test evaluation only;
they supply no machine execution, successor relation or continuation oracle.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — split data updates, erasures and structured exits without changing source timing.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1

inductive DataStatement : Stmt → Prop where
  | assign (destination : Name) (value : Expr) : DataStatement (.assign destination value)
  | load (destination buffer : Name) (index : Expr) (field : Name) (check : Check) :
      DataStatement (.load destination buffer index field check)
  | store (buffer : Name) (index : Expr) (field : Name) (value : Expr) (check : Check) :
      DataStatement (.store buffer index field value check)

inductive JumpStatement : Stmt → Prop where
  | breakLoop : JumpStatement .breakLoop
  | continueLoop : JumpStatement .continueLoop

def AtStatement (select : Stmt → Prop) (ir : Config) : Prop :=
  ∃ statement rest, select statement ∧ ir.todo = .stmt statement :: rest

/-- Break completion checks invariants after the jump; false tests leave
without the body's rank checks. Both still owe the complete outer destination. -/
inductive LoopExitCase (ir : Config) : Prop where
  | falseTest (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
      (previous : Option (List Nat)) (rest : List Task)
      (todo : ir.todo = .loopTest prep condition ann body previous :: rest)
      (evaluated : evalBool ir.frame ir.state condition = .ok false) : LoopExitCase ir
  | breakDone (ann : LoopAnn) (rest : List Task)
      (todo : ir.todo = .loopBreak ann :: rest) : LoopExitCase ir

/-- The original small-step obligation, restricted only by a case selector.
In particular, the result retains the entire StateRel and located Word.Segment. -/
def CaseSteps (p : Program) (image : Image) (select : Config → Prop) : Prop :=
  ∀ a ir next s, StateRel p image a ir s → ¬ FrameTransfer ir → select ir →
    step p ir = .next next → SafeTransition p a ir.state next.state →
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t

def DataSteps (p : Program) (image : Image) : Prop :=
  CaseSteps p image (AtStatement DataStatement)

def FallthroughSteps (p : Program) (image : Image) : Prop :=
  CaseSteps p image (AtStatement AtomicErased)

def LoopExitSteps (p : Program) (image : Image) : Prop :=
  CaseSteps p image LoopExitCase

def JumpSteps (p : Program) (image : Image) : Prop :=
  CaseSteps p image (AtStatement JumpStatement)

end Validator.Lower.FragmentV1.Simulation.Statements
