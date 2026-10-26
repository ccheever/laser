import S4Homes.R4.Egress
import Validator.Lower.FragmentV1.Simulation.Boundary.ReturnPlan

/-!
[inferred] S3 context and evaluation-frame metadata survive unchanged. Only
expression slices refer to the S4 builder, whose home loads are eight bytes.
-- @ref LLP 0002.003#118-s4-the-route — use actual wide-home return recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false

abbrev ContextAt := Simulation.ContextAt
abbrev EvaluationFrame := Simulation.EvaluationFrame

def wideContext (ctx : Certificate.Context) : S4Homes.Context := {
  options := nozeroWide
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
    (S4Homes.expression (wideContext ctx) depth expr).run {fresh} = .ok ((), output) ∧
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

def resultCode (ctx : Certificate.Context) (off : Nat) : List Arm64.Instr :=
  compactMemoryAt false .x 0 6 (ctx.frame.offset+off)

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

theorem codeSlice_located (image : Image) (a : EntryInput) (ir : Config) (p : Program)
    (code : List Arm64.Instr) (start : Nat) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (h : CodeSlice image code start)
    (linear : Recipe.linear code = true) (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    Word.Located image code s := by
  obtain ⟨_,relation⟩ := data
  have snap : s.entry.input = a := relation.snapshot.1
  apply Word.located_of_linear_slice image code s (start/4) linear (codeSlice_get image code start h)
  rw [snap,Nat.mul_div_cancel' (Nat.dvd_of_mod_eq_zero h.1)]
  exact pc

end Validator.Lower.FragmentV1.S4Homes.R4
