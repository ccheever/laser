import SDscan.Split.Bridge.SliceO.Common

/-! [inferred] The row libraries supply the ordinary single-instruction
simulation. This adapter dispatches only on the actual scalar instruction.
-- @ref LLP 0002.003#34-producers — reuse checked live demands and actual source-prefix memory facts.
-/
namespace SDscan.Split.Bridge.SliceO
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem nonterminal_step (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (number next : Nat) (bound : number < 4669) (facts : ReplayFacts number)
    (edge : next ∈ (replayRow number).next)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = instruction)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*(replayRow number).index))
    (target : FragmentV1Machine.State) (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) target)
    (entryBase : target.entry.input.imageBase = old.a.imageBase)
    (regions : (Word.execute head old.target).entry.regions = target.entry.regions)
    (stack : (Word.execute head old.target).machine.sp = target.machine.sp)
    (pc : (Word.execute head old.target).machine.pc = target.machine.pc)
    (live : ReplayLive (replayRow number).live (Word.execute head old.target).machine target.machine)
    (memory : ReplayMemory old.a (replayRow number).live (Word.execute head old.target) target) :
    MemoryStepResult old number next instruction (Word.execute head old.target) target := by
  have form := hardware_form (replayRow number).index facts.indexBound
  rw [actual] at form
  obtain ⟨summary,uses,definitions,checked,raw⟩ := source_effects instruction form
  by_cases pure : SPromote.PureSound.supported instruction = true
  · exact replay_pure_step old number next bound facts edge instruction summary helper inlineSite actual pure checked
      _ target runtime entryBase sourcePC stack pc live memory
  have freeStep (nonstoring : SShape.Split.Control.nonStoring instruction = true)
      (free : accessFree instruction = true)
      (nextLive : ReplayLive (replayRow next).live (Word.exec instruction (Word.execute head old.target)).machine
        (Word.exec instruction target).machine)
      (nextPC : (Word.exec instruction (Word.execute head old.target)).machine.pc = (Word.exec instruction target).machine.pc) :
      MemoryStepResult old number next instruction (Word.execute head old.target) target :=
    replay_free_step old number next bound facts edge instruction helper inlineSite actual uses definitions raw nonstoring free
      _ target runtime entryBase sourcePC pc memory nextLive nextPC
  have controlStep (eligible : SClean.RegisterControl.supported instruction = true) :
      MemoryStepResult old number next instruction (Word.execute head old.target) target := by
    have notcall : scalarIsCall instruction = false := by
      cases instruction <;> simp_all only [SClean.RegisterControl.supported,scalarIsCall,Bool.false_eq_true]
      rename_i link offset
      cases link
      · rfl
      · contradiction
    apply freeStep
    · cases instruction <;> simp_all [SClean.RegisterControl.supported,SShape.Split.Control.nonStoring]
    · cases instruction <;> simp_all [SClean.RegisterControl.supported,accessFree]
    · exact replay_control_live number next facts edge instruction uses definitions helper inlineSite actual raw form eligible
        _ target.machine live
    · exact replay_pc_agree instruction summary checked _ target.machine
        (replay_static_inputs number facts instruction summary helper inlineSite actual notcall checked _ target.machine live) stack pc
  cases instruction with
  | memory load size rt rn mode =>
    have memoryForm := replay_source_memory_form (replayRow number).index facts.indexBound
    rw [actual] at memoryForm
    obtain ⟨_scalar,rtBound,rnBound,_plain⟩ := replay_memory_registers load size rt rn mode memoryForm
    let rt' : Fin 31 := ⟨rt.toNat,rtBound⟩
    let rn' : Fin 31 := ⟨rn.toNat,rnBound⟩
    have rtEq : Recipe.reg rt' = rt := BitVec.eq_of_toNat_eq (by simp [rt',Recipe.reg])
    have rnEq : Recipe.reg rn' = rn := BitVec.eq_of_toNat_eq (by simp [rn',Recipe.reg])
    rw [←rtEq,←rnEq] at split actual checked raw ⊢
    exact replay_memory_step old head tail load size rt' rn' mode split number next bound facts edge helper inlineSite
      actual summary checked uses definitions raw sourcePC target runtime entryBase regions stack pc live memory
  | adr page rd off =>
    apply freeStep rfl rfl
    · exact replay_adr_live number next facts edge page rd off helper inlineSite actual summary checked uses definitions raw
        _ target.machine live pc
    · exact replay_pc_agree _ summary checked _ target.machine
        (replay_static_inputs number facts _ summary helper inlineSite actual rfl checked _ target.machine live) stack pc
  | branch link off =>
    cases link with
    | false => exact controlStep rfl
    | true =>
      apply freeStep rfl rfl
      · exact replay_link_live number next facts edge off helper inlineSite actual _ target.machine live pc
      · change (Word.execute head old.target).machine.pc+off = target.machine.pc+off
        rw [pc]
  | branchCond cond off => exact controlStep rfl
  | compareBranch width nonzero rt off => exact controlStep rfl
  | testBranch nonzero rt bit off => exact controlStep rfl
  | branchReg rn returned => exact controlStep rfl
  | _ => simp_all [SPromote.PureSound.supported,originHardwareForm,scalarIsCall,SPromote.Static.effects]

end SDscan.Split.Bridge.SliceO
