import SClean.Split.Safety.CleanupRetainedRow
import SClean.Split.Safety.CleanupDeletedRow
import SClean.Split.Safety.CleanupStoreComplete

/-!
[inferred] Decode the exact reached symbolic row for an indirect scalar
access. The source's actual permission and classified footprint are retained;
symbolic equality selects a semantic rule rather than manufacturing permission.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — dispatch actual indirect accesses to their proved local safety rules.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal

theorem cleanup_memory_dispatch (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (result : Symbolic.Pair) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target)
    (facts : AccessFacts run (context.block.start+offset) source) (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (reached : tablePrefix context.block offset = some before)
    (load : Bool) (size : Arm64.Size) (operand base : Fin 31) (addressOffset : Addr) (scalar : size ≠ .q)
    (actual : Position.source (context.block.start+offset) = .memory load size (Recipe.reg operand) (Recipe.reg base) (.offset addressOffset))
    (nonframe : base.val ≠ 6) (ordinary : operand.val ≠ 30)
    (checked : Symbolic.step (context.block.start+offset) (sourceDemand context offset).out
      (.memory load size (Recipe.reg operand) (Recipe.reg base) (.offset addressOffset))
      (targetOption (context.block.start+offset)) (Tables.interpret before) = some result)
    (afterEq : after = Tables.reify (Tables.keys context.block) result)
    (primitive : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      (Position.source (context.block.start+offset)) source)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source (context.block.start+offset)) source.machine, AccessAllowed source event) :
    CleanupRowResult run context offset after source target := by
  let index := context.block.start+offset
  have stable := cleanup_prefix_stable context.block offset (by omega) before reached
  have different : Recipe.reg base ≠ (6 : Arm64.Reg) := by
    intro equal
    have numeric := congrArg BitVec.toNat equal
    rw [Recipe.reg_toNat] at numeric
    exact nonframe numeric
  have guards : (Recipe.reg operand).toNat < 31 ∧ (Recipe.reg base).toNat < 31 ∧ size ≠ .q := by
    simpa only [Recipe.reg_toNat] using And.intro operand.isLt (And.intro base.isLt scalar)
  have scope := primitive
  rw [actual] at scope
  have classified := SPromote.PrimitiveMemory.classified run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken source
    load size operand base addressOffset nonframe scope
  unfold Symbolic.step at checked
  dsimp only at checked
  rw [if_neg different,if_pos guards] at checked
  cases targetEq : targetOption index with
  | none =>
    change targetOption (context.block.start+offset) = none at targetEq
    rw [targetEq] at checked
    dsimp only at checked
    simp only [Recipe.reg_toNat] at checked
    cases load with
    | false => contradiction
    | true =>
      have resultEq : result = ⟨Symbolic.update (Tables.interpret before).source operand.val (Symbolic.atom 2 index 0),(Tables.interpret before).target⟩ :=
        (Option.some.inj checked).symm
      rw [resultEq] at afterEq
      exact cleanup_deleted_load_row run context offset bound before after source target heap control environment related stable bases
        size operand base addressOffset scalar actual nonframe ordinary targetEq afterEq sourceSafe
  | some next =>
    change targetOption (context.block.start+offset) = some next at targetEq
    rw [targetEq] at checked
    dsimp only at checked
    simp only [Recipe.reg_toNat] at checked
    split at checked
    next same =>
      subst next
      have retained : targetOption index = some (Position.source index) := by rw [actual]; exact targetEq
      cases load with
      | true =>
        simp only [↓reduceIte] at checked
        split at checked
        next addresses =>
          have resultEq : result = ⟨Symbolic.update (Tables.interpret before).source operand.val (Symbolic.atom 2 index 0),
              Symbolic.update (Tables.interpret before).target operand.val (Symbolic.atom 2 index 0)⟩ := (Option.some.inj checked).symm
          rw [resultEq] at afterEq
          have policy := cleanup_pool_policy_checked context offset bound before reached
          rw [(cleanup_row context offset bound).1,actual] at policy
          have borrowed := cleanup_prefix_borrowed context offset bound before reached
          rw [(cleanup_row context offset bound).1,(cleanup_row context offset bound).2,retained,actual] at borrowed
          exact cleanup_retained_load_row run context offset bound before after source target heap control facts environment related stable bases
            size operand base addressOffset scalar actual nonframe ordinary retained policy addresses borrowed classified afterEq sourceSafe
        next rejected => contradiction
      | false =>
        simp only [Bool.false_eq_true,↓reduceIte] at checked
        split at checked
        next accepted =>
          have parts := accepted
          simp only [Bool.and_eq_true,Recipe.reg_toNat] at parts
          have resultEq : result = ⟨StoreInterpretation.reset false index (sourceDemand context offset).out (Tables.interpret before).source,
              StoreInterpretation.reset true index (sourceDemand context offset).out (Tables.interpret before).target⟩ := (Option.some.inj checked).symm
          rw [resultEq] at afterEq
          exact cleanup_store_row run context offset bound before after source target heap control environment related stable bases
            size operand base addressOffset scalar actual nonframe ordinary retained parts.1.1 parts.1.2 parts.2 classified afterEq sourceSafe
        next rejected => contradiction
    next different => contradiction

end SClean.Split.Safety
