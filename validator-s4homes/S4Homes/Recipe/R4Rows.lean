import S4Homes.Recipe.R4.IngressSyntax
import S4Homes.Recipe.R4.ReturnPlan
import S4Homes.Recipe.R4.TerminalReturn
import S4Homes.Recipe.Assembly

/-!
[observed] Transports R4's proved nozeroWide ingress and terminal rows to
atomicWide. Ingress semantics and every result-store/egress/ABI lemma are
unchanged. The only runtime premise is the recipe expression row already
required by Recipe.Rows. These theorems have no nozeroWide compilation or
legacy certificate premise.
-- @ref LLP 0002.003#118-s4-the-route — discharge the two atomic recipe boundary rows.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1Machine
open Simulation.Boundary
set_option Elab.async false

theorem ingress_syntax (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image) :
    Nonempty (R4.EntrySyntax p candidate image) :=
  R4Syntax.ingress_syntax p candidate image compiled

theorem terminal (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image)
    (expressions : ExpressionCorrect atomicWide p image) : TerminalCorrect p image := by
  intro a ir final s outcome observation relation halted observed _safe
  have h := boundary_static atomicWide p candidate image compiled
  obtain ⟨es,rest,ntok,nref,consumed,todo,callers,_finalShape,values,checked⟩ :=
    observable_step p a ir final outcome observation halted observed
  obtain ⟨e0,e1,e2,returnExpressions,eval0,eval1,eval2⟩ :=
    evalList_three ir.frame ir.state es _ _ _ values
  obtain ⟨node,member,function,source,pc⟩ := R4.terminal_node p image a ir s relation es rest todo
  obtain ⟨ctx,plan,context,pc⟩ := R4Syntax.return_plan p candidate image compiled a ir s relation callers
    node member function e0 e1 e2 (by simpa only [returnExpressions] using source) pc
  exact R4Syntax.terminal_return_plan p candidate image h
    (R4Syntax.expressionCorrect_to_terminal p candidate image expressions)
    a ir s relation callers ctx context e0 e1 e2 ntok nref consumed eval0 eval1 eval2
    plan pc observation checked

/-- Assemble the remaining recipe rows without either R4 hypothesis. -/
theorem rows_of_r3 (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image)
    (expressions : ExpressionCorrect atomicWide p image)
    (callEntry : ExpressionCorrect atomicWide p image → R3.CallEntryCorrect p image)
    (explicitReturn : ExpressionCorrect atomicWide p image → R3.ExplicitReturnCorrect p image)
    (implicitReturn : R3.ImplicitReturnCorrect p image)
    (returnResume : R3.ReturnResumeCorrect p image)
    (data : ExpressionCorrect atomicWide p image → R3.DataSteps p image)
    (fallthrough : R3.FallthroughSteps p image)
    (loopExit : ExpressionCorrect atomicWide p image → R3.LoopExitSteps p image)
    (jumps : R3.JumpSteps p image)
    (structural : R3.StructuralSteps p image)
    (tests : ExpressionCorrect atomicWide p image → R3.TestSteps p image) :
    Rows atomicWide p candidate image := {
  expressions, callEntry, explicitReturn, implicitReturn, returnResume, data,
  fallthrough, loopExit, jumps, structural, tests
  entrySyntax := ingress_syntax p candidate image compiled
  terminal := terminal p candidate image compiled }

#print axioms ingress_syntax
#print axioms terminal
#print axioms rows_of_r3
end Validator.Lower.FragmentV1.S4Homes.Recipe
