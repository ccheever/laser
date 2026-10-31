import SDscan.Split.Line.BaselineClassify

/-! [inferred] Recover the stronger actual access class through the checked
clean-to-tuned address relation. No dscan row is a premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve root-home protection through the independently proved predecessor.
-/
namespace SDscan.Split.Line.Baseline
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem selected_nonframe (index : Nat) (load : Bool) (size : Size) (oldRt oldRn : Reg) (off : Addr)
    (rt rn : Reg) (mode : Address)
    (source : STune.Certificate.source index = .memory load size oldRt oldRn (.offset off))
    (selected : STune.Certificate.selected index = some (.memory load size rt rn mode))
    (forms : STune.Split.Memory.Metadata.forms index = true) (nonframe : rn ≠ 6) : oldRn ≠ 6 := by
  intro frame
  subst oldRn
  have oldForm := STune.Split.Memory.MetadataSound.source index forms
  rw [source] at oldForm
  have direct := (STune.Split.Memory.MetadataSound.source_memory load size oldRt 6 off oldForm).2.2.2.2.1 rfl
  have width := direct.1
  subst size
  cases load <;> by_cases link : oldRt = 30#5
  all_goals simp_all [STune.Split.Memory.Metadata.forms]

theorem clean_store_classified (run : STune.Run) (head : List Instr) (instruction : Instr) (tail : List Instr)
    (split : run.instructions = head++instruction::tail) (index : Nat) (bound : index < 6027)
    (pc : (STune.Split.Memory.Trace.stateAt run head).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index))
    (size : Size) (rt rn : Reg) (offset : Addr)
    (shape : STune.Certificate.source index = .memory false size rt rn (.offset offset))
    (checked : STune.Split.Memory.Metadata.sourceForm (STune.Certificate.source index) = true)
    (nonframe : rn ≠ 6) :
    ∃ code, SPromote.AccessClass.Classified run.a.frames code SPromote.Context.proposal.taken
      ⟨false,(Arm64.address (STune.Split.Memory.Trace.stateAt run head).machine rn (.offset offset)).1,size.bytes⟩ := by
  rw [shape] at checked
  obtain ⟨scalar,rtPhysical,rnPhysical,_baseNotLink,_direct,indirect⟩ :=
    STune.Split.Memory.MetadataSound.source_memory false size rt rn offset checked
  have ordinary := indirect nonframe
  obtain ⟨front⟩ := STune.Split.Memory.source_front run head instruction tail split
  have actual := (STune.Split.Memory.Trace.instruction run head instruction tail split index bound pc).trans shape
  let input : Fin 31 := ⟨rt.toNat,rtPhysical⟩
  let base : Fin 31 := ⟨rn.toNat,rnPhysical⟩
  have rtEq : rt = Recipe.reg input := SPromote.PrivateForm.register rt rtPhysical
  have rnEq : rn = Recipe.reg base := SPromote.PrivateForm.register rn rnPhysical
  have nonframe' : base.val ≠ 6 := by
    intro same
    exact nonframe (BitVec.eq_of_toNat_eq same)
  have notPool : index ≠ SClean.Position.point 4996 := by
    intro same
    have pin := STune.Split.Memory.Footprints.pool_instruction
    rw [←same,shape] at pin
    cases pin
  have sourceShape : instruction = .memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset) := by
    rw [←rtEq,←rnEq]
    exact actual
  have noPool : STune.sourceIndex (STune.Split.Memory.Trace.stateAt run head) ≠ SClean.Position.point 4996 := by
    rw [STune.Split.Memory.Trace.index run head index bound pc]
    exact notPool
  have facts := front.provenance false size input base offset nonframe' ordinary scalar sourceShape noPool
  refine ⟨BitVec.ofNat 64 front.old.base,?_⟩
  rw [rnEq]
  simp only [Arm64.address,Recipe.read_reg]
  exact facts.2

#print axioms selected_nonframe
#print axioms clean_store_classified
end SDscan.Split.Line.Baseline
