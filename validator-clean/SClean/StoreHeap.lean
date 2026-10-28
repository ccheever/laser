import SClean.GeometryRelocation
import SClean.StoreTransition

/-!
[inferred] Common stores preserve the relocated heap once actual permission
proves both pools immutable. Initialization is monotone; the public region
relation is preserved by the common write even when it aliases mutable data.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — maintain canonical pool and public byte invariants through actual stores.
-/
namespace SClean.StoreHeap
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem initialized_mono (source target : State)
    (mono : ∀ address, source.initialized address = true → target.initialized address = true)
    (address : Addr) (bytes : Nat) (before : initializedRange source address bytes = true) :
    initializedRange target address bytes = true := by
  apply List.all_eq_true.mpr
  intro i member
  exact mono _ (List.all_eq_true.mp before i member)

theorem store_initialized (state : State) (b : Buffer) (field : Field) (address : Addr) (value : Value) (site : Site) :
    ∀ x, state.initialized x = true → (Hoare.storedState state b field address value site).initialized x = true := by
  intro x known
  simp only [Hoare.storedState,recordAccess,State.markInitialized,known,Bool.or_true]

theorem related (a b : EntryInput) (sourcePool targetPool : Addr) (source target : State)
    (before : RelocatedHeap.Related a sourcePool targetPool source target)
    (leftMember : (⟨"$threshold",.constant,sourcePool,309,1,false⟩ : Region) ∈ entryRegions lexerS3 a)
    (rightMember : (⟨"$threshold",.constant,targetPool,309,1,false⟩ : Region) ∈ entryRegions lexerS3 b)
    (buffer : Buffer) (field : Field) (address : Addr) (value : Value) (site : Site)
    (sourceImmutable : ImmutablePreserved lexerS3 a source.mem (Hoare.storedState source buffer field address value site).mem)
    (targetImmutable : ImmutablePreserved lexerS3 b target.mem (Hoare.storedState target buffer field address value site).mem) :
    RelocatedHeap.Related a sourcePool targetPool
      (Hoare.storedState source buffer field address value site) (Hoare.storedState target buffer field address value site) := by
  refine ⟨before.cells,before.nextCell,StoreRegions.stored_equal _ source target before.publicBytes buffer field address value site,
    before.sourceNoWrap,before.targetNoWrap,?_,?_,?_⟩
  · intro i bound
    exact initialized_mono source _ (store_initialized source buffer field address value site) _ 1 (before.sourceInit i bound)
  · intro i bound
    exact initialized_mono target _ (store_initialized target buffer field address value site) _ 1 (before.targetInit i bound)
  · intro i bound
    have sourceInside := RegionMemory.region_range (⟨"$threshold",.constant,sourcePool,309,1,false⟩ : Region) sourcePool 309
      before.sourceNoWrap (Nat.le_refl _) (Nat.le_refl _) i bound
    have targetInside := RegionMemory.region_range (⟨"$threshold",.constant,targetPool,309,1,false⟩ : Region) targetPool 309
      before.targetNoWrap (Nat.le_refl _) (Nat.le_refl _) i bound
    rw [sourceImmutable _ leftMember rfl _ sourceInside,targetImmutable _ rightMember rfl _ targetInside]
    exact before.poolBytes i bound

#print axioms related
end SClean.StoreHeap
