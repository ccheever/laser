import SDscan.Split.Quote.SourceSkip
import SDscan.Split.Quote.SourceRefusal
import SDscan.Split.Quote.Descriptor
import SDscan.Split.Quote.ExhaustControl

/-! [inferred] Construct the actual scalar exhaustion snippet through caller
recovery. The cursor reaches the logical end exactly; the saved LR supplies
the concrete return to word 738 before the checked continuation at 761.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — inherit exhaustion safety from the predecessor's real returning path.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_guard_words : sourceWords [3669,3670] = scalarGuard := by decide +kernel

theorem scalar_guard_located (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669)) :
    Word.Located sourceImage scalarGuard state := by
  apply atCode_located [3669,3670] scalarGuard state scalar_guard_words
  · simp +instances [AtCode,scalarGuard,scalarPath,scalar,regions,Word.exec,
      Arm64.execAdd,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
      Arm64.Width.bits,Arm64.operand,pc,BitVec.add_assoc]
  · intro i member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> decide

theorem source_exhaust_tail_located (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (done : state.machine.x 9 ≤ state.machine.x 11) (openQuote : state.machine.x 21 = 0#64)
    (saved : state.machine.mem.readLE (state.machine.x 6+0x49f0) 8 =
      state.entry.input.imageBase+BitVec.ofNat 64 (4*738)) :
    Word.Located sourceImage (scalarGuard++refusal++recovery) state := by
  let g := Word.execute scalarGuard state
  have machine : g.machine = {state.machine with
      flags := quoteFlags (state.machine.x 11) (state.machine.x 9),pc := state.machine.pc+200} := by
    rw [show g.machine = execList scalarGuard state.machine from Word.execute_machine _ _]
    exact scalar_guard_exhausted state.machine done
  have gPC : g.machine.pc = g.entry.input.imageBase+BitVec.ofNat 64 (4*3719) := by
    change g.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3719)
    rw [machine]
    change state.machine.pc+200 = _
    rw [pc]
    bv_omega
  have gOpen : g.machine.x 21 = 0#64 := by rw [machine]; exact openQuote
  let r := Word.execute refusal g
  have rPC : r.machine.pc = r.entry.input.imageBase+BitVec.ofNat 64 (4*738) := by
    change (execList refusal g.machine).pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*738)
    rw [refusal_saved_lr g.machine gOpen,machine]
    exact saved
  have status : r.machine.mem.readLE (r.machine.x 6+0x47e8) 8 = 5#64 := by
    rw [show r.machine = execList refusal g.machine from Word.execute_machine _ _]
    exact refusal_status_slot g.machine gOpen
  rw [List.append_assoc,Word.located_append]
  refine ⟨scalar_guard_located state pc,?_⟩
  exact (Word.located_append sourceImage refusal recovery g).mpr
    ⟨refusal_located g gPC gOpen,recovery_located r rPC status⟩

theorem source_exhaust_located (state : FragmentV1Machine.State) (k : Nat)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (endCursor : (state.machine.x 11).toNat+k = (state.machine.x 9).toNat)
    (ordinary : ∀ i, i < k → keepByte (state.machine.mem (sourcePointer state.machine+state.machine.x 11+BitVec.ofNat 64 i)) = true)
    (openQuote : state.machine.x 21 = 0#64)
    (saved : state.machine.mem.readLE (state.machine.x 6+0x49f0) 8 =
      state.entry.input.imageBase+BitVec.ofNat 64 (4*738)) :
    Word.Located sourceImage (ordinaryRun k++scalarGuard++refusal++recovery) state := by
  have skipped := source_skip_located state k pc (by omega) ordinary
  have frame := scalar_skip state.machine k (by omega) ordinary
  let middle := Word.execute (ordinaryRun k) state
  have machine : middle.machine = execList (ordinaryRun k) state.machine := Word.execute_machine _ _
  have entry : middle.entry = state.entry := Word.execute_entry _ _
  have middlePC : middle.machine.pc = middle.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by
    rw [entry,machine,frame.pc,pc]
  have cursor : (middle.machine.x 11).toNat = (state.machine.x 11).toNat+k := by
    rw [machine,frame.cursor]
    exact Lower.add_toNat _ _ (by have := (state.machine.x 9).isLt; omega)
  have done : middle.machine.x 9 ≤ middle.machine.x 11 := by
    rw [BitVec.le_def,cursor,machine,frame.gp 9 (by decide),endCursor]
    exact Nat.le_refl _
  have middleOpen : middle.machine.x 21 = 0#64 := by rw [machine,frame.gp 21 (by decide)]; exact openQuote
  have middleSaved : middle.machine.mem.readLE (middle.machine.x 6+0x49f0) 8 =
      middle.entry.input.imageBase+BitVec.ofNat 64 (4*738) := by
    rw [entry,machine,frame.memory,frame.gp 6 (by decide)]
    exact saved
  have tail := source_exhaust_tail_located middle middlePC done middleOpen middleSaved
  simpa only [List.append_assoc] using (Word.located_append sourceImage (ordinaryRun k)
    (scalarGuard++refusal++recovery) state).mpr ⟨skipped,tail⟩

#print axioms source_exhaust_located
end SDscan.Split.Quote
