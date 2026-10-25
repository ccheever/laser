import Validator.Showcase.LexerCore.StateFacts
import Validator.Showcase.LexerCore.Rules.ByteRead

/-!
[inferred] Source-region certificates adapted from C1's in-progress helper
infrastructure, read 2026-10-25. Kept local for subsequent deduplication.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized padded source reads.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
def sourceLengths (a : EntryInput) (n : Name) : EvalM Value :=
  if n = "b" then .ok (u64 (a.n+64)) else .error "not the source descriptor"

theorem source_length_bound (h : Source a c) : a.n+64 < 2^64 := by
  have hn : a.n ≤ 16777214 := h.1.1.1
  omega

theorem source_lengths (h : Source a c) (n : Name) :
    Sound (sourceLengths a n) (FragmentV1.eval c.frame c.state (.len n)) := by
  intro v hv
  unfold sourceLengths at hv
  split at hv
  next he =>
    subst n
    cases hv
    simp [FragmentV1.eval,h.2,source_length_bound h,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next he => contradiction

def sourceRegion (a : EntryInput) : Region := ⟨"b",.source,a.source,a.n+64,1,false⟩

theorem sourceRegion_member (a : EntryInput) : sourceRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_self

theorem source_nowrap (h : Source a c) : (sourceRegion a).NoWrap :=
  (h.1.1.2.2.2.2.2.2.1 _ (sourceRegion_member a)).1

theorem source_initialized (h : Source a c) (i : Nat) (hi : i < a.n+64) :
    c.state.initialized (a.source + BitVec.ofNat 64 i) = true := by
  apply h.1.2.2.2
  apply List.any_eq_true.mpr
  refine ⟨sourceRegion a,sourceRegion_member a,?_⟩
  have hn : a.source.toNat+(a.n+64) ≤ 2^64 := source_nowrap h
  have hib : i < 2^64 := by omega
  have hab : a.source.toNat+i < 2^64 := by omega
  have ha : (a.source+BitVec.ofNat 64 i).toNat = a.source.toNat+i := by
    simp only [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hib,Nat.mod_eq_of_lt hab]
  simp only [sourceRegion,Bool.not_false,Bool.true_and,ha,decide_eq_true_eq,Bool.and_eq_true]
  constructor <;> omega

theorem source_fetch (h : Source a c) : FetchSound lexerS3 a c.frame c.state.mem c.state.initialized
    (byteFetch "b" a.source (a.n+64) c.state.mem) := by
  exact byteFetch_sound lexerS3 a c.frame c.state.mem c.state.initialized "b" (sourceRegion a)
    h.2 rfl (sourceRegion_member a) (source_nowrap h) (source_initialized h)

theorem source_of_read (h : Source a c) (frame : t.frame = c.frame)
    (effect : ReadEffect readonly c.frame c.state t.state) : Source a t := by
  have hm : t.state.mem = c.state.mem := effect.1.2.1
  have hi : t.state.initialized = c.state.initialized := effect.1.2.2.1
  simpa only [Source,Context,frame,hm,hi] using h

#print axioms source_fetch
end Validator.Showcase.FragmentV1.Lexer.Scan
