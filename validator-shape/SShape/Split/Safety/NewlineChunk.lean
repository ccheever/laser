import SShape.Split.Safety.NewlineEvidence
import SShape.Split.Safety.NewlineValues
import SShape.Split.Safety.Chunks

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — assemble the three real guarded-loop paths into one independently safe chunk.
namespace SShape.Split.Safety.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem assemble (run : Run) (source target : FragmentV1Machine.State) (instructions : List Instr)
    (related : Related run 76 source target) (located : Word.Located STune.tunedImage instructions source)
    (safe : Word.Safe instructions source) (monitor : Monitor.Path run.a instructions source)
    (returned : (Word.execute instructions source).machine.pc = run.target.entry.machine.x 30)
    (last : Nat) (steps : List RegionStep) (newCode : List Instr)
    (lastBound : last < 4419) (boundary : Local.boundary last = true)
    (nonempty : stepCode steps ≠ []) (checked : stepsCheck steps = true)
    (positions : AtSteps run.a.imageBase steps source)
    (emitted : steps.flatMap (fun item => Certificate.emitted item.index) = newCode)
    (sound : Word.Safe (stepCode steps) source → Monitor.Path run.a (stepCode steps) source →
      Word.Safe newCode target ∧ Related run last (Word.execute (stepCode steps) source) (Word.execute newCode target)) :
    ∃ last, ∃ oldCode newCode rest : List Instr,
      last < 4419 ∧ Local.boundary last = true ∧ oldCode ≠ [] ∧ instructions = oldCode++rest ∧
      project oldCode source = newCode ∧ Word.Safe newCode target ∧
      Related run last (Word.execute oldCode source) (Word.execute newCode target) := by
  have entry : source.entry.input.imageBase = run.a.imageBase := by rw [related.heap.sourceEntry]; rfl
  have oldLocated := steps_located run.a.imageBase steps source entry checked positions
  have outside : ∀ i, i < STune.tunedImage.intentions.length →
      source.entry.input.imageBase+BitVec.ofNat 64 (4*i) ≠ run.target.entry.machine.x 30 := by
    intro i within
    rw [entry]
    exact source_outside run i within
  obtain ⟨rest,equal⟩ := located_prefix STune.tunedImage (run.target.entry.machine.x 30) (stepCode steps) instructions source
    (by rw [STune.DecodeFacts.instruction_count]; decide) outside oldLocated located returned
  rw [equal,Word.safe_append] at safe
  rw [equal,Monitor.path_append] at monitor
  have result := sound safe.1 monitor.1
  exact ⟨last,stepCode steps,newCode,rest,lastBound,boundary,nonempty,equal,
    (steps_project run.a.imageBase steps source entry checked positions).trans emitted,result.1,result.2⟩

theorem point_entry : Certificate.point 76 = 76 := by decide +kernel
theorem point_exit : Certificate.point 91 = 84 := by decide +kernel

theorem sound : ChunkSound 76 := by
  intro run source target instructions related located safe monitor returned
  have cursor : source.machine.x 13 = target.machine.x 13 := related.values.1 13 (by decide +kernel)
  have boundValue : source.machine.x 9 = target.machine.x 9 := related.values.1 9 (by decide +kernel)
  have targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*76) := by
    rw [←point_entry]
    exact related.targetPC
  by_cases inside : (source.machine.x 13).toNat < (source.machine.x 9).toNat
  · have targetInside : (target.machine.x 13).toNat < (target.machine.x 9).toNat := by rw [←cursor,←boundValue]; exact inside
    by_cases letter : byte source.machine = 10#64
    · apply assemble run source target instructions related located safe monitor returned 91 (sourceFull.take 12) newEqual
        (by decide) (by decide +kernel) (by decide +kernel) source_equal_checked
        (old_equal_positions run.a.imageBase source related.sourcePC inside) equal_emitted
      intro oldSafe oldMonitor
      have evidence := evidence_of_prefix run source oldEqual (oldEqual.drop 6) old_equal_split oldSafe oldMonitor
      have loads := loads_agree run source target related evidence
      have targetLetter : byte target.machine = 10#64 := loads.bytes.symm.trans letter
      refine ⟨target_safe run source target newEqual (newEqual.drop 4) new_equal_split new_suffix_pure.1 loads,?_,?_,?_,?_⟩
      · exact heap_read_frames run source target oldEqual newEqual related.heap old_equal_frames new_equal_frames
      · exact exit_values run source target oldEqual newEqual related old_equal_frames new_equal_frames old_equal_changes new_equal_changes
      · exact old_equal_pc run.a.imageBase source related.sourcePC inside letter
      · rw [point_exit]
        exact new_equal_pc run.a.imageBase target targetPC targetInside targetLetter
    · apply assemble run source target instructions related located safe monitor returned 76 sourceFull targetFull
        (by decide) (by decide +kernel) (by decide +kernel) source_checked
        (old_continue_positions run.a.imageBase source related.sourcePC inside letter) continue_emitted
      intro oldSafe oldMonitor
      have evidence := evidence_of_prefix run source oldContinue (oldContinue.drop 6) old_continue_split oldSafe oldMonitor
      have loads := loads_agree run source target related evidence
      have targetLetter : byte target.machine ≠ 10#64 := by intro equal; exact letter (loads.bytes.trans equal)
      refine ⟨target_safe run source target targetFull (targetFull.drop 4) new_continue_split new_suffix_pure.2 loads,?_,?_,?_,?_⟩
      · exact heap_read_frames run source target oldContinue targetFull related.heap old_continue_frames new_continue_frames
      · exact continue_values run source target oldContinue targetFull related old_continue_frames new_continue_frames
          old_continue_changes new_continue_changes (old_continue_cursor source inside letter) (new_continue_cursor target targetInside targetLetter)
      · exact old_continue_pc run.a.imageBase source related.sourcePC inside letter
      · rw [point_entry]
        exact new_continue_pc run.a.imageBase target targetPC targetInside targetLetter
  · have outside : (source.machine.x 9).toNat ≤ (source.machine.x 13).toNat := by omega
    have targetOutside : (target.machine.x 9).toNat ≤ (target.machine.x 13).toNat := by rw [←cursor,←boundValue]; exact outside
    apply assemble run source target instructions related located safe monitor returned 91 sourceExit newGuard
      (by decide) (by decide +kernel) (by decide +kernel) exit_checked
      (old_guard_positions run.a.imageBase source related.sourcePC outside) exit_emitted
    intro _oldSafe _oldMonitor
    refine ⟨quiet_safe newGuard target guard_pure.2,?_,?_,?_,?_⟩
    · exact heap_read_frames run source target oldExit newGuard related.heap old_exit_frames new_guard_frames
    · exact exit_values run source target oldExit newGuard related old_exit_frames new_guard_frames old_exit_changes new_guard_changes
    · exact old_guard_pc run.a.imageBase source related.sourcePC outside
    · rw [point_exit]
      exact new_guard_pc run.a.imageBase target targetPC targetOutside

#print axioms sound
end SShape.Split.Safety.Newline
