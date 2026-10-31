import SDscan.Split.Quote.SourceLocal

/-! [inferred] Locate an arbitrary scalar ordinary-byte prefix by induction
on its length. No whole computed machine trace is evaluated in the kernel.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — match each vector block with a nonempty real scalar prefix.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem source_skip_located (state : FragmentV1Machine.State) (k : Nat)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (inside : (state.machine.x 11).toNat+k ≤ (state.machine.x 9).toNat)
    (ordinary : ∀ i, i < k → keepByte (state.machine.mem (sourcePointer state.machine+state.machine.x 11+BitVec.ofNat 64 i)) = true) :
    Word.Located sourceImage (ordinaryRun k) state := by
  induction k with
  | zero => trivial
  | succ k ih =>
    have initial := ih (by omega) (fun i hi => ordinary i (by omega))
    have frame := scalar_skip state.machine k (by omega) (fun i hi => ordinary i (by omega))
    let middle := Word.execute (ordinaryRun k) state
    have machine : middle.machine = execList (ordinaryRun k) state.machine := Word.execute_machine _ _
    have middlePC : middle.machine.pc = middle.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by
      have entry : middle.entry = state.entry := Word.execute_entry _ _
      rw [entry]
      rw [machine,frame.pc,pc]
    have cursor : (middle.machine.x 11).toNat = (state.machine.x 11).toNat+k := by
      rw [machine,frame.cursor]
      exact Lower.add_toNat _ _ (by have := (state.machine.x 9).isLt; omega)
    have guard : middle.machine.x 11 < middle.machine.x 9 := by
      rw [BitVec.lt_def,cursor,machine,frame.gp 9 (by decide)]
      omega
    have byte : keepByte (middle.machine.mem (sourcePointer middle.machine+middle.machine.x 11)) = true := by
      rw [machine,frame.memory,frame.pointer,frame.cursor,←BitVec.add_assoc]
      exact ordinary k (by omega)
    rw [ordinaryRun,Word.located_append]
    exact ⟨initial,source_ordinary_located middle middlePC guard byte⟩

theorem source_hit_located (state : FragmentV1Machine.State) (k : Nat)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (inside : (state.machine.x 11).toNat+k < (state.machine.x 9).toNat)
    (ordinary : ∀ i, i < k → keepByte (state.machine.mem (sourcePointer state.machine+state.machine.x 11+BitVec.ofNat 64 i)) = true) :
    Word.Located sourceImage (ordinaryRun k++one) state := by
  have skipped := source_skip_located state k pc (by omega) ordinary
  have frame := scalar_skip state.machine k (by omega) ordinary
  let middle := Word.execute (ordinaryRun k) state
  have machine : middle.machine = execList (ordinaryRun k) state.machine := Word.execute_machine _ _
  have middlePC : middle.machine.pc = middle.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by
    have entry : middle.entry = state.entry := Word.execute_entry _ _
    rw [entry]
    rw [machine,frame.pc,pc]
  have cursor : (middle.machine.x 11).toNat = (state.machine.x 11).toNat+k := by
    rw [machine,frame.cursor]
    exact Lower.add_toNat _ _ (by have := (state.machine.x 9).isLt; omega)
  have guard : middle.machine.x 11 < middle.machine.x 9 := by
    rw [BitVec.lt_def,cursor,machine,frame.gp 9 (by decide)]
    exact inside
  exact (Word.located_append sourceImage _ _ state).mpr ⟨skipped,source_one_located middle middlePC guard⟩

theorem ordinaryRun_length (k : Nat) : (ordinaryRun k).length = 12*k := by
  induction k with
  | zero => rfl
  | succ k ih =>
    rw [ordinaryRun,List.length_append,ih]
    change 12*k+12 = 12*(k+1)
    omega

theorem source_hit_nonempty (k : Nat) : ordinaryRun k++one ≠ [] := by
  intro empty
  have length := congrArg List.length empty
  rw [List.length_append,ordinaryRun_length] at length
  change 12*k+8 = 0 at length
  omega

theorem source_hit_pc (state : FragmentV1Machine.State) (k : Nat)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (inside : (state.machine.x 11).toNat+k < (state.machine.x 9).toNat)
    (ordinary : ∀ i, i < k → keepByte (state.machine.mem (sourcePointer state.machine+state.machine.x 11+BitVec.ofNat 64 i)) = true) :
    (Word.execute (ordinaryRun k++one) state).machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3677) := by
  have frame := scalar_skip state.machine k (by omega) ordinary
  generalize middleEq : execList (ordinaryRun k) state.machine = middle at *
  have cursor : (middle.x 11).toNat = (state.machine.x 11).toNat+k := by
    rw [frame.cursor]
    exact Lower.add_toNat _ _ (by have := (state.machine.x 9).isLt; omega)
  have guard : middle.x 11 < middle.x 9 := by
    rw [BitVec.lt_def,cursor,frame.gp 9 (by decide)]
    exact inside
  rw [Word.execute_machine,execList_append,middleEq,scalar_one_eq middle guard]
  change middle.pc+32 = _
  rw [frame.pc,pc]
  bv_omega

#print axioms source_hit_located
end SDscan.Split.Quote
