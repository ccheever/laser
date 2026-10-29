import SShape.Split.Memory.NewlineReads

/-! [inferred] The shortened newline region preserves the actual cursor,
branch guard, complete retained memory and saved-link framing on all three
paths: exhausted, newline, and one more non-newline byte.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect the guarded 15-to-8-word loop to the actual memory induction.
-/
namespace SShape.Split.Memory.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroData
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem frames (k : Nat) (bound : k < 3) :
    (old k).all (RegionFrame.check clobbers) = true ∧ (new k).all (RegionFrame.check clobbers) = true := by
  match k with
  | 0 => decide +kernel
  | 1 => decide +kernel
  | 2 => decide +kernel
  | rest+3 => omega

theorem exit_fields (k : Nat) (bound : k < 3) :
    exit k < 4419 ∧ exit k ∈ (Demand.row 76).next ∧ 32 ∉ (Demand.row (exit k)).live ∧
    (Demand.row (exit k)).live.all (fun q => decide (q = 13 ∨ q ∉ clobbers)) = true := by
  match k with
  | 0 => decide +kernel
  | 1 => decide +kernel
  | 2 => decide +kernel
  | rest+3 => omega

theorem emissions (k : Nat) (bound : k < 3) : (indices data k).flatMap Certificate.emitted = new k := by
  have pin := pinned
  simp only [Newline.pin,Bool.and_eq_true,decide_eq_true_eq] at pin
  have facts := List.all_eq_true.mp pin.2 k (List.mem_range.mpr bound)
  simp only [Bool.and_eq_true,decide_eq_true_eq] at facts
  exact facts.1.2

theorem target_reserved (k : Nat) (bound : k < 3) (word : Instr) (member : word ∈ new k) : ReservedInstruction word := by
  rw [←emissions k bound] at member
  obtain ⟨i,present,member⟩ := List.mem_flatMap.mp member
  have inside := (path_bounds k bound).2 i present
  exact Machine.emitted_reserved i (by omega) word member

theorem step (run : Run) (head tail : List Instr) (target : FragmentV1Machine.State)
    (pair : Machine run 76 (Trace.stateAt run head) target) (k : Nat) (bound : k < 3)
    (condition : Condition k (Trace.stateAt run head).machine)
    (split : run.instructions = head++old k++tail) :
    Machine run (exit k) (Word.execute (old k) (Trace.stateAt run head)) (Word.execute (new k) target) := by
  have entry : (Trace.stateAt run head).entry.input.imageBase = run.a.imageBase := congrArg EntryInput.imageBase (Trace.entry run head)
  obtain ⟨atPC,sourcePC⟩ := source_control k bound (Trace.stateAt run head) run.a.imageBase pair.sourcePC condition
  have located := located_path k bound run.a.imageBase (Trace.stateAt run head) entry atPC
  have domain : guard (Trace.stateAt run head).machine = true → Bytes.Domain run.a (byteAddress (Trace.stateAt run head).machine) := by
    intro guarded
    have nonzero : k ≠ 0 := by
      intro zero
      subst k
      change guard (Trace.stateAt run head).machine = false at condition
      rw [condition] at guarded
      contradiction
    exact source_byte_domain run head tail k bound nonzero split
  have transferred := condition_transfer run _ target pair k bound condition domain
  have targetStart := pair.targetPC
  rw [show Certificate.point 76 = 76 by decide +kernel] at targetStart
  have targetPC := target_control k bound target run.a.imageBase targetStart transferred
  have checked := frames k bound
  have sourceFrame := RegionFrame.memory clobbers (old k) checked.1 (Trace.stateAt run head)
  have targetFrame := RegionFrame.memory clobbers (new k) checked.2 target
  have bytes := SPromote.MemoryFrame.pair_frame (Bytes.Domain run.a) _ target _ _ pair.bytes
    (fun address _ => sourceFrame address) (fun address _ => targetFrame address)
  have links := Links.frame run _ target _ _ pair.links
    (RegionFrame.registers clobbers (old k) checked.1 (Trace.stateAt run head) 30 (by decide))
    (RegionFrame.registers clobbers (new k) checked.2 target 30 (by decide))
    (fun offset _ byte _ => sourceFrame (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte))
    (fun offset _ byte _ => (targetFrame (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)).1)
  have fields := exit_fields k bound
  have cursor := cursor_equal k bound _ target (pair.shared.1 13 (by decide +kernel))
  have shared : Shared (exit k) (Word.execute (old k) (Trace.stateAt run head)).machine (Word.execute (new k) target).machine := by
    constructor
    · intro q member
      have choices := of_decide_eq_true (List.all_eq_true.mp fields.2.2.2 q.val member)
      rcases choices with hit | untouched
      · have same : q = 13 := Fin.ext hit
        rw [same]
        exact cursor
      · rw [RegionFrame.registers clobbers (old k) checked.1 (Trace.stateAt run head) q untouched,
          RegionFrame.registers clobbers (new k) checked.2 target q untouched]
        exact pair.shared.1 q (Demand.carry 76 (by decide) (exit k) fields.2.1 q.val member (by
          rw [show (Demand.row 76).defs = clobbers by decide +kernel]
          exact untouched))
    · intro member
      exact False.elim (fields.2.2.1 member)
  have sourceReserved := SClean.ReservedPath.execute (old k) (Trace.stateAt run head) (fun word member =>
    STune.tuned_placement.2.2.2.2.2.2.2.2.2.2.1 word (Word.located_member STune.tunedImage (old k) _ located word member))
  have targetReserved := SClean.ReservedPath.execute (new k) target (target_reserved k bound)
  exact ⟨sourcePC,targetPC,sourceReserved.2.1.trans pair.sourceBase,targetReserved.2.1.trans pair.targetBase,
    sourceReserved.1.trans (pair.stack.trans targetReserved.1.symm),bytes,links,shared⟩

end SShape.Split.Memory.Newline
