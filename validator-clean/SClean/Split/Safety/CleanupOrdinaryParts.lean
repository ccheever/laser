import SClean.Split.Safety.CleanupRowResult

/-!
[inferred] Expose ordinary checker outputs and its actual source memory
schedule before composing the complete local row result.
-- @ref LLP 0002.003#34-producers — use typed ordinary cases in the safety induction.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem paired_ordinary_parts (instruction : Arm64.Instr) (next : Option Arm64.Instr) (values result : Symbolic.Pair)
    (checked : Symbolic.pairedOrdinary instruction next values = some result) :
    ∃ left right, Symbolic.ordinary instruction values.source = some left ∧ Symbolic.optional next values.target = some right ∧ result = ⟨left,right⟩ := by
  unfold Symbolic.pairedOrdinary at checked
  cases leftFound : Symbolic.ordinary instruction values.source with
  | none => simp only [leftFound,Bind.bind,Option.bind] at checked; contradiction
  | some left =>
    cases rightFound : Symbolic.optional next values.target with
    | none => simp only [leftFound,rightFound,Bind.bind,Option.bind] at checked; contradiction
    | some right =>
      simp only [leftFound,rightFound,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
      exact ⟨left,right,rfl,rfl,checked.symm⟩

theorem pure_no_writes (instruction : Arm64.Instr) (eligible : SPromote.PureSound.supported instruction = true) :
    SafetyShape.writes instruction = false := by cases instruction <;> first | rfl | contradiction

theorem cleanup_ordinary_memory (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (bound : index < 8985) (kind : OrdinaryKind (Position.source index)) :
    MachineMemory.EqualOn (MachineMemory.Visible run.a) (Word.exec (Position.source index) source) (execOptional (targetOption index) target) ∧
      (∀ address, MachineMemory.Ordinary run.a address →
        (Word.exec (Position.source index) source).initialized address = (execOptional (targetOption index) target).initialized address) := by
  cases kind with
  | pure eligible => exact cleanup_no_stores_memory run index source target heap bound (pure_no_writes _ eligible)
  | word load destination slot actual =>
    cases load with
    | true => exact cleanup_no_stores_memory run index source target heap bound (by rw [actual]; rfl)
    | false => exact cleanup_private_store_memory run index source target heap bound destination slot actual

theorem ordinary_saved_slot (load : Bool) (offset : Addr) (values next : Nat → Term)
    (checked : Symbolic.ordinary (.memory load .x 30 6 (.offset offset)) values = some next) :
    ∃ slot : Fin 3238, offset = BitVec.ofNat 64 (8*slot.val) := by
  cases ordinary_kind _ values next checked with
  | pure eligible => contradiction
  | word otherLoad destination slot actual =>
    refine ⟨slot,?_⟩
    exact congrArg (fun instruction => match instruction with | .memory _ _ _ _ (.offset value) => value | _ => 0) actual

theorem optional_ordinary_origins (origin : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (target : FragmentV1Machine.State) (instruction : Option Arm64.Instr) (values next : Nat → Term)
    (frameBase : target.machine.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (domain : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : LinksSound.Holds origin frame facts target.machine)
    (ordinary : ∀ candidate ∈ instruction.toList, Links.ordinary candidate = true)
    (checked : Symbolic.optional instruction values = some next) :
    LinksSound.Holds origin frame facts (execOptional instruction target).machine := by
  cases instruction with
  | none => exact holds
  | some candidate =>
    exact cleanup_ordinary_origin_frame origin frame facts target.machine candidate (ordinary_kind candidate values next checked)
      (ordinary candidate (by simp)) frameBase nowrap domain holds

end SClean.Split.Safety
