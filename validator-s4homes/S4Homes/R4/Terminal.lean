import S4Homes.R3.ExpressionBridge
import S4Homes.R4.TerminalReturn
import S4Homes.Homes
import S4Homes.R4.TerminalContext
import S4Homes.R4.SyntaxReturnPlan

/-!
[inferred] Observable halts and the three source evaluations reuse S3's
inversion lemmas. Syntax extraction and wide expression evaluation are the
remaining rows; result stores, observation and ABI completion are proved here.
-- @ref LLP 0002.003#118-s4-the-route — retain all terminal monitors with wide homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false

/-- The actual resolved root-return syntax, including wide expression slices
and the unchanged compact egress. Contains no runtime execution premise. -/
def TerminalSyntaxCorrect (p : Program) (image : Image) : Prop :=
  ∀ (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (relation : S4Homes.StateRel p image a ir s) (hc : ir.callers = [])
    (node : NodeBoundary) (hm : node ∈ image.nodes) (hf : node.function = ir.frame.function)
    (e0 e1 e2 : Expr) (hs : node.source = .statement (.ret [e0,e1,e2]))
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 node.code.startByte),
    ∃ ctx, ∃ plan : ReturnPlan image ctx e0 e1 e2,
      ContextAt p image ir ctx ∧ s.machine.pc = a.imageBase+BitVec.ofNat 64 plan.b0

theorem terminal_syntax (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image) :
    TerminalSyntaxCorrect p image := by
  exact Syntax.return_plan p candidate image compiled

/-- Wide-load expression transport. The metadata and evaluation footprint
are exactly S3's; the data relation drops unconditional HomeStorage. -/
theorem terminal_expressions (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (homes : HomeLaws) : ExpressionCorrect p candidate image := by
  exact R3.expressionCorrect_to_r4 p candidate image
    (R3.expression_correct p candidate image (R3.static_of_compile p candidate image compiled) homes)

theorem terminal_of_rows (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (syntaxRow : TerminalSyntaxCorrect p image)
    (expressions : ExpressionCorrect p candidate image) :
    ∀ a ir final s outcome observation, S4Homes.StateRel p image a ir s →
      step p ir = .halt outcome final →
      observeResult a ⟨outcome, final⟩ = some observation →
      SafeTransition p a ir.state final.state → MachineCompletion image a s observation := by
  intro a ir final s outcome observation relation halted observed _safe
  have h := static_of_compiled p candidate image compiled
  obtain ⟨es,rest,ntok,nref,consumed,todo,callers,_finalShape,values,checked⟩ :=
    observable_step p a ir final outcome observation halted observed
  obtain ⟨e0,e1,e2,returnExpressions,eval0,eval1,eval2⟩ :=
    evalList_three ir.frame ir.state es _ _ _ values
  obtain ⟨node,member,function,source,pc⟩ := terminal_node p image a ir s relation es rest todo
  obtain ⟨ctx,plan,context,pc⟩ := syntaxRow a ir s relation callers
    node member function e0 e1 e2 (by simpa only [returnExpressions] using source) pc
  exact terminal_return_plan p candidate image h expressions
    a ir s relation callers ctx context e0 e1 e2 ntok nref consumed eval0 eval1 eval2
    plan pc observation checked

theorem terminal (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (homes : HomeLaws) :
    ∀ a ir final s outcome observation, S4Homes.StateRel p image a ir s →
      step p ir = .halt outcome final →
      observeResult a ⟨outcome, final⟩ = some observation →
      SafeTransition p a ir.state final.state → MachineCompletion image a s observation :=
  terminal_of_rows p candidate image compiled
    (terminal_syntax p candidate image compiled) (terminal_expressions p candidate image compiled homes)

#print axioms terminal_expressions
#print axioms return_results
#print axioms terminal_return_plan
#print axioms terminal_of_rows
#print axioms terminal
end Validator.Lower.FragmentV1.S4Homes.R4
