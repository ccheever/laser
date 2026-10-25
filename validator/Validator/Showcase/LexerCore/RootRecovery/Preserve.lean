import Validator.Showcase.LexerCore.RootRecovery.CopyFacts
import Validator.Showcase.LexerCore.Effects

/-!
[inferred] Convert the tracked model's proved byte effect into the root's
complete effect, and transport the initialized token/refusal/saved prefixes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — caller footprint and separated resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic Validator.Lower
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c t : Config} {s model : State} {readonly : List Name}

theorem effect_of_model (live : LiveFrame fn c) (callers : t.callers = c.callers)
    (rel : StoreRelation c (fn.params.flatMap paramNames) t.frame t.state model)
    (byte : ByteEffect writes c.state model) : Effect fn c t writes := by
  have localEffect : Hoare.CoreRules.LocalEffect c.frame (fn.params.flatMap paramNames) c.state
      {t.state with mem := c.state.mem,initialized := c.state.initialized,accesses := c.state.accesses} :=
    by simpa only [Hoare.LocalEffect,Hoare.CoreRules.LocalEffect,rel.1] using rel.2.1
  have liveAfter := live.local (t := { t with state :=
    {t.state with mem := c.state.mem,initialized := c.state.initialized,accesses := c.state.accesses} })
    rel.1 callers localEffect
  have actual : ByteEffect writes c.state t.state := by
    simpa only [ByteEffect,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2] using byte
  refine ⟨rel.1,callers,by have eq := localEffect.1; change t.state.nextCell = c.state.nextCell at eq; omega,liveAfter.fresh,actual.1,actual.2.1,
    fun cell _ outside => localEffect.2.2.2.2.1 cell outside,?_,actual.2.2⟩
  intro name member _
  rw [rel.1]
  exact localEffect.2.2.2.2.2 name member

theorem copy_root_effect (live : LiveFrame LaserFragment.fn_935 c)
    (callers : t.callers = c.callers)
    (rel : StoreRelation c (LaserFragment.fn_935.params.flatMap paramNames) t.frame t.state model)
    (byte : ByteEffect (slotWrites a i) c.state model) (index : i < 5793) :
    Effect LaserFragment.fn_935 c t (rootWrites a) := by
  apply (effect_of_model live callers rel byte).weaken
  intro x inside
  exact Or.inr (Or.inr (Or.inl ⟨i,index,inside⟩))

theorem stack_transport (stack : IndentStack a c base count paid)
    (prefixLevels : LevelPrefix t otherBase count)
    (same : ∀ i, i < count → levelIndent t otherBase i = levelIndent c base i) :
    IndentStack a t otherBase count paid := by
  rcases stack with ⟨lower,upper,paidBound,_,zero,increasing,sum,triangle⟩
  refine ⟨lower,upper,paidBound,prefixLevels,(same 0 (by omega)).trans zero,?_,?_,triangle⟩
  · intro i j ij jc
    rw [same i (by omega),same j jc]
    exact increasing i j ij jc
  · have eq : (List.range count).map (levelIndent t otherBase) = (List.range count).map (levelIndent c base) := by
      apply List.map_congr_left
      intro i member
      exact same i (List.mem_range.mp member)
    rw [eq]
    exact sum

theorem readLE_region_same {r : Region} (same : ∀ j, j < r.bytes →
    t.state.mem (r.base+BitVec.ofNat 64 j) = c.state.mem (r.base+BitVec.ofNat 64 j))
    (inside : off+bytes ≤ r.bytes) :
    t.state.mem.readLE (r.base+BitVec.ofNat 64 off) bytes =
      c.state.mem.readLE (r.base+BitVec.ofNat 64 off) bytes := by
  apply readLE_congr
  intro j hj
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using same (off+j) (by omega)

theorem copy_saved_stack (buffers : RootBuffers a c)
    (effect : ByteEffect (slotWrites a i) c.state t.state) (index : i < 5793)
    (stack : IndentStack a c (savedBase a) count paid) :
    IndentStack a t (savedBase a) count paid := by
  have same (j : Nat) (hj : j < 5793*16) := region_copy_same buffers effect index
    (r := areaRegion a .saved) (area_member a .saved) rfl (by simp [areaRegion]) hj
  simp only [areaRegion] at same
  apply stack_transport stack
  · intro j hj k hk
    rw [(same (16*j+k) (by have := stack.2.1; omega)).2]
    exact stack.2.2.2.1 j hj k hk
  · intro j hj
    unfold levelIndent
    exact congrArg BitVec.toNat (readLE_region_same (r := areaRegion a .saved) (fun k hk => (same k hk).1)
      (by have := stack.2.1; change 16*j+8 ≤ 5793*16; omega))

def tokenRegion (a : EntryInput) : Region := ⟨"toks",.tokens,a.tokens,a.tokenCapacity*16,4,true⟩
theorem token_member (a : EntryInput) : tokenRegion a ∈ entryRegions lexerS3 a :=
  List.mem_cons_of_mem _ List.mem_cons_self

theorem copy_token_prefix (buffers : RootBuffers a c)
    (effect : ByteEffect (slotWrites a i) c.state t.state) (index : i < 5793)
    (prefixTokens : TokenPrefix a c count) : TokenPrefix a t count := by
  have same (j : Nat) (hj : j < a.tokenCapacity*16) := region_copy_same buffers effect index
    (r := tokenRegion a) (token_member a) rfl (by simp [tokenRegion]) hj
  simp only [tokenRegion] at same
  refine ⟨prefixTokens.1,?_,?_⟩
  · intro j hj
    simp only [Nat.zero_add]
    rw [(same j (by have := prefixTokens.1; omega)).2]
    simpa only [Nat.zero_add] using prefixTokens.2.1 j hj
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

theorem copy_refusal_prefix (buffers : RootBuffers a c)
    (effect : ByteEffect (slotWrites a i) c.state t.state) (index : i < 5793)
    (prefixRefs : RefusalPrefix a c count) : RefusalPrefix a t count := by
  have same (j : Nat) (hj : j < 240) := region_copy_same buffers effect index
    (r := areaRegion a .refs) (area_member a .refs) rfl (by simp [areaRegion]) hj
  simp only [areaRegion] at same
  refine ⟨prefixRefs.1,?_,?_⟩
  · intro j hj
    simp only [Nat.zero_add]
    rw [(same j (by have := prefixRefs.1; omega)).2]
    simpa only [Nat.zero_add] using prefixRefs.2.1 j hj
  · intro j hj
    have fields (off : Nat) (hoff : off ≤ 8) :
        t.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*j)+BitVec.ofNat 64 off) 4 =
        c.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*j)+BitVec.ofNat 64 off) 4 := by
      simp only [BitVec.add_assoc,←BitVec.ofNat_add]
      exact readLE_region_same (r := areaRegion a .refs) (fun k hk => (same k hk).1)
        (by have := prefixRefs.1; change 12*j+off+4 ≤ 240; omega)
    have eq : readRefusal t.state.mem a.refusals j = readRefusal c.state.mem a.refusals j := by
      dsimp only [readRefusal]
      congr 1
      · simpa using fields 0 (by omega)
      · exact fields 4 (by omega)
      · exact fields 8 (by omega)
    rw [eq]
    exact prefixRefs.2.2 j hj

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
