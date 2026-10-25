import Validator.Showcase.LexerCore.RootStructural.Execution

/-! [inferred] Attribute stores change no indent or output-record byte.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized prefixes and charged stack survive structural writes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

variable {a : EntryInput} {c t : Config}

theorem attr_contains (nowrap : (levelRegion a).NoWrap) (hx : AttrWrites a x) :
    (levelRegion a).Contains x := by
  rcases hx with ⟨i,hi,rfl⟩
  have hn : a.scratch.toNat+5793*16 ≤ 2^64 := nowrap
  have ha : (levelAddress a i 8).toNat = a.scratch.toNat+i*16+8 := by
    simp [levelAddress,Nat.mod_eq_of_lt (show a.scratch.toNat+i*16+8 < 2^64 by omega)]
  change a.scratch.toNat ≤ _ ∧ _ < a.scratch.toNat+5793*16
  rw [ha]
  omega

theorem attr_outside_region (buffers : RootBuffers a c) (member : r ∈ entryRegions lexerS3 a)
    (other : r.role ≠ .levels) (hx : r.Contains x) : ¬ AttrWrites a x := by
  intro wrote
  have inside := attr_contains (level_nowrap buffers) wrote
  have ne : levelRegion a ≠ r := by
    intro eq
    exact other (congrArg Region.role eq.symm)
  have compat := buffers.1.1.2.2.2.2.2.2.2.1 _ (levelRegion_member a) r member ne
  rcases compat with disjoint | image | image
  · unfold Region.Disjoint Region.Contains at *
    rcases disjoint with h | h <;> omega
  · have bad := image.2.2.2.1
    change true = false at bad
    contradiction
  · have bad := image.2.2.2.2.1
    change true = false at bad
    contradiction

theorem indent_unchanged (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (AttrWrites a))
    (i : Nat) (inside : i < 5793) :
    levelIndent t a.scratch i = levelIndent c a.scratch i := by
  have hn : a.scratch.toNat+5793*16 ≤ 2^64 := level_nowrap buffers
  unfold levelIndent
  congr 1
  apply readLE_congr
  intro j hj
  apply (effect.2.2.2.2.1 _ ?_).1
  rintro ⟨k,hk,eq⟩
  have addr := add_toNat a.scratch (16*i+j) (by omega)
  have ak : (levelAddress a k 8).toNat = a.scratch.toNat+k*16+8 := by
    simp [levelAddress,Nat.mod_eq_of_lt (show a.scratch.toNat+k*16+8 < 2^64 by omega)]
  have eq' := congrArg BitVec.toNat eq
  have rearrange : a.scratch+BitVec.ofNat 64 (16*i)+BitVec.ofNat 64 j =
      a.scratch+BitVec.ofNat 64 (16*i+j) := by simp [BitVec.ofNat_add,BitVec.add_assoc]
  rw [rearrange,addr,ak] at eq'
  omega

theorem stack_after_attrs (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (AttrWrites a))
    (stack : IndentStack a c a.scratch count paid) : IndentStack a t a.scratch count paid := by
  rcases stack with ⟨lower,cap,paidBound,initialized,zero,increasing,charge,triangle⟩
  have same : ∀ i, i < count → levelIndent t a.scratch i = levelIndent c a.scratch i :=
    fun i hi => indent_unchanged buffers effect i (by omega)
  refine ⟨lower,cap,paidBound,?_,by rw [same 0 (by omega)]; exact zero,?_,?_,triangle⟩
  · intro i hi j hj
    exact effect.2.2.2.2.2.1 _ (initialized i hi j hj)
  · intro i j hij hj
    rw [same i (by omega),same j hj]
    exact increasing i j hij hj
  · have eq : (List.range count).map (levelIndent t a.scratch) =
        (List.range count).map (levelIndent c a.scratch) := by
      apply List.map_congr_left
      intro i hi
      exact same i (List.mem_range.mp hi)
    rwa [eq]

theorem tokenPrefix_after_attrs (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (AttrWrites a))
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
      apply attr_outside_region buffers region (by change BufferRole.tokens ≠ .levels; decide)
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

def refusalRegion (a : EntryInput) : Region := ⟨"refs",.refusals,a.refusals,20*12,4,true⟩
theorem refusalRegion_member (a : EntryInput) : refusalRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self)

theorem refusalPrefix_after_attrs (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (AttrWrites a))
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
      apply attr_outside_region buffers region (by change BufferRole.refusals ≠ .levels; decide)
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

theorem current_after_attrs (current : Current a c s count)
    (effect : Effect LaserFragment.fn_935 c t (AttrWrites a))
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (keeps : Keeps keep c t) : Current a t s count := by
  rcases current with ⟨buffers,live,callers,bounded,inputs,tokPrefix,refPrefix⟩
  refine ⟨root_buffers_after buffers effect.1 effect.2.2.2.2.2.1 immutable,
    Split.live_after live effect,effect.2.1.trans callers,bounded,?_,
    tokenPrefix_after_attrs buffers effect tokPrefix,refusalPrefix_after_attrs buffers effect refPrefix⟩
  intro nv hn
  rw [keeps nv.1 (by
    simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl)
    all_goals simp [keep])]
  exact inputs nv hn

#print axioms current_after_attrs
#print axioms stack_after_attrs
#print axioms tokenPrefix_after_attrs
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
