import STune.Split.Memory.TraceBasics
import STune.Split.Memory.MetadataSound

/-!
[inferred] Every ordinary clean access lies in the retained byte domain.
Caller provenance comes from the closed cleanup simulation; the exceptional
pool load uses its actual x9 guard and the proved pool-range adapter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify real reads before assigning shared symbolic load meanings.
-/
namespace STune.Split.Memory.Footprints
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem pool_instruction : Certificate.source (SClean.Position.point 4996) = .memory true .b 0 0 (.offset 0) := by
  decide +kernel

theorem ordinary (run : Run) (head : List Instr) (instruction : Instr) (tail : List Instr)
    (split : run.instructions = head++instruction::tail) (index : Nat) (bound : index < 6027)
    (pc : (Trace.stateAt run head).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index))
    (load : Bool) (size : Size) (rt rn : Reg) (offset : Addr)
    (shape : Certificate.source index = .memory load size rt rn (.offset offset))
    (checked : Metadata.sourceForm (Certificate.source index) = true)
    (frameBase : (Trace.stateAt run head).machine.x 6 = run.a.frames)
    (notLink : rt.toNat ≠ 30) :
    ∀ i, i < size.bytes → Bytes.Domain run.a
      ((Arm64.address (Trace.stateAt run head).machine rn (.offset offset)).1+BitVec.ofNat 64 i) := by
  rw [shape] at checked
  obtain ⟨scalar,rtPhysical,rnPhysical,baseNotLink,direct,indirect⟩ := MetadataSound.source_memory load size rt rn offset checked
  obtain ⟨front⟩ := source_front run head instruction tail split
  have actual := (Trace.instruction run head instruction tail split index bound pc).trans shape
  by_cases frame : rn = 6
  · subst rn
    obtain ⟨rfl,alignment,extent,links⟩ := direct rfl
    let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
    have scale : 8*slot.val = offset.toNat := by dsimp only [slot]; omega
    have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by rw [scale,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    have separate : 8*slot.val ∉ SClean.Links.proposal.links := by
      intro member
      rw [scale] at member
      exact notLink (links.mpr member)
    change ∀ i, i < 8 → Bytes.Domain run.a ((Trace.stateAt run head).machine.x 6+offset+BitVec.ofNat 64 i)
    rw [frameBase,offsetEq]
    exact Bytes.direct_range run slot separate
  · by_cases pool : index = SClean.Position.point 4996
    · have poolShape : Certificate.source index = .memory true .b 0 0 (.offset 0) := by
        rw [pool]
        exact pool_instruction
      have equal := shape.symm.trans poolShape
      obtain ⟨rfl,rfl,rfl,rfl,address⟩ := Instr.memory.inj equal
      have offsetEq := Address.offset.inj address
      subst offset
      have inside := front.pool_range actual ((Trace.index run head index bound pc).trans pool)
      intro byte byteBound
      have zero : byte = 0 := by change byte < 1 at byteBound; omega
      subst byte
      change Bytes.Domain run.a ((Trace.stateAt run head).machine.x 0+0+BitVec.ofNat 64 0)
      rw [show (Trace.stateAt run head).machine.x 0+0+BitVec.ofNat 64 0 = (Trace.stateAt run head).machine.x 0 by bv_omega]
      exact Bytes.pool_inside run _ inside
    · let input : Fin 31 := ⟨rt.toNat,rtPhysical⟩
      let base : Fin 31 := ⟨rn.toNat,rnPhysical⟩
      have rtEq : rt = Recipe.reg input := SPromote.PrivateForm.register rt rtPhysical
      have rnEq : rn = Recipe.reg base := SPromote.PrivateForm.register rn rnPhysical
      have nonframe : base.val ≠ 6 := by
        intro same
        apply frame
        apply BitVec.eq_of_toNat_eq
        exact same
      have notPool : STune.sourceIndex (Trace.stateAt run head) ≠ SClean.Position.point 4996 := by
        rw [Trace.index run head index bound pc]
        exact pool
      have sourceShape : instruction = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset) := by
        rw [←rtEq,←rnEq]
        exact actual
      have facts := front.provenance load size input base offset nonframe notLink scalar sourceShape notPool
      rw [rnEq]
      simp only [Arm64.address,Recipe.read_reg]
      exact Bytes.ordinary_range run _ facts.1
        (classified_outside_links run.a.frames (BitVec.ofNat 64 front.old.base) _ run.entry.frameNoWrap facts.2)

#print axioms ordinary
end STune.Split.Memory.Footprints
