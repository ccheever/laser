import SDscan.Split.Line.Visits

/-! [inferred] Every internal visit of the repeated scan is proved from its
real mask and current cursor, rather than inferred from the code bitmap.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exclude zero holes at each dynamic backedge and hit branch.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem loop_follows (blocks : Nat) (memory : Mem) (source base : Addr) (result : Nat)
    (found : ScanSpec.byteAt memory source result = 10)
    (state : Arm64.State) (start : Nat)
    (inside : start ≤ result) (count : (result-start)/16 = blocks)
    (before : ∀ i, start ≤ i → i < result → ScanSpec.byteAt memory source i ≠ 10)
    (bytes : state.mem = memory) (pointer : state.x 1 = source)
    (cursor : state.x 13 = BitVec.ofNat 64 start)
    (constant : state.v 1 = Showcase.splat 10) (pc : state.pc = base+8) :
    Follows base (loopVisits blocks) state := by
  induction blocks generalizing state start with
  | zero =>
    apply hit_follows base state pc constant
    have small : result-start < 16 := by omega
    rw [address,pointer,cursor,bytes]
    apply mask_nonzero _ _ (result-start) small
    rw [BitVec.add_assoc,←BitVec.ofNat_add,Nat.add_sub_of_le inside]
    exact found
  | succ blocks ih =>
    have advance : start+16 ≤ result := by omega
    have addressEq : address state = source+BitVec.ofNat 64 start := by rw [address,pointer,cursor]
    have empty : mask state.mem (address state) = 0 := by
      rw [bytes,addressEq]
      apply (mask_zero _ _).mpr
      intro i hi
      have kept := before (start+i) (by omega) (by omega)
      simpa only [ScanSpec.byteAt,BitVec.ofNat_add,BitVec.add_assoc] using kept
    rw [loopVisits,follows_append,miss_visit_code]
    refine ⟨miss_follows base state pc constant empty,?_⟩
    let next := calculate miss state
    have framed := code_frame miss (fun i member => gap_frame i (miss_member i member)) state
    have repeated := miss_constant state constant empty
    have nextCursor : next.x 13 = BitVec.ofNat 64 (start+16) := by
      dsimp [next]
      rw [miss_result state constant empty]
      simp +decide [gathered,Arm64.State.writeX,Arm64.State.writeV,cursor,BitVec.ofNat_add]
    have nextPC : next.pc = state.pc := by dsimp [next]; rw [miss_result state constant empty]
    exact ih next (start+16) advance (by omega) (fun i lo hi => before i (by omega) hi)
      (framed.1.trans bytes) (repeated.2.trans pointer) nextCursor repeated.1 (nextPC.trans pc)

#print axioms loop_follows
end SDscan.Split.Line
