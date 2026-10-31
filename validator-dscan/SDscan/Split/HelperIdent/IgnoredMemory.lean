import SDscan.Split.HelperIdent.ScalarChecks
import SDscan.Split.HelperIdent.StatePair

/-! [inferred] The scalar helper's private stores are unobservable after its
live result is copied out. Preserve both payload and initialization outside
those explicitly named cells.
-- @ref LLP 0002.003#34-producers — justify dead private scalar homes independently of public memory.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def storesIgnored : Instr → Bool
  | .memory false .x _ rn (.offset off) => decide (rn = 6 ∧ off.toNat ∈ ignoredSlots)
  | .memory false .. | .pair false .. => false
  | _ => true

theorem scalar_stores_ignored (i : Instr) (allowed : scalarAllowed i = true) : storesIgnored i = true := by
  have checked : ((sourceCode.toList.drop 4)++atCode.toList).all storesIgnored = true := by decide +kernel
  simp only [scalarAllowed,List.any_eq_true,decide_eq_true_eq] at allowed
  obtain ⟨other,member,equal⟩ := allowed
  subst other
  exact List.all_eq_true.mp checked i member

theorem ignored_one (a : EntryInput) (i : Instr) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = a.frames) (checked : storesIgnored i = true) :
    ∀ address, Common a address →
      (Word.exec i s).machine.mem address = s.machine.mem address ∧
      (Word.exec i s).initialized address = s.initialized address := by
  apply SPromote.MemoryFrame.exec_frame
  intro address domain target bytes member j jb
  cases i <;> simp only [Arm64.Conformance.stores,List.not_mem_nil] at member <;> try contradiction
  case memory load size rt rn mode =>
    cases load with
    | true => simp [Arm64.Conformance.stores] at member
    | false =>
      cases size <;> cases mode <;> simp only [storesIgnored] at checked <;> try contradiction
      rename_i offset
      obtain ⟨rfl,slot⟩ := of_decide_eq_true checked
      have same := List.mem_singleton.mp member
      cases same
      change address ≠ s.machine.x 6+offset+BitVec.ofNat 64 j
      rw [base]
      have outside := domain.2 offset.toNat slot j jb
      simpa only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc] using outside
  case pair load width rt rt2 rn mode =>
    cases load with
    | true => simp [Arm64.Conformance.stores] at member
    | false => contradiction

theorem ignored_code (a : EntryInput) (code : List Instr) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = a.frames) (checked : code.all storesIgnored = true)
    (reserved : ∀ i ∈ code, ReservedInstruction i) :
    ∀ address, Common a address →
      (Word.execute code s).machine.mem address = s.machine.mem address ∧
      (Word.execute code s).initialized address = s.initialized address := by
  induction code generalizing s with
  | nil => intro address domain; exact ⟨rfl,rfl⟩
  | cons i rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    have first := ignored_one a i s base checked.1
    have frame := reserved i (List.mem_cons_self) s.machine
    have later := ih (Word.exec i s) (frame.2.1.trans base) checked.2 (fun other member => reserved other (List.mem_cons_of_mem _ member))
    intro address domain
    exact ⟨(later address domain).1.trans (first address domain).1,(later address domain).2.trans (first address domain).2⟩

theorem scalar_memory_frame (a : EntryInput) (code : List Instr) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = a.frames) (allowed : code.all scalarAllowed = true)
    (located : Word.Located SShape.shapedImage code s) :
    ∀ address, Common a address →
      (Word.execute code s).machine.mem address = s.machine.mem address ∧
      (Word.execute code s).initialized address = s.initialized address := by
  apply ignored_code a code s base ?_ (source_reserved code s located)
  apply List.all_eq_true.mpr
  intro i member
  exact scalar_stores_ignored i (List.all_eq_true.mp allowed i member)

#print axioms scalar_memory_frame
end SDscan.Split.HelperIdent.Contextual
