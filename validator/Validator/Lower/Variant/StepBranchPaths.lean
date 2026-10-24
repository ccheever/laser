import Validator.Lower.Variant.StepSegments

/-!
[inferred] Compositional image placement for loop-free read-only statements.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — evolving conditional fetches.
-/
namespace Validator.Lower.Variant
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def ReadOnly : Showcase.Stmt → Bool
  | .skip => true
  | .inst i => (lower i).all ExtraPlain
  | .seq a b | .ite _ a b => ReadOnly a && ReadOnly b
  | .while .. => false

theorem trace_framed (p : Showcase.Stmt) (hp : loopFree p = true) (hr : ReadOnly p = true)
    (base : Addr) (out : Region) (start : Nat) (hl : Segment start (code p))
    (s : Arm64.State) (hpc : s.pc = base + BitVec.ofNat 64 (4*start)) :
    FramedPath base out (trace p s) s := by
  induction p generalizing start s with
  | skip => trivial
  | inst i => exact segment_framed base out start (lower i) hl hr s hpc
  | seq a b ia ib =>
    have hs : loopFree a = true ∧ loopFree b = true := by simpa [loopFree] using hp
    have hrs : ReadOnly a = true ∧ ReadOnly b = true := by simpa [ReadOnly] using hr
    rw [trace, framed_append]
    refine ⟨ia hs.1 hrs.1 start (segment_left _ _ _ hl) s hpc,
      ib hs.2 hrs.2 (start+(code a).length) (segment_right _ _ _ hl) _ ?_⟩
    rw [trace_pc a hs.1, hpc]
    simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
  | ite c yes no iy ino =>
    have hs : loopFree yes = true ∧ loopFree no = true := by simpa [loopFree] using hp
    have hrs : ReadOnly yes = true ∧ ReadOnly no = true := by simpa [ReadOnly] using hr
    by_cases hskip : isSkip no = true
    · simp only [code, hskip, ↓reduceIte, List.append_assoc] at hl
      rw [trace]
      simp only [hskip, Bool.false_eq_true, ↓reduceIte]
      rw [framed_append]
      have hhead := head_framed base out start c (BitVec.ofNat 64 (4*(code yes).length+4)) s
        (segment_left _ _ _ hl) hpc
      refine ⟨hhead, ?_⟩
      split
      · apply iy hs.1 hrs.1 (start+2) (by simpa using segment_right _ _ _ hl)
        rw [head_pc, if_pos ‹_›, hpc]
        simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
      · trivial
    · simp only [code, hskip, ↓reduceIte, List.append_assoc] at hl
      rw [trace]
      simp only [hskip, Bool.false_eq_true, ↓reduceIte]
      rw [framed_append]
      have hhead := head_framed base out start c (BitVec.ofNat 64 (4*(code yes).length+8)) s
        (segment_left _ _ _ hl) hpc
      refine ⟨hhead, ?_⟩
      let rest := segment_right start _ _ hl
      have hy := segment_left _ _ _ rest
      have hrest := segment_right _ _ _ rest
      have hj := segment_left _ _ _ hrest
      have hn := segment_right _ _ _ hrest
      split
      · rw [framed_append]
        have hyespc : (execList [cmp c, Arm64.Instr.branchCond (condCode c.op ^^^ 1#4)
            (BitVec.ofNat 64 (4*(code yes).length+8))] s).pc = base+BitVec.ofNat 64 (4*(start+2)) := by
          rw [head_pc, if_pos ‹_›, hpc]
          simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
        refine ⟨iy hs.1 hrs.1 (start+2) (by simpa using hy) _ hyespc, ?_⟩
        have hbranchpc : (execList (trace yes (execList [cmp c, Arm64.Instr.branchCond (condCode c.op ^^^ 1#4)
            (BitVec.ofNat 64 (4*(code yes).length+8))] s))
            (execList [cmp c, Arm64.Instr.branchCond (condCode c.op ^^^ 1#4)
            (BitVec.ofNat 64 (4*(code yes).length+8))] s)).pc =
            base + BitVec.ofNat 64 (4*(start+2+(code yes).length)) := by
          rw [trace_pc yes hs.1, hyespc]
          simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
        refine ⟨segment_at base _ _ hj ⟨0,by simp⟩ _ ?_, outside_refl _ _, trivial⟩
        simpa using hbranchpc
      · apply ino hs.2 hrs.2 (start+2+(code yes).length+1) (by simpa [Nat.add_assoc] using hn)
        rw [head_pc, if_neg ‹_›, hpc]
        have hn : 4*start+4+(4*(code yes).length+8) = 4*(start+2+(code yes).length+1) := by omega
        change base + BitVec.ofNat 64 (4*start) + BitVec.ofNat 64 4 +
          BitVec.ofNat 64 (4*(code yes).length+8) = _
        calc
          _ = base + BitVec.ofNat 64 (4*start+4+(4*(code yes).length+8)) := by
            simp only [BitVec.ofNat_add, BitVec.add_assoc]
          _ = _ := by rw [hn]

  | «while» => contradiction

#print axioms trace_framed
end Validator.Lower.Variant
