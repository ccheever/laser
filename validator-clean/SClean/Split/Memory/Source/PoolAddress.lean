import SClean.Split.Memory.Source.GuardPath

/-!
[inferred] The complete source guard history determines the actual pool-read
address, as well as the bounded scalar index. These facts apply to every Run.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish the real relocated read address before comparing bytes.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Recipe
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem address_instructions : ThresholdContinuation.addressCode =
    [Recipe.move 0 9,.moveWide .x64 .movz 1 1 0,mul 0 0 1,
      .adr false 1 15964,Recipe.add 0 1 0] := by decide +kernel

theorem address_segment (source : Arm64.State) :
    let target := Lower.execList ThresholdContinuation.addressCode source
    target.x 0 = target.pc+15956+target.x 9 := by
  have adr (state : Arm64.State) : Arm64.exec (.adr false 1 15964) state =
      {state.writeX 1 (state.pc+15964) with pc := state.pc+4} := rfl
  dsimp only
  rw [address_instructions]
  simp only [Lower.execList_cons,Lower.execList_nil,Recipe.move_correct,mul_correct,
    Recipe.add_correct,Lower.exec_wide,adr,Arm64.execMoveWide,Arm64.State.write,Arm64.Width.bits]
  simp [Arm64.State.writeX,Recipe.reg,BitVec.add_assoc]
  all_goals simp only [show (9 : Fin 31).val = 9 from rfl,
    show (9 : Nat) ≠ 1 by decide,↓reduceIte] at *
  all_goals bv_omega

theorem guarded_address (source : Arm64.State) (history : GuardHistory 4996 source) :
    source.x 0 = source.pc+15956+source.x 9 := by
  obtain ⟨before,_fallthrough,equal⟩ := history.2 ⟨by decide,by decide⟩
  rw [guard_address_complete] at equal
  rw [equal]
  exact address_segment (guardResult before)

theorem source_pool_address (run : Run) (head : List Arm64.Instr)
    (instruction : Arm64.Instr) (tail : List Arm64.Instr)
    (split : run.instructions = head++instruction::tail)
    (atLoad : sourceIndex (Word.execute head (ReferenceEntry.state run.a run.base run.target)) = 4996) :
    let current := Word.execute head (ReferenceEntry.state run.a run.base run.target)
    current.machine.x 0 = BitVec.ofNat 64 run.base+35940+current.machine.x 9 ∧
      (current.machine.x 9).toNat < 309 := by
  let current := Word.execute head (ReferenceEntry.state run.a run.base run.target)
  have path := run_guard_path run
  rw [split] at path
  have history := guard_path_prefix head instruction tail _ path
  rw [atLoad] at history
  have located := run.located
  rw [split,Word.located_append] at located
  obtain ⟨index,bound,_actual,pc⟩ := source_instruction current instruction located.2.1
  have indexEq := sourceIndex_of_pc current index bound pc
  have atLoad : sourceIndex current = 4996 := atLoad
  have actualIndex : index = 4996 := indexEq.symm.trans atLoad
  rw [actualIndex,Word.execute_entry] at pc
  change current.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*4996) at pc
  have address := guarded_address current.machine history
  refine ⟨?_,guard_history_bound current.machine history⟩
  rw [pc] at address
  change current.machine.x 0 = BitVec.ofNat 64 run.base+35940+current.machine.x 9
  bv_omega

#print axioms source_pool_address
end SClean.Split.Memory.Source
