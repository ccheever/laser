import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Flow
import SDscan.Split.InlineIdent.Helper.Access

/-! [inferred] Whole zero-mask and first-hit paths in real machine states.
-- @ref LLP 0002.003#34-producers — combine arithmetic, control, and safe loads on one path.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def zeroIndices : List Nat := interval 1842 24 ++ [1866,1867,1868]
def hitIndices : List Nat := interval 1842 24 ++ [1866] ++ interval 1869 6

theorem zero_code : zeroIndices.map atTarget = blockCode++againCode := by decide +kernel
theorem hit_code : hitIndices.map atTarget = blockCode++hitBranch::hitCode := by decide +kernel
theorem zero_bounds : ∀ index ∈ zeroIndices, 1832 ≤ index ∧ index < 1875 := by decide +kernel
theorem hit_bounds : ∀ index ∈ hitIndices, 1832 ≤ index ∧ index < 1875 := by decide +kernel

def afterZero (s : FragmentV1Machine.State) : FragmentV1Machine.State :=
  Word.execute (zeroIndices.map atTarget) s
def afterHit (s : FragmentV1Machine.State) : FragmentV1Machine.State :=
  Word.execute (hitIndices.map atTarget) s

theorem zero_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7368)
    (zero : (Lower.execList blockCode s.machine).x 0 = 0) :
    Follows atTarget base zeroIndices s.machine := by
  rw [zeroIndices,follows_append,block_indices]
  refine ⟨block_follows base s.machine pc,again_follows base _ ?_ zero⟩
  rw [block_pc,pc]
  bv_omega

theorem zero_pc (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7368)
    (zero : (Lower.execList blockCode s.machine).x 0 = 0) :
    (afterZero s).machine.pc = base+7368 := by
  simp only [afterZero,zero_code,Word.execute_machine,Lower.execList_append]
  rw [again_pc _ zero,block_pc,pc]
  bv_omega

theorem zero_cursor (s : FragmentV1Machine.State) (cursor : Nat)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor) :
    (afterZero s).machine.x 11 = BitVec.ofNat 64 (cursor+16) := by
  simp only [afterZero,zero_code,Word.execute_machine,Lower.execList_append]
  rw [again_cursor,block_gp s.machine 11 (by decide) (by decide) (by decide),position]
  rw [BitVec.ofNat_add]
  rfl

theorem zero_gp (s : FragmentV1Machine.State) (r : Fin 31)
    (r0 : r.val ≠ 0) (r5 : r.val ≠ 11) (r8 : r.val ≠ 8) (r17 : r.val ≠ 17) :
    (afterZero s).machine.x r = s.machine.x r := by
  simp only [afterZero,zero_code,Word.execute_machine,Lower.execList_append]
  rw [again_gp _ r r5,block_gp _ r r0 r8 r17]

theorem zero_constants (s : FragmentV1Machine.State) (constants : Constants s.machine) :
    Constants (afterZero s).machine := by
  simp only [afterZero,zero_code,Word.execute_machine,Lower.execList_append]
  exact again_constants _ (block_constants _ constants)

theorem zero_safe (a : EntryInput) (s : FragmentV1Machine.State) (cursor : Nat)
    (readable : SourceReadable a s) (base : s.machine.x 1 = a.source)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor) (bound : cursor ≤ a.n+47) :
    Word.Safe (zeroIndices.map atTarget) s := by
  rw [zero_code,Word.safe_append]
  refine ⟨block_safe a s cursor readable base position bound,free_safe _ _ ?_⟩
  decide +kernel

theorem hit_follows_full (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7368)
    (nonzero : (Lower.execList blockCode s.machine).x 0 ≠ 0) :
    Follows atTarget base hitIndices s.machine := by
  rw [hitIndices,List.append_assoc,follows_append,block_indices]
  refine ⟨block_follows base s.machine pc,?_,?_⟩
  · rw [block_pc,pc]
    bv_omega
  · change Follows atTarget base (interval 1869 6)
      (Arm64.exec (atTarget 1866) (Lower.execList blockCode s.machine))
    rw [branch_index]
    apply hit_follows
    rw [hit_branch_pc _ nonzero,block_pc,pc]
    bv_omega

theorem hit_pc_full (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7368)
    (nonzero : (Lower.execList blockCode s.machine).x 0 ≠ 0) :
    (afterHit s).machine.pc = base+7556 := by
  simp only [afterHit,hit_code,Word.execute_machine,Lower.execList_append,Lower.execList_cons]
  rw [hit_pc,hit_branch_pc _ nonzero,block_pc,pc]
  bv_omega

theorem hit_gp_full (s : FragmentV1Machine.State) (r : Fin 31)
    (r0 : r.val ≠ 0) (r5 : r.val ≠ 11) (r8 : r.val ≠ 8) (r17 : r.val ≠ 17) :
    (afterHit s).machine.x r = s.machine.x r := by
  simp only [afterHit,hit_code,Word.execute_machine,Lower.execList_append,Lower.execList_cons]
  rw [hit_gp _ r r0 r5,branch_gp,block_gp _ r r0 r8 r17]

theorem hit_safe (a : EntryInput) (s : FragmentV1Machine.State) (cursor : Nat)
    (readable : SourceReadable a s) (base : s.machine.x 1 = a.source)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor) (bound : cursor ≤ a.n+47) :
    Word.Safe (hitIndices.map atTarget) s := by
  rw [hit_code,Word.safe_append]
  refine ⟨block_safe a s cursor readable base position bound,free_safe _ _ ?_⟩
  decide +kernel

theorem hit_cursor (s : FragmentV1Machine.State) (cursor distance limit : Nat)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor)
    (maskDistance : (((Lower.execList blockCode s.machine).x 0).ctz >>> 2).toNat = distance)
    (bound : s.machine.x 10 = BitVec.ofNat 64 limit)
    (sumSmall : cursor+distance < 2^64) (limitSmall : limit < 2^64) :
    (afterHit s).machine.x 11 = BitVec.ofNat 64 (min (cursor+distance) limit) := by
  simp only [afterHit,hit_code,Word.execute_machine,Lower.execList_append,Lower.execList_cons]
  apply hit_value_nat _ cursor distance limit
  · rw [branch_gp,block_gp _ 11 (by decide) (by decide) (by decide)]
    exact position
  · simpa only [branch_gp] using maskDistance
  · rw [branch_gp,block_gp _ 10 (by decide) (by decide) (by decide)]
    exact bound
  · exact sumSmall
  · exact limitSmall

#print axioms hit_follows_full
#print axioms zero_safe
end SDscan.Split.InlineIdent.Helper
