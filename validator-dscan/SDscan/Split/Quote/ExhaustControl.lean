import SDscan.Split.Quote.Advance
import SDscan.Split.Quote.BranchFetch
import SDscan.Split.Quote.Hit

/-! [inferred] Exhausted paths stop before any scalar byte load. The hit
cursor may exceed the logical limit; its last comparison branches to 3719.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — interpret both physical exhaustion paths.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def hitGuard : List Arm64.Instr := vectorPath [4412,4413,4414,4415,4416]

theorem scalar_guard_exhausted (s : Arm64.State) (done : s.x 9 ≤ s.x 11) :
    execList (scalarPath [3669,3670]) s =
      {s with flags := quoteFlags (s.x 11) (s.x 9),pc := s.pc+200} := by
  have ge : (s.x 9).ule (s.x 11) = true := by
    simpa only [BitVec.ule_eq_decide,decide_eq_true_eq,BitVec.le_def] using done
  simp +instances [scalarPath,scalar,regions,execList,exec_sub,stackOperand,condition2,ge,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,BitVec.add_assoc]

theorem hit_guard_value (s : Arm64.State) :
    (execList hitGuard s).x 11 = s.x 11+((s.x 0).reverse.clz >>> 2) ∧
    (execList hitGuard s).x 0 = (s.x 0).reverse.clz ∧
    (∀ r : Fin 31, r.val ≠ 0 → r.val ≠ 11 → (execList hitGuard s).x r = s.x r) := by
  refine ⟨?_,?_,?_⟩
  · simp +instances [hitGuard,vectorPath,vector,regions,execList,
      exec_sub,SShape.Split.Memory.Classifiers.exec_add,stackOperand,
      Arm64.execBit,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,show (11 : Fin 31).val = 11 from rfl]
  · rfl
  · intro r z e
    have rz : r ≠ 0 := fun h => z (congrArg Fin.val h)
    simp +instances [hitGuard,vectorPath,vector,regions,execList,
      exec_sub,SShape.Split.Memory.Classifiers.exec_add,stackOperand,
      Arm64.execBit,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,Arm64.shift,z,e,rz]

theorem hit_guard_exhausted (s : Arm64.State)
    (done : s.x 9 ≤ s.x 11+((s.x 0).reverse.clz >>> 2)) :
    (execList hitGuard s).pc = s.pc-2772 := by
  have ge : (s.x 9).ule (s.x 11+((s.x 0).reverse.clz >>> 2)) = true := by
    simpa only [BitVec.ule_eq_decide,decide_eq_true_eq,BitVec.le_def] using done
  simp +instances [hitGuard,vectorPath,vector,regions,execList,
    exec_sub,SShape.Split.Memory.Classifiers.exec_add,stackOperand,condition2,ge,
    Arm64.execBit,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,BitVec.add_assoc]
  bv_omega

theorem zero_exhausted_pc (s : Arm64.State)
    (zero : (execList classify s).x 0 = 0#64)
    (done : s.x 9 ≤ s.x 11+16) :
    (execList (classify++advance++[vector 4411]) s).pc = s.pc-2716 := by
  rw [execList_append,execList_append,zero_advance _ zero,
    (classify_frame s).2.2.2.2.1 11 (by decide) (by decide),
    (classify_frame s).2.2.2.2.1 9 (by decide) (by decide),
    if_neg (by intro h; have := BitVec.lt_def.mp h; have := BitVec.le_def.mp done; omega)]
  simp only [execList_cons,execList_nil]
  change ((execList classify s).pc+16)+BitVec.ofInt 64 (-2768) = s.pc-2716
  rw [(classify_frame s).2.2.2.1]
  bv_omega

theorem nonzero_exhausted_pc (s : Arm64.State)
    (quote : s.v 1 = splat 34) (escape : s.v 2 = splat 92) (lf : s.v 3 = splat 10)
    (nonzero : (execList classify s).x 0 ≠ 0#64)
    (done : s.x 9 ≤ s.x 11+BitVec.ofNat 64 (blockBoundary (s.mem.readLE (s.x 1+s.x 11) 16))) :
    (execList (classify++[vector 4407]++hitGuard) s).pc = s.pc-2716 := by
  rw [execList_append,execList_append,execList_cons,execList_nil,nonzero_branch _ nonzero]
  rw [hit_guard_exhausted]
  · change (execList classify s).pc+20-2772 = s.pc-2716
    rw [(classify_frame s).2.2.2.1]
    bv_omega
  · change (execList classify s).x 9 ≤ (execList classify s).x 11+
      (((execList classify s).x 0).reverse.clz >>> 2)
    rw [(classify_frame s).2.2.2.2.1 9 (by decide) (by decide),
      (classify_frame s).2.2.2.2.1 11 (by decide) (by decide),
      classify_mask s quote escape lf,mask_distance_value]
    exact done

#print axioms zero_exhausted_pc
#print axioms nonzero_exhausted_pc
end SDscan.Split.Quote
