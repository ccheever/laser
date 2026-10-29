import SShape.Split.Memory.MacroStep
import SShape.Split.Memory.NewlineStep
import SShape.Split.Memory.CallFacts

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — consume whole checked regions from the actual returning source trace.
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem consume (run : Run) (head remaining words : List Instr)
    (split : run.instructions = head++remaining)
    (known : Word.Located STune.tunedImage words (Trace.stateAt run head)) :
    ∃ suffix, remaining = words++suffix := by
  have located := run.located
  rw [split,Word.located_append] at located
  have returned := run.returned
  rw [split,Word.execute_append] at returned
  change (Word.execute remaining (Trace.stateAt run head)).machine.pc = run.target.machine.x 30 at returned
  apply located_prefix words remaining (Trace.stateAt run head) (run.target.machine.x 30) known located.2 returned
  intro i bound
  rw [Trace.entry run head]
  exact PC.host_outside run i (by omega)

theorem macro_at (i : Nat) (special : Demand.special i = true) (different : i ≠ 76) :
    ∃ m : MacroData.Data, m.start = i ∧ MacroData.Verified m := by
  have cases : i = 76 ∨ i = 1844 ∨ i = 3362 ∨ i = 3390 ∨ i = 3934 := by simpa [Demand.special] using special
  rcases cases with same | rfl | rfl | rfl | rfl
  · exact False.elim (different same)
  · exact ⟨MacroData.macro2,rfl,MacroData.verified2⟩
  · exact ⟨MacroData.macro0,rfl,MacroData.verified0⟩
  · exact ⟨MacroData.macro1,rfl,MacroData.verified1⟩
  · exact ⟨MacroData.macro3,rfl,MacroData.verified3⟩

structure Segment (run : Run) (head remaining : List Instr) (target : FragmentV1Machine.State) where
  words : List Instr
  positive : words ≠ []
  suffix : List Instr
  split : remaining = words++suffix
  emitted : List Instr
  projected : SShape.project words (Trace.stateAt run head) = emitted
  next : Nat
  bound : next < 4419
  outside : Demand.interior next = false
  machine : Machine run next (Word.execute words (Trace.stateAt run head)) (Word.execute emitted target)

theorem segment (run : Run) (head remaining : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (special : Demand.special i = true)
    (pair : Machine run i (Trace.stateAt run head) target) : Nonempty (Segment run head remaining target) := by
  have entry : (Trace.stateAt run head).entry.input.imageBase = run.a.imageBase := congrArg EntryInput.imageBase (Trace.entry run head)
  by_cases newline : i = 76
  · subst i
    let k := Newline.choice (Trace.stateAt run head).machine
    have covered := Newline.covered (Trace.stateAt run head).machine
    have kBound : k < 3 := covered.1
    have condition : Newline.Condition k (Trace.stateAt run head).machine := covered.2
    have control := Newline.source_control k kBound (Trace.stateAt run head) run.a.imageBase pair.sourcePC condition
    have located := Newline.located_path k kBound run.a.imageBase (Trace.stateAt run head) entry control.1
    obtain ⟨suffix,shape⟩ := consume run head remaining (Newline.old k) split located
    have all : run.instructions = head++Newline.old k++suffix := by
      rw [shape] at split
      simpa only [List.append_assoc] using split
    have result := Newline.step run head suffix target pair k kBound condition all
    have fields := Newline.exit_fields k kBound
    have positive : Newline.old k ≠ [] := by
      intro empty
      exact (Newline.path_bounds k kBound).1 (List.map_eq_nil_iff.mp empty)
    exact ⟨⟨Newline.old k,positive,suffix,shape,Newline.new k,
      Newline.projected k kBound run.a.imageBase (Trace.stateAt run head) entry control.1,
      Newline.exit k,fields.1,Demand.next_boundary 76 bound outside (Newline.exit k) fields.2.1,result⟩⟩
  · obtain ⟨m,start,verified⟩ := macro_at i special newline
    have pairM : Machine run m.start (Trace.stateAt run head) target := by rw [start]; exact pair
    obtain ⟨words,positive,located,projected,result⟩ := MacroData.step run m verified (Trace.stateAt run head) target entry pairM
    obtain ⟨suffix,shape⟩ := consume run head remaining words split located
    have fields := MacroData.interface m verified.checked
    have mBound : m.start < 4419 := by rw [start]; exact bound
    have mOutside : Demand.interior m.start = false := by rw [start]; exact outside
    exact ⟨⟨words,positive,suffix,shape,m.target,projected,m.stop,fields.bound,
      Demand.next_boundary m.start mBound mOutside m.stop fields.successor,result⟩⟩

end SShape.Split.Memory
