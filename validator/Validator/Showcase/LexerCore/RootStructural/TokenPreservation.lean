import Validator.Showcase.LexerCore.RootStructural.Preservation
import Validator.Showcase.LexerCore.RootStructural.Emission

/-! [inferred] The helper's token footprint leaves the stack and refusal prefix fixed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — disjoint root resources across newline calls.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

variable {a : EntryInput} {c t : Config}

theorem token_outside_region (buffers : RootBuffers a c) (room : committed+used ≤ a.tokenCapacity)
    (member : r ∈ entryRegions lexerS3 a) (other : r.role ≠ .tokens) (hx : r.Contains x) :
    ¬ TokenRange a committed used x := by
  intro wrote
  have inside : (Simple.tokenRegion a).Contains x := by
    unfold TokenRange ByteRange at wrote
    change a.tokens.toNat ≤ x.toNat ∧ x.toNat < a.tokens.toNat+a.tokenCapacity*16
    constructor <;> omega
  have ne : Simple.tokenRegion a ≠ r := by
    intro eq
    exact other (congrArg Region.role eq.symm)
  have compat := buffers.1.1.2.2.2.2.2.2.2.1 _ (Simple.tokenRegion_member a) r member ne
  rcases compat with disjoint | image | image
  · unfold Region.Disjoint Region.Contains at *
    rcases disjoint with h | h <;> omega
  · have bad := image.2.2.2.1
    change true = false at bad
    contradiction
  · have bad := image.2.2.2.2.1
    change true = false at bad
    contradiction

theorem stack_after_token (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (TokenRange a committed used))
    (room : committed+used ≤ a.tokenCapacity)
    (stack : IndentStack a c a.scratch count paid) : IndentStack a t a.scratch count paid := by
  rcases stack with ⟨lower,cap,paidBound,initialized,zero,increasing,charge,triangle⟩
  have same : ∀ i, i < count → levelIndent t a.scratch i = levelIndent c a.scratch i := by
    intro i hi
    unfold levelIndent
    congr 1
    apply readLE_congr
    intro j hj
    apply (effect.2.2.2.2.1 _ ?_).1
    apply token_outside_region buffers room (levelRegion_member a) (by change BufferRole.levels ≠ .tokens; decide)
    have hx : (levelRegion a).Contains (a.scratch+BitVec.ofNat 64 (16*i+j)) := by
      apply CoreRules.region_offset_contains _ (level_nowrap buffers)
      change 16*i+j < 5793*16
      omega
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using hx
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

theorem refusalPrefix_after_token (buffers : RootBuffers a c)
    (effect : Effect LaserFragment.fn_935 c t (TokenRange a committed used))
    (room : committed+used ≤ a.tokenCapacity)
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
      apply token_outside_region buffers room region (by change BufferRole.refusals ≠ .tokens; decide)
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

theorem token_writes_root (bound : committed+used ≤ 2*a.n+1)
    (wrote : TokenRange a committed used x) : rootWrites a x := by
  apply Or.inl
  unfold TokenRange ByteRange at *
  constructor <;> omega

theorem attr_writes_root (buffers : RootBuffers a c) (wrote : AttrWrites a x) : rootWrites a x := by
  rcases wrote with ⟨i,hi,rfl⟩
  refine Or.inr (Or.inr (Or.inl ⟨i,hi,?_⟩))
  have hn : a.scratch.toNat+5793*16 ≤ 2^64 := level_nowrap buffers
  have addr : (levelAddress a i 8).toNat = a.scratch.toNat+i*16+8 := by
    simp [levelAddress,Nat.mod_eq_of_lt (show a.scratch.toNat+i*16+8 < 2^64 by omega)]
  unfold ByteRange
  rw [addr]
  omega

#print axioms stack_after_token
#print axioms token_writes_root
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
