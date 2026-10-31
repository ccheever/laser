import SDscan.Split.HelperIdent.ScopeShape
import SClean.Split.Memory.Cleanup.Reads

/-! [inferred] Separate the constructor check from the relocated pool's
dynamic frame exclusion. Pool bounds come from a real returning source prefix.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain access provenance rather than infer it from safety alone.
-/
namespace SDscan.Split.HelperIdent.FrameScope
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SClean
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem memory_shape (source target : Instr) (checked : sameMemoryShape source target = true) :
    (∃ load size rt rn offset, target = .memory load size rt rn (.offset offset) ∧
      (rn = 6 ∨ source = target)) ∨ (∀ s : Arm64.State, Lower.accesses target s = []) := by
  cases target <;> try exact Or.inr (fun _ => rfl)
  case memory load size rt rn mode =>
    cases mode <;> simp only [sameMemoryShape] at checked <;> try contradiction
    rename_i offset
    apply Or.inl
    refine ⟨load,size,rt,rn,offset,rfl,?_⟩
    rcases Bool.or_eq_true_iff.mp checked with frame | same
    · exact Or.inl (by simpa only [beq_iff_eq] using frame)
    · exact Or.inr (of_decide_eq_true same)
  case pair => contradiction
  case literal => contradiction

theorem no_events (frame : Addr) (instruction : Instr) (s : FragmentV1Machine.State)
    (empty : Lower.accesses instruction s.machine = []) : Primitive frame instruction s := by
  apply primitive_of_events
  rw [empty]
  simp

theorem target_pool_frame (run : SClean.Split.Run) (offset : Addr) (bound : offset.toNat < 309) :
    Classified run.a.frames ⟨true,SClean.Split.Memory.Cleanup.targetPool run.a+offset,1⟩ := by
  have separate := privateFrameRegion_disjoint run.contract
    (SPromote.ShiftedRegions.image_mem lexerS3 run.a) (by change BufferRole.constant ≠ .frames; decide)
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,SClean.DecodeFacts.word_count]
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  have numeric : (SClean.Split.Memory.Cleanup.targetPool run.a+offset).toNat = run.a.imageBase.toNat+24108+offset.toNat := by
    have add := Lower.add_toNat run.a.imageBase (24108+offset.toNat) (by omega)
    have same : run.a.imageBase+BitVec.ofNat 64 (24108+offset.toNat) =
        SClean.Split.Memory.Cleanup.targetPool run.a+offset := by
      rw [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      change run.a.imageBase+(24108#64+offset) = (run.a.imageBase+24108)+offset
      exact (BitVec.add_assoc _ _ _).symm
    rw [same] at add
    omega
  apply Or.inl
  intro byte inside
  have zero : byte = 0 := by change byte < 1 at inside; omega
  subst byte
  change run.a.frames.toNat+25904 ≤ run.a.imageBase.toNat ∨
    run.a.imageBase.toNat+run.a.imageBytes ≤ run.a.frames.toNat at separate
  rw [extent] at separate
  change ¬ (run.a.frames.toNat ≤ (SClean.Split.Memory.Cleanup.targetPool run.a+offset+0#64).toNat ∧
    (SClean.Split.Memory.Cleanup.targetPool run.a+offset+0#64).toNat < run.a.frames.toNat+25904)
  rw [BitVec.add_zero,numeric]
  omega

end SDscan.Split.HelperIdent.FrameScope
