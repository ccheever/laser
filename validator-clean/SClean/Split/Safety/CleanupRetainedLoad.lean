import SClean.Split.Safety.CleanupReadValues

/-!
[inferred] A retained unknown load has a proved actual target access before
its fresh value is interpreted. The pool case consumes the global source
extent, while ordinary and borrowed reads retain caller permission provenance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — combine actual read safety and independently demanded payload equality.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Demand.proposal

theorem cleanup_retained_load (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (facts : AccessFacts run index source)
    (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values : Symbolic.Pair) (environment : Environment)
    (related : JointRows.Related sourceRow.live targetRow.live values environment run.a.frames source.machine target.machine)
    (stable : StepStability.Pair index values)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (actual : Position.source index = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
    (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow
      (some (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))) = true)
    (policy : poolPolicy index (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) values = true)
    (addresses : (Symbolic.same (values.source base.val) (values.target base.val) ||
      (true && decide (size = .b) && decide (offset = 0) && Symbolic.poolAddress (values.source base.val) (values.target base.val))) = true)
    (borrowed : BorrowedReadCheck.row (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
      (some (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))) targetRow.out values = true)
    (classified : SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      ⟨true,source.machine.x base+offset,size.bytes⟩)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source index) source.machine, AccessAllowed source event) :
    (∀ event ∈ Lower.accesses (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target.machine,
      AccessAllowed target event) ∧
    ∃ nextEnvironment, JointRows.Related sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 2 index 0),Symbolic.update values.target destination.val (Symbolic.atom 2 index 0)⟩
      nextEnvironment run.a.frames
      (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source.machine)
      (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target.machine) ∧
      PoolValues.Bases nextEnvironment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108) := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow nextDemand targetRow _ targetDemand
  have leftNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have rightNeeds := UnknownDemand.load (TargetEffects.row sourceRow targetRow effect) size destination base offset nonframe ordinary targetEffects
  have sourceValue := represented_register (fun q => q ∈ sourceRow.live ∨ q = 33) values.source environment run.a.frames source.machine
    related.1 base (Or.inl leftNeeds.1)
  have targetValue := represented_register (fun q => q ∈ targetRow.live ∨ q = 33) values.target environment run.a.frames target.machine
    related.2 base (Or.inl rightNeeds.1)
  have reads : (∀ event ∈ Lower.accesses (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target.machine,
      AccessAllowed target event) ∧
      (destination.val ∈ targetRow.out → LoadInterpretation.value source.machine size base offset = LoadInterpretation.value target.machine size base offset) := by
    by_cases atPool : index = 4996
    · obtain ⟨rfl,rfl⟩ := source_pool_operands index size destination base offset actual atPool
      have shape := pool_policy_pool index destination base values nonframe atPool policy
      exact ⟨cleanup_pool_load_allowed run index source target heap facts destination base actual atPool values environment bases shape sourceValue targetValue,
        fun _ => cleanup_pool_read_value run index source target heap facts destination base actual atPool values environment bases shape sourceValue targetValue⟩
    · have same := pool_policy_common index size destination base offset values nonframe atPool policy addresses
      have address := JointValues.register sourceRow.live targetRow.live values environment run.a.frames source.machine target.machine
        related base leftNeeds.1 rightNeeds.1 same
      exact ⟨cleanup_common_load_allowed run index source target heap facts size destination base offset actual atPool address sourceSafe,
        cleanup_common_read_value run index source target heap facts sourceRow targetRow nextDemand values environment related size destination base offset
          actual nonframe ordinary atPool sourceEffects targetDemand same borrowed classified⟩
  obtain ⟨nextEnvironment,meaning,preserved⟩ := cleanup_load_retained sourceRow (TargetEffects.row sourceRow targetRow effect) values environment index
    stable run.a.frames source.machine target.machine related size destination base offset scalar nonframe ordinary sourceEffects targetEffects reads.2
  exact ⟨reads.1,nextEnvironment,meaning,preserved _ _ bases⟩

end SClean.Split.Safety
