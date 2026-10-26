import S4Shape.V2.IdentLoop
import S4Shape.IdentFrozenExact

-- @ref LLP 0002.003#118-s4-the-route — derive V's source context from the frozen entry relation without new public assumptions.
namespace S4Shape.V2.IdentProof
open S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem source_public (source : Source af c) (i : Nat) (bound : i < af.n+64) :
    Public af (af.source + BitVec.ofNat 64 i) := by
  have nowrap := source_nowrap source
  have hi : i < 2^64 := by unfold Region.NoWrap at nowrap; dsimp [sourceRegion] at nowrap; omega
  have ha : af.source.toNat+i < 2^64 := by unfold Region.NoWrap at nowrap; dsimp [sourceRegion] at nowrap; omega
  have address : (af.source + BitVec.ofNat 64 i).toNat = af.source.toNat+i := by
    simp only [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hi,Nat.mod_eq_of_lt ha]
  refine ⟨sourceRegion af,sourceRegion_member af,by simp [sourceRegion],by simp [sourceRegion],?_⟩
  change af.source.toNat ≤ _ ∧ _ < af.source.toNat+(af.n+64)
  rw [address]
  constructor <;> omega

theorem source_of_entry (source : Source af c)
    (entries : EntryPair LaserFragment.fn_945 shapeIdent (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) : VSource av d := by
  have base := same.1
  have length := same.2.2.2.2.1
  refine ⟨contract,?_,?_⟩
  · have buffer := entries.buffers ⟨"b","u8",false⟩ (by exact List.mem_cons_self)
    rw [← buffer,source.2]
    simp only [base,length]
  · intro i bound
    have boundF : i < af.n+64 := by simpa only [length] using bound
    have initialized := source_initialized source i boundF
    have sameInit := (entries.memory _ (source_public source i boundF)).2
    rw [← base,← sameInit]
    exact initialized

theorem entry_context (source : Source af c)
    (entries : EntryPair LaserFragment.fn_945 shapeIdent (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) (pools : PoolsReady av d) :
    RangeContext av d := by
  have ready := entries.variantReady
  have rank : 0 < callRank d.frame.function := by rw [ready.1,ident_name]; decide
  have ranks : ∀ caller ∈ d.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have h := ready.2.2.2.2.2.2.2.2.2 caller member
    rw [ident_name] at h
    exact Nat.lt_trans (by decide : 0 < 1) h
  exact ⟨source_of_entry source entries same contract,pools,ready.2.2.1.trans ident_locals,
    ready.2.2.2.1,⟨fun b hb => (ready.2.2.2.2.1 b hb).1,
      ready.2.2.2.2.2.2.2.2.1,rank,ranks⟩,entries.variantBufferDistinct⟩

theorem admit_of_entry (source : Source af c)
    (entries : EntryPair LaserFragment.fn_945 shapeIdent (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (limit : Nat) (bound : limit ≤ af.n) :
    (fun i => identAdmit af c.state.mem i limit) = (fun i => identAdmit av d.state.mem i limit) := by
  funext i
  by_cases gap : i < limit
  · have first := (entries.memory _ (source_public source i (by omega))).1
    have next := (entries.memory _ (source_public source (i+1) (by omega))).1
    simp only [identAdmit,byteAt,← same.1,first,next]
  · simp [identAdmit,gap]

#print axioms entry_context
#print axioms admit_of_entry
end S4Shape.V2.IdentProof
