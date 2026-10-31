import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.LocalPath

/-! [inferred] Exact zero-mask and hit edges inside the frozen inline block.
-- @ref LLP 0002.003#34-producers — retain the physical loop and continuation coordinates.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem target_member (index : Nat) (lower : 1832 ≤ index) (upper : index < 1875) :
    atTarget index ∈ targetCode.toList := by
  have bound : index-1832 < targetCode.size := by change index-1832 < 43; omega
  simp only [atTarget,Array.getElem?_eq_getElem bound,Option.getD_some]
  simpa using Array.getElem_mem bound

theorem path_no_stores (indices : List Nat)
    (bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1875) :
    ∀ instruction ∈ indices.map atTarget, SShape.Split.Control.nonStoring instruction = true := by
  intro instruction member
  obtain ⟨index,inside,rfl⟩ := List.mem_map.mp member
  obtain ⟨lower,upper⟩ := bounds index inside
  exact target_no_stores _ (target_member index lower upper)

theorem path_reserved (indices : List Nat)
    (bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1875) :
    ∀ instruction ∈ indices.map atTarget, ReservedInstruction instruction := by
  intro instruction member
  obtain ⟨index,inside,rfl⟩ := List.mem_map.mp member
  obtain ⟨lower,upper⟩ := bounds index inside
  exact target_reserved _ (target_member index lower upper)

theorem path_memory (indices : List Nat) (s : FragmentV1Machine.State)
    (bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1875) :
    ∀ address, (Word.execute (indices.map atTarget) s).machine.mem address = s.machine.mem address ∧
      (Word.execute (indices.map atTarget) s).initialized address = s.initialized address :=
  SShape.Split.Control.nonStoring_frame _ s (path_no_stores indices bounds)

theorem again_follows (base : Addr) (s : Arm64.State)
    (pc : s.pc = base+7464) (zero : s.x 0 = 0) :
    Follows atTarget base [1866,1867,1868] s := by
  simp [SShape.Split.Control.machineFollows,atTarget,targetCode,
    Arm64.exec,Arm64.State.read,Arm64.Width.bits,Arm64.State.readX,pc,zero,BitVec.add_assoc]

theorem hit_follows (base : Addr) (s : Arm64.State)
    (pc : s.pc = base+7476) :
    Follows atTarget base (interval 1869 6) s := by
  simp [interval,SShape.Split.Control.machineFollows,atTarget,targetCode,pc,BitVec.add_assoc]

theorem branch_gp (s : Arm64.State) : (Arm64.exec hitBranch s).x = s.x := rfl
theorem branch_vectors (s : Arm64.State) : (Arm64.exec hitBranch s).v = s.v := rfl
theorem branch_memory (s : Arm64.State) : (Arm64.exec hitBranch s).mem = s.mem := rfl

theorem hit_gp (s : Arm64.State) (r : Fin 31) (r0 : r.val ≠ 0) (r5 : r.val ≠ 11) :
    (Lower.execList hitCode s).x r = s.x r := by
  have nr0 : r ≠ 0 := by intro h; subst r; exact r0 rfl
  have nr5 : r ≠ 11 := by intro h; subst r; exact r5 rfl
  simp [hitCode,targetCode,Arm64.execBit,Arm64.execAdd,Arm64.State.read,
    Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX,r0,r5,nr0,nr5]

theorem loop_near (keep : Nat → Bool) (cursor finish : Nat)
    (lower : cursor ≤ finish)
    (yes : ∀ i, cursor ≤ i → i < finish → keep i = true)
    (nonzero : boundaryMask (fun i => keep (cursor+i)) ≠ 0) : finish < cursor+16 := by
  by_cases near : finish < cursor+16
  · exact near
  · have zero : boundaryMask (fun i => keep (cursor+i)) = 0 := by
      apply (mask_zero_iff _).mpr
      intro i bound
      exact yes (cursor+i) (by omega) (by omega)
    exact False.elim (nonzero zero)

#print axioms path_reserved
#print axioms again_follows
end SDscan.Split.InlineIdent.Helper
