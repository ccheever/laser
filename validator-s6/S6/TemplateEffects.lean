import S6.TemplateIR
import Validator.Showcase.LaneLemmas

/-!
[inferred] A complete record readback plus its byte footprint determines exact
shared memory. This rule can strengthen summarized calls without a call-site
history; a depth-only readback cannot instantiate it.
-- @ref LLP 0002.003.001#8-the-s6-pilot — separate compositional record effects from the remaining source/IR bridge.
-/
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

private theorem four_bytes (s t : Mem) (addr : Addr) (j : Nat) (hj : j < 4)
    (same : s.readLE addr 4 = t.readLE addr 4) :
    s (addr+BitVec.ofNat 64 j) = t (addr+BitVec.ofNat 64 j) := by
  rw [← Validator.Showcase.readLE_byte s addr 4 j hj,same,Validator.Showcase.readLE_byte t addr 4 j hj]

theorem token_bytes_ext (s t : Mem) (base : Addr) (index j : Nat) (hj : j < 16)
    (same : readToken s base index = readToken t base index) :
    s (base+BitVec.ofNat 64 (16*index+j)) = t (base+BitVec.ofNat 64 (16*index+j)) := by
  have one (off : Nat) (lo : off ≤ j) (hi : j < off+4)
      (field : s.readLE (base+BitVec.ofNat 64 (16*index)+BitVec.ofNat 64 off) 4 =
        t.readLE (base+BitVec.ofNat 64 (16*index)+BitVec.ofNat 64 off) 4) :
      s (base+BitVec.ofNat 64 (16*index+j)) = t (base+BitVec.ofNat 64 (16*index+j)) := by
    have value := four_bytes s t (base+BitVec.ofNat 64 (16*index)+BitVec.ofNat 64 off)
      (j-off) (by omega) field
    have address : base+BitVec.ofNat 64 (16*index)+BitVec.ofNat 64 off+BitVec.ofNat 64 (j-off) =
        base+BitVec.ofNat 64 (16*index+j) := by
      rw [BitVec.add_assoc,← BitVec.ofNat_add,BitVec.add_assoc,← BitVec.ofNat_add]
      congr 2
      omega
    rw [address] at value
    exact value
  by_cases h0 : j < 4
  · simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
      four_bytes s t (base+BitVec.ofNat 64 (16*index)) j h0 (congrArg Token.start same)
  by_cases h4 : j < 8
  · exact one 4 (by omega) h4 (congrArg Token.finish same)
  by_cases h8 : j < 12
  · exact one 8 (by omega) h8 (congrArg Token.line same)
  exact one 12 (by omega) hj (congrArg Token.colKind same)

/-- Equal full records and full initialization determine all bytes and initialized
bits when both updates preserve the complement of that one-record footprint. -/
theorem token_effect_ext (a : EntryInput) (initial s t : State) (index : Nat)
    (sEffect : ByteEffect (TokenRange a index 1) initial s)
    (tEffect : ByteEffect (TokenRange a index 1) initial t)
    (same : readToken s.mem a.tokens index = readToken t.mem a.tokens index)
    (si : ∀ j, j < 16 → s.initialized (a.tokens+BitVec.ofNat 64 (16*index+j)) = true)
    (ti : ∀ j, j < 16 → t.initialized (a.tokens+BitVec.ofNat 64 (16*index+j)) = true) :
    s.mem = t.mem ∧ s.initialized = t.initialized := by
  have address (x : Addr) (inside : TokenRange a index 1 x) :
      ∃ j, j < 16 ∧ x = a.tokens+BitVec.ofNat 64 (16*index+j) := by
    let j := x.toNat-(a.tokens.toNat+16*index)
    have lo : a.tokens.toNat+16*index ≤ x.toNat := inside.1
    have hi : x.toNat < a.tokens.toNat+16*index+16 := inside.2
    have hx : a.tokens.toNat+(16*index+j) = x.toNat := by dsimp [j]; omega
    refine ⟨j,by dsimp [j]; omega,?_⟩
    calc
      x = BitVec.ofNat 64 (a.tokens.toNat+(16*index+j)) := by rw [hx]; simp
      _ = a.tokens+BitVec.ofNat 64 (16*index+j) := by simp [BitVec.ofNat_add]
  constructor
  · funext x
    by_cases inside : TokenRange a index 1 x
    · obtain ⟨j,hj,rfl⟩ := address x inside
      exact token_bytes_ext s.mem t.mem a.tokens index j hj same
    · exact (sEffect.1 x inside).1.trans (tEffect.1 x inside).1.symm
  · funext x
    by_cases inside : TokenRange a index 1 x
    · obtain ⟨j,hj,rfl⟩ := address x inside
      exact (si j hj).trans (ti j hj).symm
    · exact (sEffect.1 x inside).2.trans (tEffect.1 x inside).2.symm

#print axioms token_bytes_ext
#print axioms token_effect_ext
end S6.Pilot
