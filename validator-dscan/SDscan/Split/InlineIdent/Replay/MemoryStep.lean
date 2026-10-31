import SDscan.Split.InlineIdent.Replay.LoadFootprint
import SDscan.Split.InlineIdent.Replay.MemoryValues
import SDscan.Split.InlineIdent.Replay.NonstoringMemory
import SDscan.Split.InlineIdent.Replay.Fetch
import SDscan.Split.InlineIdent.Replay.Scope

/-! [inferred] One actual ordinary scalar memory instruction preserves the replay relation and is safely fetched.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — all access, value and ghost claims refer to this same source prefix and target step.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure MemoryStepResult (old : SShape.Run) (number next : Nat) (instruction : Instr)
    (source target : FragmentV1Machine.State) : Prop where
  decoded : Arm64.decode (target.machine.mem.readLE target.machine.pc 4) = some instruction
  inCode : CodePC (after 1).words (after 1).codeBitmap target.entry.input.imageBase target.machine.pc
  safe : ∀ event ∈ Lower.accesses instruction target.machine, AccessAllowed target event
  runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) (Word.exec instruction target)
  live : ReplayLive (replayRow next).live (Word.exec instruction source).machine (Word.exec instruction target).machine
  memory : ReplayMemory old.a (replayRow next).live (Word.exec instruction source) (Word.exec instruction target)
  pc : (Word.exec instruction source).machine.pc = (Word.exec instruction target).machine.pc

theorem replay_memory_step (old : SShape.Run) (head tail : List Instr)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (split : old.shaped = head++.memory load size (Recipe.reg rt) (Recipe.reg rn) mode::tail)
    (number next : Nat) (numberBound : number < 4669) (facts : ReplayFacts number) (edge : next ∈ (replayRow number).next)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .memory load size (Recipe.reg rt) (Recipe.reg rn) mode)
    (summary : SPromote.Static.Effects) (checked : SPromote.Static.effects (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) = some summary)
    (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) = some (uses,definitions))
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*(replayRow number).index))
    (target : FragmentV1Machine.State) (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) target)
    (entryBase : target.entry.input.imageBase = old.a.imageBase)
    (regions : (Word.execute head old.target).entry.regions = target.entry.regions)
    (stack : (Word.execute head old.target).machine.sp = target.machine.sp)
    (pc : (Word.execute head old.target).machine.pc = target.machine.pc)
    (live : ReplayLive (replayRow number).live (Word.execute head old.target).machine target.machine)
    (memory : ReplayMemory old.a (replayRow number).live (Word.execute head old.target) target) :
    MemoryStepResult old number next (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) (Word.execute head old.target) target := by
  let source := Word.execute head old.target
  let instruction := Instr.memory load size (Recipe.reg rt) (Recipe.reg rn) mode
  have form := replay_source_memory_form (replayRow number).index facts.indexBound
  rw [actual] at form
  obtain ⟨scalar,_rtBound,_rnBound,plain⟩ := replay_memory_registers load size _ _ mode form
  have inputs := replay_static_inputs number facts instruction summary helper inlineSite actual rfl checked source.machine target.machine live
  have addresses := SShape.Split.Control.address_agree summary.uses source.machine target.machine inputs stack (Recipe.reg rn) mode plain
    (fun key member => SShape.Split.Control.memory_effect_address load size _ _ mode summary checked key member)
  have safe := SShape.Split.Safety.proof old
  rw [split,Word.safe_append] at safe
  have sourceAllowed : AccessAllowed source ⟨load,(Arm64.address source.machine (Recipe.reg rn) mode).1,size.bytes⟩ :=
    safe.2.1 _ (by simp only [Lower.accesses,List.mem_singleton]; rfl)
  have loaded : load = true → source.machine.mem.readLE (Arm64.address source.machine (Recipe.reg rn) mode).1 size.bytes =
      target.machine.mem.readLE (Arm64.address target.machine (Recipe.reg rn) mode).1 size.bytes := by
    intro isLoad
    subst load
    rw [←addresses]
    exact replay_read_value old.a (replayRow number).live source target memory _ _
      (replay_load_footprint old head tail size _ _ mode split number facts helper inlineSite actual sourcePC uses definitions raw)
  have targetSafe : ∀ event ∈ Lower.accesses instruction target.machine, AccessAllowed target event := by
    intro event member
    simp only [instruction,Lower.accesses,List.mem_singleton] at member
    subst event
    rw [←addresses]
    cases load with
    | true =>
      exact replay_read_permission old.a (replayRow number).live source target memory _ _
        (replay_load_footprint old head tail size _ _ mode split number facts helper inlineSite actual sourcePC uses definitions raw) regions sourceAllowed
    | false => exact replay_access_transfer source target _ regions (by intros; contradiction) sourceAllowed
  have nextMemory : ReplayMemory old.a (replayRow next).live (Word.exec instruction source) (Word.exec instruction target) := by
    cases load with
    | true =>
      exact replay_memory_nonstoring old.a (replayRow number).live (replayRow next).live source target [instruction] [instruction] memory
        (by intro other member; have same := List.mem_singleton.mp member; subst other; rfl)
        (by intro other member; have same := List.mem_singleton.mp member; subst other; rfl)
        (replay_load_home_carry number next facts edge size rt rn mode helper inlineSite actual uses definitions raw)
    | false =>
      have value := inputs.1 rt (SShape.Split.Control.memory_effect_payload size rt rn mode summary checked)
      exact replay_store_memory old.a (replayRow number).live (replayRow next).live source target size rt rn mode plain scalar addresses value memory
        (replay_store_home_coverage number next facts edge size rt rn mode helper inlineSite actual uses definitions raw old.a source
          (origin_prefix_base old head _ split))
  have scope := replay_regular_scope number numberBound helper inlineSite
  have targetPC : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*(replayRow number).index) := by
    rw [←pc,sourcePC,entryBase]
  have fetched := replay_regular_fetch (replayRow number).index facts.indexBound scope.1 scope.2 target runtime targetPC
  refine ⟨?_,fetched.2,targetSafe,runtime.after instruction targetSafe,?_,nextMemory,?_⟩
  · rw [actual] at fetched
    exact fetched.1
  · exact replay_memory_live number next facts edge load size rt rn mode helper inlineSite actual uses definitions raw plain scalar source target live loaded
  · exact replay_pc_agree instruction summary checked source.machine target.machine inputs stack pc

#print axioms replay_memory_step
end SDscan.Split.InlineIdent
