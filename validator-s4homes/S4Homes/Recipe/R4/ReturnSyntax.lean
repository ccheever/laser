import S4Homes.R4.ReturnSyntax
import S4Homes.Recipe.Contracts
import S4Homes.Recipe.Transport

/-!
[observed] Ports the matching proved `S4Homes/R4/ReturnSyntax.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open FragmentV1.Recipe
open Simulation.Boundary (CodeSlice egress threeOffsets)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

abbrev ContextAt := R4.ContextAt
abbrev EvaluationFrame := R4.EvaluationFrame

def atomicContext (ctx : Certificate.Context) : S4Homes.Context := {
  options := atomicWide
  program := ctx.program
  allocation := ctx.allocation
  fn := ctx.fn
  frame := ctx.frame
  types := ctx.types
  locations := ctx.locations }

def ExpressionSlice (image : Image) (ctx : Certificate.Context) (depth : Nat)
    (expr : Expr) (startByte endByte : Nat) : Prop :=
  ∃ (fresh : Nat) (output : FragmentV1Alloc.BuildState)
    (codeLabels allLabels : FragmentV1Alloc.Labels) (instructions : List Arm64.Instr),
    (S4Homes.recipeExpression (atomicContext ctx) depth expr).run {fresh} = .ok ((), output) ∧
    FragmentV1Alloc.gatherLabels output.items.reverse startByte {} = .ok (codeLabels, endByte) ∧
    FragmentV1Alloc.withPools codeLabels image.poolOffsets = .ok allLabels ∧
    FragmentV1Alloc.resolveItems codeLabels allLabels output.items.reverse startByte = .ok instructions ∧
    startByte % 4 = 0 ∧ startByte + 4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (startByte/4)).take instructions.length = instructions

def ExpressionCorrect (p : Program) (candidate : AllocationCandidate) (image : Image) : Prop :=
  ∀ a ir s ctx depth expr startByte endByte value,
    ContextAt p image ir ctx → DataRel p image a ir s →
    ExpressionSlice image ctx depth expr startByte endByte →
    s.machine.pc = a.imageBase + BitVec.ofNat 64 startByte →
    Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value →
    ∃ t, Word.Segment image s t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 endByte ∧
      t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧
      EvaluationFrame a ctx depth s t ∧
      ∀ k, k < depth → k < ctx.frame.temporaries.length →
        let addr := a.frames + BitVec.ofNat 64 (ctx.frame.offset + ctx.frame.temporaries[k]!)
        t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
        ∀ j, j < 8 → t.initialized (addr + BitVec.ofNat 64 j) = s.initialized (addr + BitVec.ofNat 64 j)

abbrev resultCode := R4.resultCode

structure ReturnPlan (image : Image) (ctx : Certificate.Context) (e0 e1 e2 : Expr) where
  r0 : Nat
  r1 : Nat
  r2 : Nat
  results : ctx.frame.results = [r0,r1,r2]
  b0 : Nat
  e0end : Nat
  b1 : Nat
  e1end : Nat
  b2 : Nat
  e2end : Nat
  jump : Nat
  target : Nat
  expr0 : ExpressionSlice image ctx 0 e0 b0 e0end
  store0 : CodeSlice image (resultCode ctx r0) e0end
  next0 : b1 = e0end+4*(resultCode ctx r0).length
  expr1 : ExpressionSlice image ctx 0 e1 b1 e1end
  store1 : CodeSlice image (resultCode ctx r1) e1end
  next1 : b2 = e1end+4*(resultCode ctx r1).length
  expr2 : ExpressionSlice image ctx 0 e2 b2 e2end
  store2 : CodeSlice image (resultCode ctx r2) e2end
  next2 : jump = e2end+4*(resultCode ctx r2).length
  branch : CodeSlice image [.branch false (BitVec.ofInt 64 ((target : Int)-(jump : Int)))] jump
  exitCode : CodeSlice image (egress (threeOffsets (ctx.frame.offset+r0) (ctx.frame.offset+r1)
    (ctx.frame.offset+r2)) (ctx.frame.offset+ctx.frame.savedLink)) target


theorem expressionCorrect_to_terminal (p : Program) (candidate : AllocationCandidate) (image : Image)
    (expressions : Recipe.ExpressionCorrect atomicWide p image) : ExpressionCorrect p candidate image := by
  intro a ir s ctx depth expr startByte endByte value hc hd hs hpc heval
  exact expressions a ir s (atomicContext ctx) depth expr startByte endByte value
    ⟨rfl, hc⟩ hd hs hpc heval

#print axioms expressionCorrect_to_terminal

end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
