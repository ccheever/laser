import Validator.Showcase.LexerCore.RootRecovery.RefusalModel
import Validator.Showcase.LexerCore.RootRecovery.Preserve

/-!
[inferred] Refusal stores extend only the selected output record. The token
prefix and restored stack retain their bytes under region separation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — final initialized refusal prefix.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Validator.Lower
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c t : Config}

theorem outside_ref (buffers : RootBuffers a c) (member : r ∈ entryRegions lexerS3 a)
    (writable : r.writable = true) (different : r.role ≠ .refusals) (inside : r.Contains x)
    (index : i < 20) : ¬ refWrites a i x := by
  have contract := buffers.1.1
  have ne : r ≠ areaRegion a .refs := by intro eq; exact different (congrArg Region.role eq)
  have compatible := contract.2.2.2.2.2.2.2.1 r member _ (area_member a .refs) ne
  have disjoint : r.Disjoint (areaRegion a .refs) := by
    rcases compatible with h | h | h
    · exact h
    · simp [Region.ImagePool,writable] at h
    · simp [Region.ImagePool,areaRegion] at h
  rcases disjoint with h | h <;>
    simp only [Region.Contains] at inside <;>
    simp only [Region.Disjoint,areaRegion] at h <;>
    simp only [refWrites,ByteRange] <;> omega

theorem ref_region_same (buffers : RootBuffers a c)
    (effect : ByteEffect (refWrites a i) c.state t.state) (index : i < 20)
    (member : r ∈ entryRegions lexerS3 a) (writable : r.writable = true)
    (different : r.role ≠ .refusals) (inside : off < r.bytes) :
    t.state.mem (r.base+BitVec.ofNat 64 off) = c.state.mem (r.base+BitVec.ofNat 64 off) ∧
    t.state.initialized (r.base+BitVec.ofNat 64 off) = c.state.initialized (r.base+BitVec.ofNat 64 off) := by
  have nowrap := (buffers.1.1.2.2.2.2.2.2.1 r member).1
  exact effect.1 _ (outside_ref buffers member writable different
    (Hoare.CoreRules.region_offset_contains r nowrap off inside) index)

theorem ref_stack (buffers : RootBuffers a c)
    (effect : ByteEffect (refWrites a i) c.state t.state) (index : i < 20)
    (stack : IndentStack a c a.scratch count paid) : IndentStack a t a.scratch count paid := by
  have same (j : Nat) (hj : j < 5793*16) := ref_region_same buffers effect index
    (r := areaRegion a .levels) (area_member a .levels) rfl (by simp [areaRegion]) hj
  simp only [areaRegion] at same
  apply stack_transport stack
  · intro j hj k hk
    exact effect.2.1 _ (stack.2.2.2.1 j hj k hk)
  · intro j hj
    unfold levelIndent
    exact congrArg BitVec.toNat (readLE_region_same (r := areaRegion a .levels)
      (fun k hk => (same k hk).1) (by have := stack.2.1; change 16*j+8 ≤ 5793*16; omega))

theorem ref_token_prefix (buffers : RootBuffers a c)
    (effect : ByteEffect (refWrites a i) c.state t.state) (index : i < 20)
    (prefixTokens : TokenPrefix a c count) : TokenPrefix a t count := by
  have same (j : Nat) (hj : j < a.tokenCapacity*16) := ref_region_same buffers effect index
    (r := tokenRegion a) (token_member a) rfl (by simp [tokenRegion]) hj
  simp only [tokenRegion] at same
  refine ⟨prefixTokens.1,?_,?_⟩
  · intro j hj
    exact effect.2.1 _ (prefixTokens.2.1 j hj)
  · intro j hj
    have fields (off : Nat) (hoff : off ≤ 12) :
        t.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off) 4 =
        c.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 off) 4 := by
      simp only [BitVec.add_assoc,←BitVec.ofNat_add]
      exact readLE_region_same (r := tokenRegion a) (fun k hk => (same k hk).1)
        (by have := prefixTokens.1; change 16*j+off+4 ≤ a.tokenCapacity*16; omega)
    have eq : readToken t.state.mem a.tokens j = readToken c.state.mem a.tokens j := by
      dsimp only [readToken]
      congr 1
      · simpa using fields 0 (by omega)
      · exact fields 4 (by omega)
      · exact fields 8 (by omega)
      · exact fields 12 (by omega)
    rw [eq]
    exact prefixTokens.2.2 j hj

theorem refusal_prefix (buffers : RootBuffers a c) (old : RefusalPrefix a c count) (index : count < 20)
    (refusalBounds : 1 ≤ refusal ∧ refusal ≤ 7) (lineBounds : 1 ≤ line ∧ line ≤ a.n)
    (colBounds : 1 ≤ col ∧ col ≤ a.n+1)
    (effect : ByteEffect (refWrites a count) c.state t.state)
    (modelMem : t.state.mem = (refusalModel a c.state count refusal line col).mem)
    (modelInit : t.state.initialized = (refusalModel a c.state count refusal line col).initialized) :
    RefusalPrefix a t (count+1) := by
  have facts := area_facts buffers .refs
  have nowrap := facts.nowrap
  change a.refusals.toNat+20*12 ≤ 2^64 at nowrap
  refine ⟨by omega,?_,?_⟩
  · intro j hj
    simp only [Nat.zero_add]
    by_cases before : j < 12*count
    · exact effect.2.1 _ (by simpa only [Nat.zero_add] using old.2.1 j before)
    · have eq : j = 12*count+(j-12*count) := by omega
      rw [modelInit,eq]
      exact refusal_initialized buffers index c.state _ (by omega)
  · intro j hj
    by_cases before : j < count
    · have fields (off : Nat) (hoff : off ≤ 8) :
          t.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*j)+BitVec.ofNat 64 off) 4 =
          c.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*j)+BitVec.ofNat 64 off) 4 := by
        apply readLE_congr
        intro k hk
        have addr : (a.refusals+BitVec.ofNat 64 (12*j)+BitVec.ofNat 64 off+BitVec.ofNat 64 k).toNat =
            a.refusals.toNat+12*j+off+k := by
          simp only [BitVec.add_assoc,←BitVec.ofNat_add]
          simpa only [Nat.add_assoc] using add_toNat a.refusals (12*j+(off+k)) (by omega)
        exact (effect.1 _ (by simp only [refWrites,ByteRange,addr]; omega)).1
      have eq : readRefusal t.state.mem a.refusals j = readRefusal c.state.mem a.refusals j := by
        dsimp only [readRefusal]
        congr 1
        · simpa using fields 0 (by omega)
        · exact fields 4 (by omega)
        · exact fields 8 (by omega)
      rw [eq]
      exact old.2.2 j before
    · have eq : j = count := by omega
      subst j
      rw [modelMem,refusal_read]
      have maxInput : a.n ≤ 16777214 := buffers.1.1.1
      have refSmall : refusal < 2^32 := by omega
      have lineSmall : line < 2^32 := by omega
      have colSmall : col < 2^32 := by omega
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt refSmall,Nat.mod_eq_of_lt lineSmall,
        Nat.mod_eq_of_lt colSmall] using
        (show 1 ≤ refusal ∧ refusal ≤ 7 ∧ 1 ≤ line ∧ line ≤ a.n ∧ 1 ≤ col ∧ col ≤ a.n+1 from
          ⟨refusalBounds.1,refusalBounds.2,lineBounds.1,lineBounds.2,colBounds.1,colBounds.2⟩)

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
