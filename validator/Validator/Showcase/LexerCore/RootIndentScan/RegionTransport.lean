import Validator.Showcase.LexerCore.RootIndentScan.MemoryTransport

/-!
[inferred] Region disjointness transports initialized records through either
token or live-Level writes; it never requires padding initialized.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve saved stacks and output prefixes across indentation writes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def RegionMemory (r : Region) (c t : Config) : Prop :=
  ∀ addr, r.Contains addr → t.state.mem addr = c.state.mem addr

theorem different_region_disjoint (buffers : RootBuffers a c) (r q : Region)
    (hr : r ∈ entryRegions lexerS3 a) (hq : q ∈ entryRegions lexerS3 a)
    (writable : r.writable = true) (notConstant : r.role ≠ .constant)
    (different : r.role ≠ q.role) : r.Disjoint q := by
  rcases buffers.1.1.2.2.2.2.2.2.2.1 r hr q hq (by intro h; exact different (congrArg Region.role h)) with disjoint | pool | pool
  · exact disjoint
  · exact False.elim (notConstant pool.2.1)
  · exact False.elim (notConstant pool.2.2.1)

theorem effect_region_memory (buffers : RootBuffers a c) (effect : Effect LaserFragment.fn_935 c t writes)
    (r q : Region) (hr : r ∈ entryRegions lexerS3 a) (hq : q ∈ entryRegions lexerS3 a)
    (writable : r.writable = true) (notConstant : r.role ≠ .constant) (different : r.role ≠ q.role)
    (covered : ∀ addr, writes addr → r.Contains addr) : RegionMemory q c t := by
  have disjoint := different_region_disjoint buffers r q hr hq writable notConstant different
  intro addr inside
  exact (effect.2.2.2.2.1 addr (by
    intro wrote
    have written := covered addr wrote
    rcases disjoint with left | right <;> rcases inside with ⟨lo,hi⟩ <;> rcases written with ⟨wl,wh⟩ <;> omega)).1

theorem RegionMemory.readLE (same : RegionMemory r c t) (nowrap : r.NoWrap)
    (offset bytes : Nat) (bound : offset+bytes ≤ r.bytes) :
    t.state.mem.readLE (r.base+BitVec.ofNat 64 offset) bytes = c.state.mem.readLE (r.base+BitVec.ofNat 64 offset) bytes := by
  apply Validator.Lower.readLE_congr
  intro j hj
  rw [BitVec.add_assoc,← BitVec.ofNat_add]
  exact same _ (region_contains_byte r nowrap (offset+j) (by omega))

theorem region_stack (buffers : RootBuffers a c) (same : RegionMemory r c t)
    (hr : r ∈ entryRegions lexerS3 a) (extent : r.bytes = 5793*16)
    (initialized : ∀ addr, c.state.initialized addr = true → t.state.initialized addr = true)
    (stack : IndentStack a c r.base count paid) : IndentStack a t r.base count paid := by
  have values (i : Nat) (inside : i < count) : levelIndent t r.base i = levelIndent c r.base i := by
    apply congrArg BitVec.toNat
    exact same.readLE (region_nowrap buffers r hr) (16*i) 8 (by rw [extent]; have := stack.2.1; omega)
  rcases stack with ⟨lower,upper,paidBound,prefix_,zero,strict,charged,triangle⟩
  refine ⟨lower,upper,paidBound,?_,?_,?_,?_,triangle⟩
  · intro i hi j hj; exact initialized _ (prefix_ i hi j hj)
  · rw [values 0 (by omega)]; exact zero
  · intro i j ij jc; rw [values i (by omega),values j jc]; exact strict i j ij jc
  · have eq : (List.range count).map (levelIndent t r.base) = (List.range count).map (levelIndent c r.base) := by
      apply List.map_congr_left
      intro i hi; exact values i (List.mem_range.mp hi)
    rw [eq]; exact charged

theorem region_tokens (buffers : RootBuffers a c) (same : RegionMemory (tokenRegion a) c t)
    (initialized : ∀ addr, c.state.initialized addr = true → t.state.initialized addr = true)
    (tokens : TokenPrefix a c count) : TokenPrefix a t count := by
  rcases tokens with ⟨countBound,prefix_,valid⟩
  have fields (i off : Nat) (inside : i < count) (offset : off ≤ 12) :
      t.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*i)+BitVec.ofNat 64 off) 4 =
      c.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*i)+BitVec.ofNat 64 off) 4 := by
    rw [BitVec.add_assoc,← BitVec.ofNat_add]
    exact same.readLE (region_nowrap buffers _ (token_region_member a)) (16*i+off) 4 (by change 16*i+off+4 ≤ a.tokenCapacity*16; omega)
  refine ⟨countBound,fun j hj => initialized _ (prefix_ j hj),?_⟩
  intro i inside
  have record : readToken t.state.mem a.tokens i = readToken c.state.mem a.tokens i := by
    simp only [readToken]
    have f0 := fields i 0 inside (by omega)
    have f4 := fields i 4 inside (by omega)
    have f8 := fields i 8 inside (by omega)
    have f12 := fields i 12 inside (by omega)
    rw [Token.mk.injEq]
    exact ⟨by simpa using f0,f4,f8,f12⟩
  rw [record]; exact valid i inside

theorem region_refusals (buffers : RootBuffers a c) (same : RegionMemory (refusalRegion a) c t)
    (initialized : ∀ addr, c.state.initialized addr = true → t.state.initialized addr = true)
    (prefix_ : RefusalPrefix a c count) : RefusalPrefix a t count := by
  rcases prefix_ with ⟨countBound,prefix_,valid⟩
  have fields (i off : Nat) (inside : i < count) (offset : off ≤ 8) :
      t.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 off) 4 =
      c.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 off) 4 := by
    rw [BitVec.add_assoc,← BitVec.ofNat_add]
    exact same.readLE (region_nowrap buffers _ (refusal_region_member a)) (12*i+off) 4 (by change 12*i+off+4 ≤ 20*12; omega)
  refine ⟨countBound,fun j hj => initialized _ (prefix_ j hj),?_⟩
  intro i inside
  have record : readRefusal t.state.mem a.refusals i = readRefusal c.state.mem a.refusals i := by
    simp only [readRefusal]
    have f0 := fields i 0 inside (by omega)
    have f4 := fields i 4 inside (by omega)
    have f8 := fields i 8 inside (by omega)
    rw [Refusal.mk.injEq]
    exact ⟨by simpa using f0,f4,f8⟩
  rw [record]; exact valid i inside

#print axioms effect_region_memory
#print axioms region_tokens
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
