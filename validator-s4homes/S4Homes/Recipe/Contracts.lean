import S4Homes.R3.Contracts

/-!
[inferred] Recipe rows use the existing home relation and monitors. Only the
expression builder and the compiler option in Static vary.
-- @ref LLP 0002.003#115-for-ccheever — name proof obligations before attempting them.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1
export R3 (DataRel)
set_option Elab.async false

structure Static (options : LoweringOptions) (p : Program)
    (candidate : AllocationCandidate) (image : Image) : Prop where
  compiled : (compiler options).compile_with p candidate = .ok image
  valid : p.validate = .ok ()
  allocationIdentity : image.allocation = candidate
  allocation : AllocationValid p image.allocation
  placement : ImagePlacement p image

theorem static_of_compile (options : LoweringOptions) (p : Program)
    (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler options).compile_with p candidate = .ok image) :
    Static options p candidate image := by
  obtain ⟨valid, checked, identity, placement⟩ := (placementSound options).1 _ _ _ compiled
  exact ⟨compiled, valid, identity,
    identity.symm ▸ checkerSound options p candidate checked, placement⟩

def ContextAt (options : LoweringOptions) (p : Program) (image : Image)
    (ir : Config) (ctx : S4Homes.Context) : Prop :=
  ctx.options = options ∧ ctx.program = p ∧ ctx.allocation = image.allocation ∧
  p.function ir.frame.function = .ok ctx.fn ∧ ctx.fn.name = ir.frame.function ∧
  ctx.frame ∈ image.allocation.frames ∧ ctx.frame.function = ir.frame.function ∧
  staticFrame p ctx.fn = .ok ctx.types ∧
  ctx.locations = ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}

def ExpressionSlice (image : Image) (ctx : S4Homes.Context) (depth : Nat)
    (expr : Expr) (startByte endByte : Nat) : Prop :=
  ∃ (fresh : Nat) (output : FragmentV1Alloc.BuildState)
    (codeLabels allLabels : FragmentV1Alloc.Labels) (instructions : List Arm64.Instr),
    (S4Homes.recipeExpression ctx depth expr).run {fresh} = .ok ((), output) ∧
    FragmentV1Alloc.gatherLabels output.items.reverse startByte {} = .ok (codeLabels, endByte) ∧
    FragmentV1Alloc.withPools codeLabels image.poolOffsets = .ok allLabels ∧
    FragmentV1Alloc.resolveItems codeLabels allLabels output.items.reverse startByte = .ok instructions ∧
    startByte % 4 = 0 ∧ startByte + 4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (startByte/4)).take instructions.length = instructions

def ExpressionCorrect (options : LoweringOptions) (p : Program) (image : Image) : Prop :=
  ∀ a ir s ctx depth expr startByte endByte value,
    ContextAt options p image ir ctx → DataRel p image a ir s →
    ExpressionSlice image ctx depth expr startByte endByte →
    s.machine.pc = a.imageBase + BitVec.ofNat 64 startByte →
    Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value →
    ∃ t, Word.Segment image s t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 endByte ∧
      t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧
      R3.EvaluationFrame a ctx depth s t ∧
      ∀ k, k < depth → k < ctx.frame.temporaries.length →
        let addr := a.frames + BitVec.ofNat 64 (ctx.frame.offset + ctx.frame.temporaries[k]!)
        t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
        ∀ j, j < 8 → t.initialized (addr + BitVec.ofNat 64 j) = s.initialized (addr + BitVec.ofNat 64 j)

#print axioms static_of_compile
end Validator.Lower.FragmentV1.S4Homes.Recipe
