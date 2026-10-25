import Validator.Showcase.LexerCore.RootSnapshot.SavedPreservation
import Validator.Showcase.LexerCore.RootStructural.Todo

/-! [inferred] Root token/refusal resources survive the disjoint saved copy.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — snapshot copying preserves initialized output prefixes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Validator.Lower Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {c t : Config}

theorem tokenPrefix_after_saved (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (SavedWrites a))
    (hp : TokenPrefix a c count) : TokenPrefix a t count := by
  have countCap := hp.1
  have region : Simple.tokenRegion a ∈ entryRegions lexerS3 a := Simple.tokenRegion_member a
  have nowrap := (buffers.1.1.2.2.2.2.2.2.1 _ region).1
  have same : ∀ i, i < count → readToken t.state.mem a.tokens i = readToken c.state.mem a.tokens i := by
    intro i hi
    have one : ∀ off, off ≤ 12 → t.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*i)+BitVec.ofNat 64 off) 4 =
        c.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*i)+BitVec.ofNat 64 off) 4 := by
      intro off hoff
      apply readLE_congr
      intro j hj
      apply (effect.2.2.2.2.1 _ ?_).1
      apply saved_outside_region buffers region (by change BufferRole.tokens ≠ .saved; decide)
      have hx : (Simple.tokenRegion a).Contains (a.tokens+BitVec.ofNat 64 (16*i+(off+j))) := by
        apply CoreRules.region_offset_contains _ nowrap
        change 16*i+(off+j) < a.tokenCapacity*16
        omega
      simpa only [BitVec.ofNat_add,BitVec.add_assoc] using hx
    dsimp only [readToken]
    congr 1
    · simpa only [BitVec.add_zero] using one 0 (by omega)
    · exact one 4 (by omega)
    · exact one 8 (by omega)
    · exact one 12 (by omega)
  refine ⟨hp.1,fun j hj => effect.2.2.2.2.2.1 _ (hp.2.1 j hj),?_⟩
  intro i hi
  rw [same i hi]
  exact hp.2.2 i hi

theorem refusalPrefix_after_saved (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (SavedWrites a))
    (hp : RefusalPrefix a c count) : RefusalPrefix a t count := by
  have countCap := hp.1
  have region := refusalRegion_member a
  have nowrap := (buffers.1.1.2.2.2.2.2.2.1 _ region).1
  have same : ∀ i, i < count → readRefusal t.state.mem a.refusals i = readRefusal c.state.mem a.refusals i := by
    intro i hi
    have one : ∀ off, off ≤ 8 → t.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 off) 4 =
        c.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 off) 4 := by
      intro off hoff
      apply readLE_congr
      intro j hj
      apply (effect.2.2.2.2.1 _ ?_).1
      apply saved_outside_region buffers region (by change BufferRole.refusals ≠ .saved; decide)
      have hx : (refusalRegion a).Contains (a.refusals+BitVec.ofNat 64 (12*i+(off+j))) := by
        apply CoreRules.region_offset_contains _ nowrap
        change 12*i+(off+j) < 20*12
        omega
      simpa only [BitVec.ofNat_add,BitVec.add_assoc] using hx
    dsimp only [readRefusal]
    congr 1
    · simpa only [BitVec.add_zero] using one 0 (by omega)
    · exact one 4 (by omega)
    · exact one 8 (by omega)
  refine ⟨hp.1,fun j hj => effect.2.2.2.2.2.1 _ (hp.2.1 j hj),?_⟩
  intro i hi
  rw [same i hi]
  exact hp.2.2 i hi

theorem current_after_saved (current : Current a c s count)
    (effect : Effect LaserFragment.fn_935 c t (SavedWrites a))
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (keeps : Keeps keep c t) : Current a t s count := by
  rcases current with ⟨buffers,live,callers,bounded,inputs,tokPrefix,refPrefix⟩
  refine ⟨root_buffers_after buffers effect.1 effect.2.2.2.2.2.1 immutable,
    Split.live_after live effect,effect.2.1.trans callers,bounded,?_,
    tokenPrefix_after_saved buffers effect tokPrefix,refusalPrefix_after_saved buffers effect refPrefix⟩
  intro nv hn
  rw [keeps nv.1 (by
    simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl)
    all_goals simp [keep])]
  exact inputs nv hn


#print axioms current_after_saved
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
