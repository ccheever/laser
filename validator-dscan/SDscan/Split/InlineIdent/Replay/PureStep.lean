import SDscan.Split.InlineIdent.Replay.MemoryStep
import SDscan.Split.InlineIdent.Replay.PureRow

/-! [inferred] Pure original instructions preserve every ordinary replay monitor.
-- @ref LLP 0002.003#34-producers — compose the checked read demands, actual scalar outputs and fetched word.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_pure_forms (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true) :
    scalarIsCall instruction = false ∧ SShape.Split.Control.nonStoring instruction = true ∧ accessFree instruction = true := by
  cases instruction <;> simp_all only [SPromote.PureSound.supported,scalarIsCall,SShape.Split.Control.nonStoring,accessFree,Bool.false_eq_true,and_self]

theorem replay_pure_step (old : SShape.Run) (number next : Nat) (numberBound : number < 4669)
    (facts : ReplayFacts number) (edge : next ∈ (replayRow number).next)
    (instruction : Instr) (summary : SPromote.Static.Effects)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = instruction)
    (eligible : SPromote.PureSound.supported instruction = true) (checked : SPromote.Static.effects instruction = some summary)
    (source target : FragmentV1Machine.State) (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) target)
    (entryBase : target.entry.input.imageBase = old.a.imageBase)
    (sourcePC : source.machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*(replayRow number).index))
    (stack : source.machine.sp = target.machine.sp) (pc : source.machine.pc = target.machine.pc)
    (live : ReplayLive (replayRow number).live source.machine target.machine)
    (memory : ReplayMemory old.a (replayRow number).live source target) :
    MemoryStepResult old number next instruction source target := by
  have forms := replay_pure_forms instruction eligible
  have hardware : SShape.Split.Values.hardwareEffects instruction = some
      (summary.uses.filter (· < 34),summary.definitions.filter (· < 34)) := by
    rw [replay_notcall_hardware instruction forms.1]
    simp only [STune.Checker.effects,checked,Bind.bind,Option.bind_some,Pure.pure]
  have inputs := replay_static_inputs number facts instruction summary helper inlineSite actual forms.1 checked source.machine target.machine live
  have targetSafe : ∀ event ∈ Lower.accesses instruction target.machine, AccessAllowed target event := by
    intro event member
    rw [free_accesses instruction forms.2.2 target.machine] at member
    contradiction
  have scope := replay_regular_scope number numberBound helper inlineSite
  have targetPC : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*(replayRow number).index) := by
    rw [←pc,sourcePC,entryBase]
  have fetched := replay_regular_fetch (replayRow number).index facts.indexBound scope.1 scope.2 target runtime targetPC
  have nextMemory := replay_memory_nonstoring old.a (replayRow number).live (replayRow next).live source target
    [instruction] [instruction] memory (by intro other member; exact List.mem_singleton.mp member ▸ forms.2.1)
    (by intro other member; exact List.mem_singleton.mp member ▸ forms.2.1)
    (replay_nonstoring_home_carry number next facts edge instruction _ _ helper inlineSite actual hardware forms.2.1)
  refine ⟨?_,fetched.2,targetSafe,runtime.after instruction targetSafe,?_,nextMemory,?_⟩
  · rw [actual] at fetched
    exact fetched.1
  · exact replay_pure_row number next facts edge instruction summary helper inlineSite actual eligible checked source.machine target.machine live stack
  · exact replay_pc_agree instruction summary checked source.machine target.machine inputs stack pc

#print axioms replay_pure_step
end SDscan.Split.InlineIdent
