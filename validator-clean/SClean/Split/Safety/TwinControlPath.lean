import SClean.Split.Safety.TwinControl

/-!
[inferred] Actual control successors select identical relative coordinates
in the independently admitted source placement.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — prove actual relocation control for read provenance.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem twin_full_carry (index next : Nat) (notTemporary : poolTemporary index = false)
    (notLoad : index ≠ 4996) (register : Fin 31) (member : register.val ∈ twinLive next) :
    register.val ∈ twinLive index := by
  exact (twin_live_register index register).mpr
    ⟨((twin_live_register next register).mp member).1,Or.inr notTemporary,Or.inr notLoad⟩

def noLinkControl : Arm64.Instr → Bool
  | .branch true _ | .branchReg .. => false
  | _ => true

theorem pool_no_link_controls : (Array.range 6).all
    (fun offset => noLinkControl (Position.source (4995+offset))) = true := by decide +kernel

theorem link_control_not_temporary (index : Nat) (instruction : Arm64.Instr)
    (actual : Position.source index = instruction) (link : noLinkControl instruction = false) :
    poolTemporary index = false := by
  apply Bool.eq_false_iff.mpr
  intro temporary
  have bounds : 4995 ≤ index ∧ index ≤ 5000 := of_decide_eq_true temporary
  have checked := Array.all_eq_true.mp pool_no_link_controls (index-4995) (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range,show 4995+(index-4995) = index by omega,actual,link] at checked
  contradiction

theorem control_carry (index next : Nat) (bound : index < 8985) (instruction : Arm64.Instr)
    (actual : Position.source index = instruction) (eligible : RegisterControl.supported instruction = true)
    (edge : next ∈ twinSuccessors index instruction) :
    ∀ register : Fin 31, register.val ∈ twinLive next → register.val ∈ twinLive index := by
  have empty : ∃ effects, SPromote.Static.effects instruction = some effects ∧ effects.definitions = [] := by
    cases instruction with
    | branch link offset => cases link <;> first | exact ⟨_,rfl,rfl⟩ | contradiction
    | branchCond condition offset => exact ⟨_,rfl,rfl⟩
    | compareBranch width nonzero register offset => exact ⟨_,rfl,rfl⟩
    | testBranch nonzero register bit offset => exact ⟨_,rfl,rfl⟩
    | branchReg register returned => exact ⟨_,rfl,rfl⟩
    | _ => contradiction
  obtain ⟨effects,found,definitions⟩ := empty
  intro register member
  have carry := twin_carry index bound instruction actual effects found next edge register.val member
  rw [definitions] at carry
  exact carry.resolve_left (by simp)

theorem twin_control_pc (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (bound : index < 8985) (nextBound : next < 8985)
    (instruction : Arm64.Instr) (actual : Position.source index = instruction)
    (form : twinInstructionForm index instruction = true)
    (eligible : RegisterControl.supported instruction = true)
    (notLoad : index ≠ 4996)
    (sourcePC : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (otherPC : other.machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*index))
    (nextPC : (Word.exec instruction source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    (Word.exec instruction other).machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*next) ∧
      (next ∈ twinSuccessors index instruction ∨ instruction = .branchReg 30 true) := by
  have relative (offset : Addr) (pc : source.machine.pc+offset = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
      other.machine.pc+offset = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*next) ∧
      (BitVec.ofNat 64 (4*index)+offset).toNat/4 = next :=
    ⟨twin_relative_pc run source.machine other.machine index next offset sourcePC otherPC pc,
      source_relative_index _ source.machine index next offset nextBound sourcePC pc⟩
  have sequential (pc : source.machine.pc+4 = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
      other.machine.pc+4 = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*next) ∧ next = index+1 :=
    ⟨(relative 4 pc).1,source_sequential_index _ source.machine index next bound nextBound sourcePC pc⟩
  cases instruction with
  | branch link offset =>
    cases link with
    | true => contradiction
    | false =>
      have result := relative offset nextPC
      exact ⟨result.1,Or.inl (by simp only [twinSuccessors,List.mem_singleton]; exact result.2.symm)⟩
  | branchCond condition offset =>
    simp only [Word.exec,Arm64.exec,←related.flags] at nextPC ⊢
    split at nextPC
    · rename_i taken
      have result := relative offset nextPC
      exact ⟨by rw [if_pos taken]; exact result.1,Or.inl (by simp only [twinSuccessors,List.mem_cons,List.mem_singleton]; exact Or.inr (Or.inl result.2.symm))⟩
    · rename_i skipped
      have result := sequential nextPC
      exact ⟨by rw [if_neg skipped]; exact result.1,Or.inl (by simp only [twinSuccessors,List.mem_cons,List.mem_singleton]; exact Or.inl result.2)⟩
  | compareBranch width nonzero register offset =>
    have parts : register.toNat ≠ 30 ∧ (poolTemporary index = false ∨ register.toNat ≠ 1) := by
      simpa only [twinInstructionForm,Bool.and_eq_true,Bool.or_eq_true,Bool.not_eq_true',decide_eq_true_eq] using form
    have read := twin_control_read run index source other related register parts.1 parts.2 notLoad
    have sized : source.machine.read width register = other.machine.read width register := by
      unfold Arm64.State.read
      rw [read]
    simp only [Word.exec,Arm64.exec,←sized] at nextPC ⊢
    split at nextPC
    · rename_i taken
      have result := relative offset nextPC
      exact ⟨by rw [if_pos taken]; exact result.1,Or.inl (by simp only [twinSuccessors,List.mem_cons,List.mem_singleton]; exact Or.inr (Or.inl result.2.symm))⟩
    · rename_i skipped
      have result := sequential nextPC
      exact ⟨by rw [if_neg skipped]; exact result.1,Or.inl (by simp only [twinSuccessors,List.mem_cons,List.mem_singleton]; exact Or.inl result.2)⟩
  | testBranch nonzero register bit offset =>
    have parts : register.toNat ≠ 30 ∧ (poolTemporary index = false ∨ register.toNat ≠ 1) := by
      simpa only [twinInstructionForm,Bool.and_eq_true,Bool.or_eq_true,Bool.not_eq_true',decide_eq_true_eq] using form
    have read := twin_control_read run index source other related register parts.1 parts.2 notLoad
    simp only [Word.exec,Arm64.exec,←read] at nextPC ⊢
    split at nextPC
    · rename_i taken
      have result := relative offset nextPC
      exact ⟨by rw [if_pos taken]; exact result.1,Or.inl (by simp only [twinSuccessors,List.mem_cons,List.mem_singleton]; exact Or.inr (Or.inl result.2.symm))⟩
    · rename_i skipped
      have result := sequential nextPC
      exact ⟨by rw [if_neg skipped]; exact result.1,Or.inl (by simp only [twinSuccessors,List.mem_cons,List.mem_singleton]; exact Or.inl result.2)⟩
  | branchReg register returned =>
    have parts : register = 30 ∧ returned = true := of_decide_eq_true form
    obtain ⟨rfl,rfl⟩ := parts
    exact ⟨twin_return_pc run source other next nextBound related.link nextPC,Or.inr rfl⟩
  | _ => contradiction

end SClean.Split.Safety
