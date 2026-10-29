import SShape.Split.Memory.Precedent
import SShape.Split.Memory.Trace
import SShape.Split.Memory.Bytes

/-! [inferred] The tuned prefix supplies real memory footprints. Its symbolic
address equality is interpreted before transferring the retained-byte domain.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify reads of the actual source memory without a shape row assumption.
-/
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure SourceFront (run : SShape.Run) (head : List Instr) (word : Instr) where
  old : STune.Run
  input : old.a = run.a
  entry : old.target = Reference.state run.a run.target
  before : List Instr
  after : List Instr
  cursor : STune.Split.Memory.Cursor old (STune.Split.Memory.Trace.stateAt old before)
    (Word.execute head old.target)
  split : old.instructions = before++STune.Certificate.source (cursor.block.start+cursor.offset)::after
  selected : STune.Certificate.selected (cursor.block.start+cursor.offset) = some word

theorem source_front (run : SShape.Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) : Nonempty (SourceFront run head word) := by
  obtain ⟨old,input,entry,trace⟩ := precedent run
  obtain ⟨before,current,after,all,projected,kept,target⟩ :=
    Precedent.projected_prefix old.instructions (STune.Reference.state old.a old.target) head word tail (trace.trans split)
  obtain ⟨cursor⟩ := Precedent.cursor_prefix old before (current::after) all (by simp)
  rw [projected] at cursor
  have actual := STune.Split.Memory.Trace.instruction old before current after all _ cursor.bounds.2.2 cursor.machine.sourcePC
  have coordinate := STune.Split.Memory.Trace.index old before _ cursor.bounds.2.2 cursor.machine.sourcePC
  change STune.sourceIndex (Word.execute before (STune.Reference.state old.a old.target)) = _ at coordinate
  rw [coordinate] at kept target
  have selected : STune.Certificate.selected (cursor.block.start+cursor.offset) = some word := by
    simp only [STune.Certificate.selected,kept,↓reduceIte,target]
  rw [actual] at all
  exact ⟨⟨old,input,entry,before,after,cursor,all,selected⟩⟩

namespace SourceFront
open STune.Split.Memory

theorem memory_source (index : Nat) (bound : index < 6027)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (selected : STune.Certificate.selected index = some (.memory load size rt rn mode)) :
    ∃ oldRt oldRn offset, STune.Certificate.source index = .memory load size oldRt oldRn (.offset offset) := by
  have checked := STune.Split.Memory.MetadataSound.access index bound
  unfold STune.Checker.accessShape at checked
  rw [selected] at checked
  cases source : STune.Certificate.source index <;> rw [source] at checked
  all_goals first | (change false = true at checked; contradiction) | skip
  case memory oldLoad oldSize oldRt oldRn oldMode =>
    cases oldMode with
    | offset offset =>
      change (decide (oldLoad = load ∧ oldSize = size) && _) = true at checked
      have facts := checked
      simp only [Bool.and_eq_true,decide_eq_true_eq] at facts
      have same := facts.1
      obtain ⟨rfl,rfl⟩ := same
      exact ⟨oldRt,oldRn,offset,rfl⟩
    | pre offset | post offset | reg register extend amount =>
      change false = true at checked
      contradiction

theorem ordinary (run : SShape.Run) (head : List Instr) (word : Instr)
    (front : SourceFront run head word) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (shape : word = .memory load size rt rn mode) (notLink : rt.toNat ≠ 30) :
    ∀ i, i < size.bytes → SShape.Split.Memory.Bytes.Domain run.a
      ((Arm64.address (Trace.stateAt run head).machine rn mode).1+BitVec.ofNat 64 i) := by
  have bound := front.cursor.bounds.2.2
  have selected := front.selected.trans (congrArg some shape)
  obtain ⟨oldRt,oldRn,offset,source⟩ := memory_source _ bound load size rt rn mode selected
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
  have domain := Footprints.ordinary front.old front.before _ front.after front.split _ bound front.cursor.machine.sourcePC
    load size oldRt oldRn offset source oldForm front.cursor.machine.sourceBase oldNotLink
  rw [address] at domain
  rw [front.input,front.entry] at domain
  exact domain

end SourceFront
end SShape.Split.Memory
