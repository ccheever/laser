import Layout.Dscan.SlicePR.Domain
import SShape.Split.Memory.SourceFront

/-! [inferred] Retain the fixed-region branch separately from the unique pool load.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — ordinary tagged reads must remain in fixed regions.
-/
namespace Layout.Dscan.SlicePR.ScalarFixed
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem pool_selected : STune.Certificate.selected (SClean.Position.point 4996) =
    some poolInstruction := by decide +kernel

abbrev tunedPool : Nat := STune.Certificate.point (SClean.Position.point 4996)

theorem pool_points : tunedPool < 4419 ∧ SShape.Certificate.point tunedPool = 2338 := by decide +kernel

open STune.Split.Memory
theorem tuned_fixed (run : STune.Run) (head : List Instr) (instruction : Instr) (tail : List Instr)
    (split : run.instructions = head++instruction::tail) (index : Nat) (bound : index < 6027)
    (pc : (Trace.stateAt run head).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index))
    (load : Bool) (size : Size) (rt rn : Reg) (offset : Addr)
    (shape : STune.Certificate.source index = .memory load size rt rn (.offset offset))
    (checked : Metadata.sourceForm (STune.Certificate.source index) = true)
    (frameBase : (Trace.stateAt run head).machine.x 6 = run.a.frames)
    (notLink : rt.toNat ≠ 30) (notPool : index ≠ SClean.Position.point 4996) :
    ∀ i, i < size.bytes → SClean.MachineMemory.Ordinary run.a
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
    change ∀ i, i < 8 → SClean.MachineMemory.Ordinary run.a ((Trace.stateAt run head).machine.x 6+offset+BitVec.ofNat 64 i)
    rw [frameBase,offsetEq]
    intro byte small
    exact (frame_domain run.a run.entry.frameNoWrap slot separate byte small).1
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
      exact notPool
    have sourceShape : instruction = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset) := by
      rw [←rtEq,←rnEq]
      exact actual
    have facts := front.provenance load size input base offset nonframe notLink scalar sourceShape notPool
    rw [rnEq]
    simp only [Arm64.address,Recipe.read_reg]
    intro byte small
    obtain ⟨region,member,nowrap,lower,upper⟩ := facts.1
    exact ⟨region,member,SClean.RegionMemory.region_range region _ _ nowrap lower upper byte small⟩

open SShape.Split.Memory
theorem shaped_source_fixed (run : SShape.Run) (head : List Instr) (word : Instr)
    (front : SourceFront run head word) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (shape : word = .memory load size rt rn mode) (notLink : rt.toNat ≠ 30) (notPool : word ≠ poolInstruction ∨
      (Trace.stateAt run head).machine.pc ≠ run.a.imageBase+BitVec.ofNat 64 (4*tunedPool)) :
    ∀ i, i < size.bytes → SClean.MachineMemory.Ordinary run.a
      ((Arm64.address (Trace.stateAt run head).machine rn mode).1+BitVec.ofNat 64 i) := by
  have bound := front.cursor.bounds.2.2
  have selected := front.selected.trans (congrArg some shape)
  obtain ⟨oldRt,oldRn,offset,source⟩ := SourceFront.memory_source _ bound load size rt rn mode selected
  obtain ⟨after,result,one,advanced,forms,stable,leftForm,rightForms,symbolic,afterEq⟩ := front.cursor.symbolic
  have oldNotLink : oldRt.toNat ≠ 30 := by
    intro equal
    have oldForm := MetadataSound.source _ forms
    rw [source] at oldForm
    obtain ⟨scalar,_,_,_,direct,indirect⟩ := MetadataSound.source_memory load size oldRt oldRn offset oldForm
    have frame : oldRn = 6 := by
      by_cases same : oldRn = 6
      · exact same
      · exact False.elim (indirect same equal)
    subst oldRn
    have oldReg : oldRt = 30 := BitVec.eq_of_toNat_eq equal
    subst oldRt
    obtain ⟨rfl,_⟩ := direct rfl
    have fixed := forms
    unfold STune.Split.Memory.Metadata.forms at fixed
    rw [source] at fixed
    change (_ && decide (STune.Certificate.selected _ = some (.memory load .x 30 6 (.offset offset)))) = true at fixed
    simp only [Bool.and_eq_true,decide_eq_true_eq] at fixed
    have fixed := fixed.2
    have same := Instr.memory.inj (Option.some.inj (fixed.symm.trans selected))
    exact notLink (congrArg BitVec.toNat same.2.2.1.symm)
  have oldForm := MetadataSound.source _ forms
  have raw := oldForm
  rw [source] at raw
  obtain ⟨scalar,_,_,oldBase,_,_⟩ := MetadataSound.source_memory load size oldRt oldRn offset raw
  have rightForm := Targets.target _ bound (by
    intro l s r n m same
    have equal := Instr.memory.inj (source.symm.trans same)
    simpa only [←equal.2.2.1] using oldNotLink) (.memory load size rt rn mode) (by simp only [selected,Option.toList_some,List.mem_singleton])
  obtain ⟨_,_,_,_,baseOrdinary,_,indexOrdinary⟩ := MetadataSound.target_memory load size rt rn mode rightForm
  obtain ⟨term,leftAddress,rightAddress,effect⟩ := SymbolicMemory.retained _ _ result load size oldRt oldRn rt rn offset mode source selected symbolic
  obtain ⟨env,base,left,right⟩ := front.cursor.meaning
  have address := MemoryStep.addresses front.old.a.frames _ env _ _ left right oldRn rn offset mode term
    oldBase baseOrdinary indexOrdinary leftAddress rightAddress
  have notPoolIndex : front.cursor.block.start+front.cursor.offset ≠ SClean.Position.point 4996 := by
    intro same
    rcases notPool with different | different
    · have special := pool_selected
      rw [←same] at special
      have equal := Option.some.inj (front.selected.symm.trans special)
      exact different equal
    · have pc := front.cursor.machine.targetPC
      rw [same,front.input,front.entry] at pc
      exact different pc
  have domain := tuned_fixed front.old front.before _ front.after front.split _ bound front.cursor.machine.sourcePC
    load size oldRt oldRn offset source oldForm front.cursor.machine.sourceBase oldNotLink notPoolIndex
  rw [address] at domain
  rw [front.input,front.entry] at domain
  exact domain

#print axioms pool_selected
#print axioms tuned_fixed
#print axioms shaped_source_fixed
end Layout.Dscan.SlicePR.ScalarFixed
