import Validator.Showcase.LexerLeaf.Scanners.TemplateCommon

/-!
[inferred] Read-only source oracles remain valid while disjoint token memory changes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — immutable source snapshots for template scanning.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

variable {a : EntryInput} {c : Config} {snapshot : Mem}

def SourceSame (a : EntryInput) (snapshot current : Mem) : Prop :=
  ∀ i, i < a.n+64 → snapshot (a.source+BitVec.ofNat 64 i) = current (a.source+BitVec.ofNat 64 i)

theorem source_same_of_immutable (source : Source a c) (immutable : ImmutablePreserved lexerS3 a snapshot c.state.mem) :
    SourceSame a snapshot c.state.mem := by
  intro i hi
  exact (immutable_region_byte immutable (sourceRegion_member a) rfl (source_nowrap source) hi).symm

theorem source_fetch_snapshot (source : Source a c) (same : SourceSame a snapshot c.state.mem) :
    FetchSound lexerS3 a c.frame c.state.mem c.state.initialized (byteFetch "b" a.source (a.n+64) snapshot) := by
  have eq : byteFetch "b" a.source (a.n+64) snapshot = byteFetch "b" a.source (a.n+64) c.state.mem := by
    funext buf i field
    unfold byteFetch
    split
    next h => rw [same i h.2.2]
    next h => rfl
  rw [eq]
  exact source_fetch source

#print axioms source_fetch_snapshot
end Validator.Showcase.FragmentV1.Lexer.Scanners
