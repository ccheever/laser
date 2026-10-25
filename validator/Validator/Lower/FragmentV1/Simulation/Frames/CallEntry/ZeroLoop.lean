import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.StoreRegister
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.BufferPart

/-!
[inferred] Nonparameter homes are initialized without touching supplied
parameters or any other checked slot. The loop preserves the zero scratch
value and the old caller data relation until parameter registers are loaded.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — execute the callee's nonparameter-home initialization.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

def zeroHome (fn : Function) (callee : FunctionFrame) (home : Home) : Build Unit := do
  if !parameterHome fn home then slot false 0 callee home.offset

def zeroLoop (fn : Function) (callee : FunctionFrame) (homes : List Home) : Build PUnit :=
  forIn homes PUnit.unit fun home _ => do
    zeroHome fn callee home
    pure (.yield PUnit.unit)

theorem tail_zeroLoop (fn : Function) (callee : FunctionFrame) (homes : List Home) :
    Tail (zeroLoop fn callee homes) := by
  unfold zeroLoop
  apply tail_forIn
  intro home acc
  apply tail_bind _ _ _ (fun _ => tail_pure _)
  unfold zeroHome
  split
  · exact tail_slot _ _ _ _
  · exact tail_pure _

theorem zeroLoop_cons (fn : Function) (callee : FunctionFrame) (home : Home) (homes : List Home) :
    zeroLoop fn callee (home :: homes) = (do
      zeroHome fn callee home
      zeroLoop fn callee homes) := by
  simp only [zeroLoop, List.forIn_cons, bind_assoc, pure_bind]

theorem zero_loop (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (homes : List Home) (subset : ∀ home ∈ homes, home ∈ callee.homes)
    (unique : homes.Pairwise (fun left right => left.offset ≠ right.offset))
    (start finish : Nat) (window : Window whole (zeroLoop fn callee homes) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) (zero : s.machine.x 0 = 0) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧ t.machine.x 0 = 0 ∧
      (∀ home ∈ homes, parameterHome fn home = false →
        t.machine.mem.readLE (homeAddress a callee home) 8 = 0 ∧ SlotInitialized t (homeAddress a callee home)) ∧
      (∀ previous ∈ callee.slots,
        (∀ home ∈ homes, parameterHome fn home = false → previous ≠ home.offset) →
        SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + previous))) ∧
      LiveSlotsSame image a ir s t := by
  induction homes generalizing s start with
  | nil =>
    have empty : zeroLoop fn callee [] = pure PUnit.unit := rfl
    rw [empty] at window
    have finishEq := window_pure whole PUnit.unit start finish window
    refine ⟨s, Word.Segment.refl image s, data, finishEq.symm ▸ pc, zero, ?_, ?_, ?_⟩
    · intro home impossible; cases impossible
    · intro offset slot different; exact ⟨rfl, by intros; rfl⟩
    · intro frame active layout lm function offset slot; exact ⟨rfl, by intros; rfl⟩
  | cons home homes ih =>
    rw [zeroLoop_cons] at window
    unfold zeroHome at window
    have uniqueTail := (List.pairwise_cons.mp unique).2
    have tailSubset : ∀ other ∈ homes, other ∈ callee.homes := fun other hm => subset other (by simp [hm])
    cases parameter : parameterHome fn home with
    | true =>
      simp only [parameter, Bool.not_true, Bool.false_eq_true, ite_false, pure_bind] at window
      obtain ⟨t, segment, tData, tPC, tZero, cleared, preserved, live⟩ :=
        ih s data tailSubset uniqueTail start window pc zero
      refine ⟨t, segment, tData, tPC, tZero, ?_, ?_, live⟩
      · intro other hm nonparam
        rcases List.mem_cons.mp hm with rfl | hm
        · rw [parameter] at nonparam; contradiction
        · exact cleared other hm nonparam
      · intro previous pm different
        exact preserved previous pm (fun other hm hp => different other (by simp [hm]) hp)
    | false =>
      simp only [parameter, Bool.not_false, ite_true] at window
      obtain ⟨_, middleByte, storeWindow, restWindow⟩ := window_bind whole _ _ (tail_slot _ _ _ _)
        (fun _ => tail_zeroLoop _ _ _) start finish window
      obtain ⟨u, firstSegment, uData, uPC, stored, initialized, firstSame, firstLive, registers⟩ :=
        register_store_window p candidate image static a ir s data whole labels all bytes gathered pools resolved
          callee member fresh 0 (by decide) home.offset (home_is_slot callee home (subset home (by simp)))
          start middleByte storeWindow pc
      have uZero : u.machine.x 0 = 0 := (registers 0 (by decide)).trans zero
      obtain ⟨t, restSegment, tData, tPC, tZero, cleared, preserved, restLive⟩ :=
        ih u uData tailSubset uniqueTail middleByte restWindow uPC uZero
      have headSame := preserved home.offset (home_is_slot callee home (subset home (by simp)))
        (fun other hm _ => (List.pairwise_cons.mp unique).1 other hm)
      refine ⟨t, firstSegment.trans restSegment, tData, tPC, tZero, ?_, ?_,
        liveSlotsSame_trans image a ir s u t firstLive restLive⟩
      · intro other hm nonparam
        rcases List.mem_cons.mp hm with rfl | hm
        · exact ⟨headSame.1.trans (stored.trans zero), slotSame_initialized u t _ headSame initialized⟩
        · exact cleared other hm nonparam
      · intro previous pm different
        exact slotSame_trans s u t _ (firstSame previous pm (different home (by simp) parameter))
          (preserved previous pm (fun other hm hp => different other (by simp [hm]) hp))

theorem constant_zero_window (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (start finish : Nat) (window : Window whole (constant 0 0) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧ t.machine.x 0 = 0 ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized := by
  have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
  obtain ⟨finishAt, aligned, _, instructions⟩ := Expressions.ActionSlice.code image _ start finish _
    (action_constant 0 0) slice.forget
  obtain ⟨ghostPC, related⟩ := data
  have located := Expressions.located_slice image a s start _ (compactConstant_linear _ _) instructions aligned
    related.snapshot.1 pc
  have facts := encoded_pure p candidate image static a ir s ⟨ghostPC, related⟩ _
    (Expressions.PureCode.constant 0 (Or.inl rfl) 0) located
  refine ⟨Word.execute (compactConstant 0 0) s, facts.1, facts.2.1, ?_, ?_, facts.2.2⟩
  · rw [Word.execute_machine, linear_pc _ _ (compactConstant_linear _ _), pc, finishAt,
      BitVec.ofNat_add, BitVec.add_assoc]
  · rw [Word.execute_machine, compactConstant_value]

#print axioms zero_loop
#print axioms constant_zero_window
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
