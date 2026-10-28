import SClean.IRReplay
import SClean.ObserveRegions

/-!
[inferred] Successful observation determines the exact three-word returned
shape. Relocated IR configurations agree on all token/refusal bytes and
initialization, so the existing observation theorem applies to the actual
finite replay result.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport the precise scanner observation after IR replay.
-/
namespace SClean.IRObservation
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem shape (a : EntryInput) (result : Result) (observation : Observation)
    (observed : observeResult a result = some observation) :
    ∃ ntok nref consumed : BitVec 64, result.outcome = .returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed] ∧
      observeChecked a result.config.state.mem result.config.state.initialized ntok.toNat nref.toNat consumed.toNat = some observation := by
  unfold observeResult at observed
  split at observed
  · exact ⟨_,_,_,by assumption,observed⟩
  · contradiction

theorem returned (a : EntryInput) (base : Nat) (memory : Mem) (sourcePool targetPool : Addr)
    (contract : InputContract lexerS3 (ReferenceEntry.input a base) memory) (source target : Config)
    (related : IRRelation.Related (ReferenceEntry.input a base) sourcePool targetPool source target)
    (ntok nref consumed : BitVec 64) (observation : Observation)
    (observed : observeResult (ReferenceEntry.input a base) ⟨.returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed],source⟩ = some observation) :
    observeResult a ⟨.returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed],target⟩ = some observation := by
  exact ObserveRegions.reference a base memory contract source.state target.state related.1.publicBytes ntok.toNat nref.toNat consumed.toNat observation observed

#print axioms shape
#print axioms returned
end SClean.IRObservation
