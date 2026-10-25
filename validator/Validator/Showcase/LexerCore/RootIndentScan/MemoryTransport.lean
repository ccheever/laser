import Validator.Showcase.LexerCore.RootIndentScan.LevelMemory
import Validator.Showcase.LexerCore.RootIndentScan.Path
import Validator.Showcase.LexerCore.MemoryFacts

/-!
[inferred] Token-only helper effects preserve every other contractual region,
including the two writable scratch partitions and refusal storage.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain initialized stacks and refusal prefixes across scan.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

def tokenRegion (a : EntryInput) : Region := ⟨"toks",.tokens,a.tokens,a.tokenCapacity*16,4,true⟩
def refusalRegion (a : EntryInput) : Region := ⟨"refs",.refusals,a.refusals,20*12,4,true⟩
def savedRegion (a : EntryInput) : Region := ⟨"saved",.saved,savedBase a,5793*16,8,true⟩

 theorem token_region_member (a : EntryInput) : tokenRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_of_mem _ List.mem_cons_self

 theorem refusal_region_member (a : EntryInput) : refusalRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self)

 theorem saved_region_member (a : EntryInput) : savedRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _
    (List.mem_cons_of_mem _ List.mem_cons_self)))

 theorem region_nowrap (h : RootBuffers a c) (r : Region) (member : r ∈ entryRegions lexerS3 a) : r.NoWrap :=
  (h.1.1.2.2.2.2.2.2.1 r member).1

 theorem region_contains_byte (r : Region) (nowrap : r.NoWrap) (i : Nat) (inside : i < r.bytes) :
    r.Contains (r.base+BitVec.ofNat 64 i) := by
  have ibound : i < 2^64 := by unfold Region.NoWrap at nowrap; omega
  have bound : r.base.toNat+i < 2^64 := by unfold Region.NoWrap at nowrap; omega
  simp only [Region.Contains,BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt ibound,
    Nat.mod_eq_of_lt bound]
  constructor <;> omega

 theorem token_disjoint (h : RootBuffers a c) (r : Region) (member : r ∈ entryRegions lexerS3 a)
    (other : r.role ≠ .tokens) : (tokenRegion a).Disjoint r := by
  have different : tokenRegion a ≠ r := by
    intro same
    exact other (congrArg Region.role same.symm)
  rcases h.1.1.2.2.2.2.2.2.2.1 _ (token_region_member a) r member different with disjoint | pool | pool
  · exact disjoint
  · have impossible : BufferRole.tokens = .constant := pool.2.1
    cases impossible
  · have impossible : BufferRole.tokens = .constant := pool.2.2.1
    cases impossible

 theorem token_effect_region (a : EntryInput) (c t : Config) (first count : Nat)
    (buffers : RootBuffers a c) (credit : first+count ≤ a.tokenCapacity)
    (effect : Effect LaserFragment.fn_935 c t (TokenRange a first count))
    (r : Region) (member : r ∈ entryRegions lexerS3 a) (other : r.role ≠ .tokens)
    (addr : Addr) (inside : r.Contains addr) :
    t.state.mem addr = c.state.mem addr ∧ t.state.initialized addr = c.state.initialized addr := by
  apply effect.2.2.2.2.1 addr
  intro wrote
  have disjoint := token_disjoint buffers r member other
  rcases wrote with ⟨lower,upper⟩
  change a.tokens.toNat+a.tokenCapacity*16 ≤ r.base.toNat ∨
    r.base.toNat+r.bytes ≤ a.tokens.toNat at disjoint
  unfold Region.Contains at inside
  rcases disjoint with left | right <;> omega

 theorem token_effect_readLE (a : EntryInput) (c t : Config) (first count : Nat)
    (buffers : RootBuffers a c) (credit : first+count ≤ a.tokenCapacity)
    (effect : Effect LaserFragment.fn_935 c t (TokenRange a first count))
    (r : Region) (member : r ∈ entryRegions lexerS3 a) (other : r.role ≠ .tokens)
    (offset bytes : Nat) (bound : offset+bytes ≤ r.bytes) :
    t.state.mem.readLE (r.base+BitVec.ofNat 64 offset) bytes =
      c.state.mem.readLE (r.base+BitVec.ofNat 64 offset) bytes := by
  apply Validator.Lower.readLE_congr
  intro j hj
  have inside : r.Contains (r.base+BitVec.ofNat 64 offset+BitVec.ofNat 64 j) := by
    rw [BitVec.add_assoc,← BitVec.ofNat_add]
    exact region_contains_byte r (region_nowrap buffers r member) (offset+j) (by omega)
  exact (token_effect_region a c t first count buffers credit effect r member other _ inside).1

 theorem token_effect_stack (a : EntryInput) (c t : Config) (first tokens : Nat)
    (buffers : RootBuffers a c) (credit : first+tokens ≤ a.tokenCapacity)
    (effect : Effect LaserFragment.fn_935 c t (TokenRange a first tokens))
    (r : Region) (member : r ∈ entryRegions lexerS3 a) (other : r.role ≠ .tokens)
    (extent : r.bytes = 5793*16) (count paid : Nat)
    (stack : IndentStack a c r.base count paid) : IndentStack a t r.base count paid := by
  have countBound := stack.2.1
  have values (i : Nat) (inside : i < count) : levelIndent t r.base i = levelIndent c r.base i := by
    exact congrArg BitVec.toNat (token_effect_readLE a c t first tokens buffers credit effect r member other
      (16*i) 8 (by omega))
  rcases stack with ⟨lower,upper,paidBound,initialized,zero,strict,charged,triangle⟩
  refine ⟨lower,upper,paidBound,?_,?_,?_,?_,triangle⟩
  · intro i hi j hj
    exact effect.2.2.2.2.2.1 _ (initialized i hi j hj)
  · rw [values 0 (by omega)]; exact zero
  · intro i j ij jc
    rw [values i (by omega),values j jc]
    exact strict i j ij jc
  · have same : (List.range count).map (levelIndent t r.base) =
        (List.range count).map (levelIndent c r.base) := by
      apply List.map_congr_left
      intro i hi
      exact values i (List.mem_range.mp hi)
    rw [same]
    exact charged

 theorem token_effect_refusals (a : EntryInput) (c t : Config) (first tokens count : Nat)
    (buffers : RootBuffers a c) (credit : first+tokens ≤ a.tokenCapacity)
    (effect : Effect LaserFragment.fn_935 c t (TokenRange a first tokens))
    (refusals : RefusalPrefix a c count) : RefusalPrefix a t count := by
  rcases refusals with ⟨countBound,initialized,valid⟩
  have fields (i off : Nat) (inside : i < count) (offset : off ≤ 8) :
      t.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 off) 4 =
      c.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 off) 4 := by
    rw [BitVec.add_assoc,← BitVec.ofNat_add]
    exact token_effect_readLE a c t first tokens buffers credit effect (refusalRegion a)
      (refusal_region_member a) (by intro eq; cases eq) (12*i+off) 4 (by change 12*i+off+4 ≤ 20*12; omega)
  refine ⟨countBound,?_,?_⟩
  · intro j hj
    exact effect.2.2.2.2.2.1 _ (initialized j hj)
  · intro i inside
    have record : readRefusal t.state.mem a.refusals i = readRefusal c.state.mem a.refusals i := by
      simp only [readRefusal]
      have f0 := fields i 0 inside (by omega)
      have f4 := fields i 4 inside (by omega)
      have f8 := fields i 8 inside (by omega)
      rw [Refusal.mk.injEq]
      exact ⟨by simpa using f0,f4,f8⟩
    rw [record]
    exact valid i inside

#print axioms token_effect_stack
#print axioms token_effect_refusals
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
