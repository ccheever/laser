import SPromote.Observation

/-!
[inferred] Observation ignores private/image placement metadata and depends
on the public output pointers, capacities and returned register counts.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport observations across shifted image entries.
-/
namespace SPromote.ObservationInput
open Validator Showcase.FragmentV1 Lower.FragmentV1

structure Same (source target : EntryInput) : Prop where
  tokens : source.tokens = target.tokens
  refusals : source.refusals = target.refusals
  capacity : source.tokenCapacity = target.tokenCapacity
  length : source.n = target.n

theorem checked (source target : EntryInput) (same : Same source target) (memory : Mem) (initialized : Addr → Bool)
    (ntok nref consumed : Nat) : observeChecked source memory initialized ntok nref consumed = observeChecked target memory initialized ntok nref consumed := by
  simp only [observeChecked,observedInitialized,observe,same.tokens,same.refusals,same.capacity,same.length]
  rfl

theorem machine (sourceInput targetInput : EntryInput) (same : Same sourceInput targetInput)
    (source : FragmentV1Machine.State) :
    SInline.inlineRecipeImage.machine.observation sourceInput source = SInline.inlineRecipeImage.machine.observation targetInput source := by
  exact checked sourceInput targetInput same source.machine.mem source.initialized _ _ _

#print axioms machine
end SPromote.ObservationInput
