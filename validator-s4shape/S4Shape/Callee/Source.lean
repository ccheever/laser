import S4Shape.Callee.Prefix
import Validator.Showcase.LexerLeaf.Simple.At
import Validator.Showcase.FragmentV1Rules.ByteRead

-- @ref LLP 0002.003#118-s4-the-route — transfer the frozen source view and initialized bytes through the existing paired-entry relation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple

def SourceView (q : Program) (a : EntryInput) (c : Config) : Prop :=
  InputContract q a c.state.mem ∧
  c.frame.buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ ∧
  ∀ i, i < a.n+64 → c.state.initialized (a.source + BitVec.ofNat 64 i) = true

theorem source_public (source : Source a c) (i : Nat) (bound : i < a.n+64) :
    Public a (a.source + BitVec.ofNat 64 i) := by
  have nowrap := source_nowrap source
  have small : i < 2^64 := by unfold Region.NoWrap at nowrap; dsimp [sourceRegion] at nowrap; omega
  have sum : a.source.toNat+i < 2^64 := by unfold Region.NoWrap at nowrap; dsimp [sourceRegion] at nowrap; omega
  have address : (a.source + BitVec.ofNat 64 i).toNat = a.source.toNat+i := by
    simp only [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small,Nat.mod_eq_of_lt sum]
  refine ⟨sourceRegion a,sourceRegion_member a,by simp [sourceRegion],by simp [sourceRegion],?_⟩
  change a.source.toNat ≤ _ ∧ _ < a.source.toNat+(a.n+64)
  rw [address]
  constructor <;> omega

theorem sourceView_of_entry (source : Source af c)
    (entries : EntryPair fn vn (Public af) c d)
    (bufferFormal : Param.buffer ⟨"b","u8",false⟩ ∈ fn.params)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract q av d.state.mem) : SourceView q av d := by
  refine ⟨contract,?_,?_⟩
  · have buffers := entries.buffers ⟨"b","u8",false⟩ bufferFormal
    rw [← buffers,source.2]
    simp only [same.1,same.2.2.2.2.1]
  · intro i bound
    have boundF : i < af.n+64 := by simpa only [same.2.2.2.2.1] using bound
    have initialized := source_initialized source i boundF
    have equal := (entries.memory _ (source_public source i boundF)).2
    rw [← same.1,← equal]
    exact initialized

theorem sourceView_length (interface : SameInterface q) (source : SourceView q a c) :
    a.n+64 < 2^64 := by
  have bound : a.n ≤ 16777214 := by
    have bound := source.1.1
    rw [interface.entry] at bound
    exact bound
  omega

theorem sourceView_lengths (interface : SameInterface q) (source : SourceView q a c) (name : Name) :
    Sound (sourceLengths a name) (Validator.Showcase.FragmentV1.eval c.frame c.state (.len name)) := by
  intro v hv
  unfold sourceLengths at hv
  split at hv
  next equal =>
    subst name
    cases hv
    simp [Validator.Showcase.FragmentV1.eval,source.2.1,sourceView_length interface source,u64,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  next different => contradiction

theorem sourceView_fetch (interface : SameInterface q) (source : SourceView q a c) :
    FetchSound q a c.frame c.state.mem c.state.initialized
      (byteFetch "b" a.source (a.n+64) c.state.mem) := by
  have member : sourceRegion a ∈ entryRegions q a := by
    rw [interface.regions]
    exact sourceRegion_member a
  have layout : q.layout "u8" = .ok sourceLayout := by
    simp only [Program.layout,interface.layouts]
    rfl
  have nowrap := (source.1.2.2.2.2.2.2.1 _ member).1
  exact byteFetch_sound q a c.frame c.state.mem c.state.initialized "b" (sourceRegion a)
    source.2.1 layout member nowrap source.2.2

#print axioms sourceView_of_entry
#print axioms sourceView_fetch
end S4Shape.Callee
