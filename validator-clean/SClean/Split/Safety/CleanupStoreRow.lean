import SClean.Split.Safety.CleanupValueRows
import SClean.Split.Safety.CleanupHeapStep

/-!
[inferred] Common indirect stores use actual shared addresses and payloads.
Their named write permission, public bytes, caller ghosts, and fresh private-
word reset meanings are all derived before pool immutability is propagated.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport real write permission and exact initialized-byte updates.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem cleanup_indirect_store (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values : Symbolic.Pair) (environment : Environment)
    (related : JointRows.Related sourceRow.live targetRow.live values environment run.a.frames source.machine target.machine)
    (stable : StepStability.Pair index values)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (actual : Position.source index = .memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (nonframe : base.val ≠ 6) (ordinary : input.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow
      (some (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))) = true)
    (addressEqual : Symbolic.same (values.source base.val) (values.target base.val) = true)
    (valueEqual : Symbolic.same (values.source input.val) (values.target input.val) = true)
    (shared : sourceRow.out.all (fun q => if 100000 ≤ q then Symbolic.same (values.source q) (values.target q) else true) = true)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source index) source.machine, AccessAllowed source event) :
    source.machine.x base = target.machine.x base ∧ source.machine.x input = target.machine.x input ∧
    (∀ event ∈ Lower.accesses (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target.machine, AccessAllowed target event) ∧
    MachineMemory.EqualOn (MachineMemory.Visible run.a)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target) ∧
    (∀ address, MachineMemory.Ordinary run.a address →
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source).initialized address =
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target).initialized address) ∧
    ∃ nextEnvironment, JointRows.Related sourceRow.out targetRow.out
      ⟨StoreInterpretation.reset false index sourceRow.out values.source,StoreInterpretation.reset true index sourceRow.out values.target⟩
      nextEnvironment run.a.frames
      (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine)
      (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target.machine) ∧
      PoolValues.Bases nextEnvironment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108) := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow nextDemand targetRow _ targetDemand
  have sourceNeeds := UnknownDemand.store sourceRow size input base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.store (TargetEffects.row sourceRow targetRow effect) size input base offset nonframe ordinary targetEffects
  have address := JointValues.register sourceRow.live targetRow.live values environment run.a.frames source.machine target.machine
    related base sourceNeeds.1 targetNeeds.1 addressEqual
  have value := JointValues.register sourceRow.live targetRow.live values environment run.a.frames source.machine target.machine
    related input sourceNeeds.2.1 targetNeeds.2.1 valueEqual
  have sourceMemorySafe : ∀ event ∈ Lower.accesses (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine,
      AccessAllowed source event := by rw [←actual]; exact sourceSafe
  obtain ⟨nextEnvironment,meaning,preserved⟩ := cleanup_store_interpret sourceRow (TargetEffects.row sourceRow targetRow effect) values environment index
    stable run.a.frames source.machine target.machine related size input base offset scalar nonframe ordinary sourceEffects targetEffects addressEqual valueEqual shared
  refine ⟨address,value,StoreSafety.scalar run.a run.base source target heap.sourceRegions heap.targetRegions size input base offset address sourceMemorySafe,
    SPromote.MemoryFrame.common_store _ source target size input base offset scalar address value heap.memory,?_,
    nextEnvironment,meaning,preserved _ _ bases⟩
  apply ghosts_step (MachineMemory.Ordinary run.a) source target _ _ heap.ghosts
  exact SPromote.MemoryResources.stores source.machine target.machine false size input base offset address

end SClean.Split.Safety
