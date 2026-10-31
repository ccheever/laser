import SDscan.Split.Bridge.SlicesAudit
import SDscan.Split.Bridge.IdentifierInitial
import SDscan.Split.ExampleRun

/-! [observed] Kernel falsity probes on the real empty-input traces and
checked macro coordinates/masks. Empty input does not exercise either
identifier macro or the quote macro; SLICES.md records that coverage limit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite examples are non-vacuity evidence, not universal slice proofs.
-/
namespace SDscan.Split.Bridge.SlicesChecks
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000

def publicCheck (a : EntryInput) (address : Addr) : Bool :=
  decide (¬ (a.imageBase.toNat ≤ address.toNat ∧ address.toNat < a.imageBase.toNat+24420)) ||
    (List.range 309).any (fun byte => address == a.imageBase+24108+BitVec.ofNat 64 byte)

theorem publicCheck_sound (a : EntryInput) (address : Addr) (checked : publicCheck a address = true) :
    PublicByte a address := by
  rcases Bool.or_eq_true_iff.mp checked with outside | pool
  · exact Or.inl (of_decide_eq_true outside)
  · obtain ⟨byte,member,equal⟩ := List.any_eq_true.mp pool
    exact Or.inr ⟨byte,List.mem_range.mp member,of_decide_eq_true equal⟩

def footprintCheck (a : EntryInput) (slots : List Nat) (instruction : Instr)
    (state : FragmentV1Machine.State) : Bool :=
  (Lower.accesses instruction state.machine).all (fun event => !event.load ||
    (List.range event.bytes).all (fun byte => publicCheck a (event.addr+BitVec.ofNat 64 byte))) &&
  (DirectFrameStore instruction || (Arm64.Conformance.stores instruction state.machine).all (fun event =>
    (List.range event.2).all (fun byte => slots.all (fun offset => (List.range 8).all (fun k =>
      decide (event.1+BitVec.ofNat 64 byte ≠ a.frames+BitVec.ofNat 64 (offset+k)))))))

theorem footprintCheck_sound (a : EntryInput) (slots : List Nat) (instruction : Instr)
    (state : FragmentV1Machine.State) (checked : footprintCheck a slots instruction state = true) :
    Footprint a slots instruction state := by
  obtain ⟨reads,stores⟩ := Bool.and_eq_true_iff.mp checked
  constructor
  · intro event member loaded byte bound
    have eventCheck := List.all_eq_true.mp reads event member
    rw [loaded] at eventCheck
    simp only [Bool.not_true,Bool.false_or] at eventCheck
    exact publicCheck_sound a _ (List.all_eq_true.mp eventCheck byte (List.mem_range.mpr bound))
  · intro direct address bytes member byte small offset inSlots k kBound
    rw [direct] at stores
    simp only [Bool.false_or] at stores
    have eventCheck := List.all_eq_true.mp stores (address,bytes) member
    have byteCheck := List.all_eq_true.mp eventCheck byte (List.mem_range.mpr small)
    have slotCheck := List.all_eq_true.mp byteCheck offset inSlots
    exact of_decide_eq_true (List.all_eq_true.mp slotCheck k (List.mem_range.mpr kBound))

def pathCheck (a : EntryInput) (slots : List Nat) : List Instr → FragmentV1Machine.State → Bool
  | [], _ => true
  | instruction::rest, state => footprintCheck a slots instruction state &&
      pathCheck a slots rest (Word.exec instruction state)

theorem pathCheck_sound (a : EntryInput) (slots : List Nat) (code : List Instr)
    (state : FragmentV1Machine.State) (checked : pathCheck a slots code state = true) :
    PolicyPath (Footprint a slots) code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    obtain ⟨first,later⟩ := Bool.and_eq_true_iff.mp checked
    exact ⟨footprintCheck_sound a slots instruction state first,ih _ later⟩

def slots : List Nat := Quote.MemoryPremises.protectedHomes++Line.protectedSlots

theorem slots_good : GoodSlots slots := by
  intro offset member
  rcases List.mem_append.mp member with quote | line
  · exact quote_slots offset quote
  · exact line_slots offset line

/-- [observed] P's footprint on the concrete scalar trace, at both consumer
sets simultaneously. The same instructions really complete in ExampleStage0. -/
theorem scalar_empty_policy : PolicyPath (Footprint Vacuity.input slots)
    ExampleData.instructions (Vacuity.target 0) :=
  pathCheck_sound _ _ _ _ (by decide +kernel)

/-- [observed] Actual target paths on images 2 and 3 satisfy the same policy. -/
theorem identifier_empty_policy : PolicyPath (Footprint Vacuity.input slots)
    ExampleData.instructions (Vacuity.target 2) :=
  pathCheck_sound _ _ _ _ (by decide +kernel)

theorem quote_empty_policy : PolicyPath (Footprint Vacuity.input slots)
    ExampleData.instructions (Vacuity.target 3) :=
  pathCheck_sound _ _ _ _ (by decide +kernel)

theorem identifier_empty_endpoint : ReplayEndpoint 2 Vacuity.input (Vacuity.target 2)
    ExampleData.observation (ExampleData.final 2) :=
  ⟨ExampleStage2.returned,ExampleStage2.observed,ExampleStage2.abi⟩

theorem quote_empty_endpoint : ReplayEndpoint 3 Vacuity.input (Vacuity.target 3)
    ExampleData.observation (ExampleData.final 3) :=
  ⟨ExampleStage3.returned,ExampleStage3.observed,ExampleStage3.abi⟩

/-- [observed] The actual Run 2 entry meets Quote's boundary, independently
of X1/X2 or an IdentifierBridge hypothesis. -/
theorem quote_entry_inhabited : Nonempty (Quote.Future (ExampleRun.run 2)
    (Quote.sourceInitial (ExampleRun.run 2))) ∧
    Quote.ContextBoundary (ExampleRun.run 2) 0
      (Quote.sourceInitial (ExampleRun.run 2)) (ExampleRun.run 2).target := by
  obtain ⟨source⟩ := Quote.source_path (ExampleRun.run 2)
  exact ⟨Quote.initial_future _ source,Quote.initial_context _⟩

theorem identifier_entry_inhabited : ∃ c : IdentifierContext,
    c.run = ExampleRun.run 1 ∧ IdentifierRelated c slots [] c.run.target := by
  obtain ⟨old,input,target⟩ := InlineIdent.original_run (ExampleRun.run 1)
  let c : IdentifierContext := ⟨ExampleRun.run 1,old,input,target⟩
  exact ⟨c,rfl,identifier_related_initial c slots⟩

/-- [observed] These are replay-node IDs, not physical word numbers. -/
theorem identifier_macro_coordinates :
    (InlineIdent.replayRow 4420).index = 1832 ∧
    (InlineIdent.replayRow 4421).index = 1889 ∧
    (InlineIdent.replayRow 1988).index = 3360 ∧
    (InlineIdent.replayRow 1989).index = 3446 := by decide +kernel

/-- [observed] Contextual Inline replay and Line's context-free prior mirror
have different masks. The helper join here still has demanded homes. -/
theorem identifier_join_home_masks :
    (InlineIdent.replayRow 1989).live / 2^64 = 0 ∧
    (InlineIdent.replayRow 4421).live / 2^64 ≠ 0 := by decide +kernel

def badVector : FragmentV1Machine.State :=
  { ExampleData.final 2 with machine :=
    { (ExampleData.final 2).machine with v := fun r => if r = 8 then 1 else (ExampleData.final 2).machine.v r } }

/-- [observed] A concrete returned state with a corrupted v8 still satisfies
the scalar exit mask. This would falsify E if the vector field were omitted. -/
theorem scalar_exit_mask_is_insufficient :
    InlineIdent.ReplayLive InlineIdent.replayExit (ExampleData.final 2).machine badVector.machine ∧
    ¬ ABIFrame (Vacuity.target 2).entry.machine badVector.machine := by
  constructor
  · intro key _needed
    rfl
  · intro abi
    have vector := abi.2.2.2.2 8 (by decide) (by decide)
    have different : badVector.machine.v 8 ≠ (Vacuity.target 2).entry.machine.v 8 := by decide +kernel
    exact different vector

/-- [observed] The return mask retains x30 and the three observation counts. -/
theorem exit_demands : (InlineIdent.replayExit.testBit 0 = true) ∧
    (InlineIdent.replayExit.testBit 1 = true) ∧
    (InlineIdent.replayExit.testBit 2 = true) ∧
    (InlineIdent.replayExit.testBit 30 = true) := by decide +kernel

#print axioms scalar_empty_policy
#print axioms identifier_empty_policy
#print axioms quote_empty_policy
#print axioms identifier_empty_endpoint
#print axioms quote_empty_endpoint
#print axioms quote_entry_inhabited
#print axioms identifier_entry_inhabited
#print axioms identifier_macro_coordinates
#print axioms identifier_join_home_masks
#print axioms scalar_exit_mask_is_insufficient
#print axioms exit_demands
end SDscan.Split.Bridge.SlicesChecks
