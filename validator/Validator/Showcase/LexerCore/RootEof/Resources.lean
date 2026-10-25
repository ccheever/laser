import Validator.Showcase.LexerCore.RootSplit.Contracts
import Validator.Showcase.LexerCore.RootEof.Effect
import Validator.Showcase.LexerCore.MemoryFacts

/-!
[inferred] EOF emits only into the token region. Refusal records and live levels
retain their initialized values by the entry contract's region separation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — final resource preservation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules Validator.Lower
set_option maxRecDepth 8192

abbrev tokenRegion (a : EntryInput) : Region :=
  ⟨"toks",.tokens,a.tokens,a.tokenCapacity*16,4,true⟩
abbrev refusalRegion (a : EntryInput) : Region :=
  ⟨"refs",.refusals,a.refusals,20*12,4,true⟩
abbrev levelRegion (a : EntryInput) : Region :=
  ⟨"levels",.levels,a.scratch,5793*16,8,true⟩

theorem token_member : tokenRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_of_mem _ List.mem_cons_self

theorem refusal_member : refusalRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self)

theorem level_member : levelRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self))

theorem token_outside_region (contract : InputContract lexerS3 a mem)
    (member : r ∈ entryRegions lexerS3 a) (writable : r.writable = true)
    (different : r.role ≠ .tokens) (inside : r.Contains addr)
    (room : first+slots ≤ a.tokenCapacity) : ¬ TokenRange a first slots addr := by
  have ne : r ≠ tokenRegion a := by intro h; exact different (congrArg Region.role h)
  have compatible := contract.2.2.2.2.2.2.2.1 r member _ token_member ne
  have separate : r.Disjoint (tokenRegion a) := by
    rcases compatible with h | h | h
    · exact h
    · simp [Region.ImagePool,writable] at h
    · simp [Region.ImagePool] at h
  rcases separate with h | h <;>
    simp only [Region.Contains] at inside <;>
    simp only [Region.Disjoint,tokenRegion] at h <;>
    simp only [TokenRange,ByteRange] <;> omega

theorem region_byte_same (contract : InputContract lexerS3 a c.state.mem)
    (effect : Effect fn c t (TokenRange a first slots) mutable)
    (member : r ∈ entryRegions lexerS3 a) (writable : r.writable = true)
    (different : r.role ≠ .tokens) (room : first+slots ≤ a.tokenCapacity)
    (inside : i < r.bytes) :
    t.state.mem (r.base+BitVec.ofNat 64 i) = c.state.mem (r.base+BitVec.ofNat 64 i) ∧
    t.state.initialized (r.base+BitVec.ofNat 64 i) = c.state.initialized (r.base+BitVec.ofNat 64 i) := by
  have nowrap := (contract.2.2.2.2.2.2.1 r member).1
  exact effect.2.2.2.2.1 _ (token_outside_region contract member writable different
    (region_offset_contains r nowrap i inside) room)

theorem refusal_of_token_effect (contract : InputContract lexerS3 a c.state.mem)
    (effect : Effect fn c t (TokenRange a first slots) mutable)
    (room : first+slots ≤ a.tokenCapacity) (prefixRef : RefusalPrefix a c count) :
    RefusalPrefix a t count := by
  rcases prefixRef with ⟨bound,initialized,valid⟩
  have bytes (i : Nat) (hi : i < 240) := region_byte_same contract effect
    (r := refusalRegion a) refusal_member rfl (show BufferRole.refusals ≠ .tokens from by decide) room hi
  refine ⟨bound,?_,?_⟩
  · intro i hi
    simp only [Nat.zero_add]
    rw [(bytes i (by omega)).2]
    simpa only [Nat.zero_add] using initialized i hi
  · intro i hi
    have fields (off : Nat) (hoff : off ≤ 8) :
        t.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 off) 4 =
        c.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 off) 4 := by
      apply readLE_congr
      intro k hk
      have eq : a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 off+BitVec.ofNat 64 k =
          a.refusals+BitVec.ofNat 64 (12*i+(off+k)) := by
        simp only [BitVec.ofNat_add,BitVec.add_assoc]
      rw [eq]
      exact (bytes _ (by omega)).1
    have same : readRefusal t.state.mem a.refusals i = readRefusal c.state.mem a.refusals i := by
      dsimp only [readRefusal]
      congr 1
      · simpa using fields 0 (by omega)
      · exact fields 4 (by omega)
      · exact fields 8 (by omega)
    rw [same]
    exact valid i hi

theorem stack_of_token_effect (contract : InputContract lexerS3 a c.state.mem)
    (effect : Effect fn c t (TokenRange a first slots) mutable)
    (room : first+slots ≤ a.tokenCapacity) (stack : IndentStack a c a.scratch count paid) :
    IndentStack a t a.scratch count paid := by
  rcases stack with ⟨lower,upper,paidBound,prefixLevels,zero,increasing,sum,triangle⟩
  have bytes (i : Nat) (hi : i < 5793*16) := region_byte_same contract effect
    (r := levelRegion a) level_member rfl (show BufferRole.levels ≠ .tokens from by decide) room hi
  have same (i : Nat) (hi : i < count) : levelIndent t a.scratch i = levelIndent c a.scratch i := by
    unfold levelIndent
    congr 1
    apply readLE_congr
    intro k hk
    have eq : a.scratch+BitVec.ofNat 64 (16*i)+BitVec.ofNat 64 k =
        a.scratch+BitVec.ofNat 64 (16*i+k) := by simp only [BitVec.ofNat_add,BitVec.add_assoc]
    rw [eq]
    exact (bytes _ (by omega)).1
  refine ⟨lower,upper,paidBound,?_,(same 0 (by omega)).trans zero,?_,?_,triangle⟩
  · intro i hi j hj
    rw [(bytes (16*i+j) (by omega)).2]
    exact prefixLevels i hi j hj
  · intro i j ij jc
    rw [same i (by omega),same j jc]
    exact increasing i j ij jc
  · have eq : (List.range count).map (levelIndent t a.scratch) =
        (List.range count).map (levelIndent c a.scratch) := by
      apply List.map_congr_left
      intro i hi
      exact same i (List.mem_range.mp hi)
    rw [eq]
    exact sum

theorem stack_paid (stack : IndentStack a c base count paid) (increase : paid ≤ nextPaid)
    (bound : nextPaid ≤ a.n) : IndentStack a c base count nextPaid := by
  rcases stack with ⟨lower,upper,_,prefixLevels,zero,increasing,sum,triangle⟩
  exact ⟨lower,upper,bound,prefixLevels,zero,increasing,Nat.le_trans sum increase,
    Nat.le_trans triangle increase⟩

theorem root_tokens (buffers : RootBuffers a c) : Tokens a c := by
  refine ⟨buffers.1,?_⟩
  unfold Frame.buffer
  rw [buffers.2]
  rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
