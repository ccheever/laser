import SClean.Split.Safety.TwinLinks
import SClean.Split.Safety.TwinPosition
import SClean.Split.Safety.TwinLiveSound
import SClean.RegisterControl

/-!
[inferred] Identical source control carries the checked common data masks.
Calls create paired relative return tags; noncalls preserve the saved tags.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport source control without equating relocated links.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem twin_pool_no_stores (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (related : TwinRelated run index source other)
    (left : Arm64.Conformance.stores instruction source.machine = [])
    (right : Arm64.Conformance.stores instruction other.machine = []) :
    ∀ byte, byte < 309 →
      (Word.exec instruction source).machine.mem (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) =
        (Word.exec instruction other).machine.mem (BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) := by
  intro byte bound
  have leftEqual := (SPromote.MemoryFrame.no_stores (fun _ => True) instruction source left
    (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) trivial).1
  have rightEqual := (SPromote.MemoryFrame.no_stores (fun _ => True) instruction other right
    (BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) trivial).1
  rw [leftEqual,rightEqual]
  exact related.pool byte bound

theorem noncall_resources (instruction : Arm64.Instr) (state : Arm64.State)
    (eligible : RegisterControl.supported instruction = true) :
    (Arm64.exec instruction state).x = state.x ∧ (Arm64.exec instruction state).flags = state.flags ∧
    (Arm64.exec instruction state).sp = state.sp ∧ Arm64.Conformance.stores instruction state = [] := by
  cases instruction with
  | branch link offset => cases link <;> first | exact ⟨rfl,rfl,rfl,rfl⟩ | contradiction
  | branchCond condition offset => exact ⟨rfl,rfl,rfl,rfl⟩
  | compareBranch width nonzero register offset => exact ⟨rfl,rfl,rfl,rfl⟩
  | testBranch nonzero register bit offset => exact ⟨rfl,rfl,rfl,rfl⟩
  | branchReg register returned => exact ⟨rfl,rfl,rfl,rfl⟩
  | _ => contradiction

theorem twin_noncall_step (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (eligible : RegisterControl.supported instruction = true)
    (related : TwinRelated run index source other)
    (carry : ∀ register : Fin 31, register.val ∈ twinLive next → register.val ∈ twinLive index)
    (notPool : next ≠ 4995 ∧ next ≠ 4996) :
    TwinRelated run next (Word.exec instruction source) (Word.exec instruction other) := by
  have left := noncall_resources instruction source.machine eligible
  have right := noncall_resources instruction other.machine eligible
  refine ⟨related.sourceEntry,related.otherEntry,?_,?_,?_,?_,?_,?_,
    twin_links_no_stores run source other instruction related.links left.2.2.2 right.2.2.2,
    twin_memory_no_stores run source other instruction related.memory left.2.2.2 right.2.2.2,
    twin_pool_no_stores run index source other instruction related left.2.2.2 right.2.2.2,?_,?_⟩
  · change (Arm64.exec instruction source.machine).x 6 = run.a.frames
    rw [left.1]
    exact related.sourceBase
  · change (Arm64.exec instruction other.machine).x 6 = run.a.frames
    rw [right.1]
    exact related.otherBase
  · intro register member
    change (Arm64.exec instruction source.machine).x register = (Arm64.exec instruction other.machine).x register
    rw [left.1,right.1]
    exact related.registers register (carry register member)
  · change (Arm64.exec instruction source.machine).flags = (Arm64.exec instruction other.machine).flags
    rw [left.2.1,right.2.1]
    exact related.flags
  · change (Arm64.exec instruction source.machine).sp = (Arm64.exec instruction other.machine).sp
    rw [left.2.2.1,right.2.2.1]
    exact related.stack
  · change twinWord run ((Arm64.exec instruction source.machine).x 30) ((Arm64.exec instruction other.machine).x 30)
    rw [left.1,right.1]
    exact related.link
  · intro same
    exact False.elim (notPool.1 same)
  · intro same
    exact False.elim (notPool.2 same)

theorem call_register_frame (state : Arm64.State) (offset : Addr) (register : Fin 31) (nonlink : register ≠ 30) :
    (Arm64.exec (.branch true offset) state).x register = state.x register := by
  change (state.writeX 30 (state.pc+4)).x register = state.x register
  rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,Recipe.write_reg_other _ 30 register _ nonlink]

theorem call_link (state : Arm64.State) (offset : Addr) :
    (Arm64.exec (.branch true offset) state).x 30 = state.pc+4 := by
  change (state.writeX 30 (state.pc+4)).x 30 = _
  rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,Recipe.write_reg_same]

theorem twin_call_step (run : Run) (index next : Nat) (source other : FragmentV1Machine.State)
    (offset : Addr) (related : TwinRelated run index source other)
    (sourcePC : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (otherPC : other.machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*index))
    (carry : ∀ register : Fin 31, register.val ∈ twinLive next → register.val ∈ twinLive index)
    (notPool : next ≠ 4995 ∧ next ≠ 4996) :
    TwinRelated run next (Word.exec (.branch true offset) source) (Word.exec (.branch true offset) other) := by
  refine ⟨related.sourceEntry,related.otherEntry,?_,?_,?_,related.flags,related.stack,?_,
    twin_links_no_stores run source other (.branch true offset) related.links rfl rfl,
    twin_memory_no_stores run source other (.branch true offset) related.memory rfl rfl,
    twin_pool_no_stores run index source other (.branch true offset) related rfl rfl,?_,?_⟩
  · dsimp only [Word.exec]
    rw [call_register_frame source.machine offset 6 (by decide)]
    exact related.sourceBase
  · dsimp only [Word.exec]
    rw [call_register_frame other.machine offset 6 (by decide)]
    exact related.otherBase
  · intro register member
    have nonlink : register ≠ 30 := by
      have unequal := (twin_live_register next register).mp member |>.1
      intro equal
      exact unequal (congrArg Fin.val equal)
    dsimp only [Word.exec]
    rw [call_register_frame source.machine offset register nonlink,call_register_frame other.machine offset register nonlink]
    exact related.registers register (carry register member)
  · refine ⟨index+1,?_,?_⟩
    · dsimp only [Word.exec]
      rw [call_link]
      exact ControlExecution.source_link _ _ source.machine index sourcePC
    · dsimp only [Word.exec]
      rw [call_link]
      exact ControlExecution.source_link _ _ other.machine index otherPC
  · intro same
    exact False.elim (notPool.1 same)
  · intro same
    exact False.elim (notPool.2 same)

theorem twin_control_read (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (register : Arm64.Reg)
    (nonlink : register.toNat ≠ 30) (pool : poolTemporary index = false ∨ register.toNat ≠ 1)
    (notLoad : index ≠ 4996) : source.machine.readX register = other.machine.readX register := by
  by_cases physical : register.toNat < 31
  · let input : Fin 31 := ⟨register.toNat,physical⟩
    rw [SPromote.PrivateForm.register register physical,Recipe.read_reg,Recipe.read_reg]
    apply related.registers input
    apply (twin_live_register index input).mpr
    exact ⟨nonlink,pool.elim Or.inr Or.inl,Or.inr notLoad⟩
  · simp [Arm64.State.readX,physical]

end SClean.Split.Safety
