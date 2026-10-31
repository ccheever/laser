import SDscan.Split.Line.ContextForms
import SDscan.Split.Line.ContextHeap

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve bytes, ghosts and safety using the real unchanged instruction semantics.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def dataFree : Instr → Bool
  | .memory .. | .pair .. | .literal .. => false
  | _ => true

theorem data_free_effects (instruction : Instr) (free : dataFree instruction = true) (state : Arm64.State) :
    Lower.accesses instruction state = [] ∧ Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> simp only [dataFree] at free <;> first | exact ⟨rfl,rfl⟩ | contradiction

inductive DataShape : Instr → Prop
  | free (instruction : Instr) (checked : dataFree instruction = true) : DataShape instruction
  | memory (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) (plain : PlainMode mode) :
      DataShape (.memory load size rt rn mode)

theorem context_data_shape (instruction : Instr) (form : ContextForm instruction) : DataShape instruction := by
  cases form with
  | memory load size rt rn mode plain => exact .memory load size rt rn mode plain
  | adr page d off => exact .free _ rfl
  | scalar _ eligible _ _ =>
    apply DataShape.free
    cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;> first | rfl | contradiction
  | control _ eligible =>
    apply DataShape.free
    cases instruction <;> simp only [controlOnly] at eligible <;> first | rfl | contradiction
  | neon _ eligible =>
    apply DataShape.free
    cases instruction <;> simp only [pureNeon] at eligible <;> first | rfl | contradiction

theorem no_stores_memory (instruction : Instr) (state : Arm64.State)
    (stores : Arm64.Conformance.stores instruction state = []) : (Arm64.exec instruction state).mem = state.mem := by
  funext address
  apply Arm64.Conformance.exec_frame
  intro base bytes member
  rw [stores] at member
  contradiction

theorem no_stores_ghosts (instruction : Instr) (state : FragmentV1Machine.State)
    (stores : Arm64.Conformance.stores instruction state.machine = []) :
    (Word.exec instruction state).initialized = state.initialized := by
  funext address
  simp only [Word.exec,FragmentV1Machine.written,stores,List.any_nil,Bool.or_false]

theorem context_safe (instruction : Instr) (shape : DataShape instruction) (keys : List Nat)
    (source target : FragmentV1Machine.State) (same : Agree keys source.machine target.machine)
    (stack : source.machine.sp = target.machine.sp)
    (inputs : ∀ key ∈ (effects instruction).1, key ∈ keys)
    (regions : source.entry.regions = target.entry.regions) (ghosts : source.initialized = target.initialized)
    (safe : ∀ event ∈ Lower.accesses instruction source.machine, AccessAllowed source event) :
    ∀ event ∈ Lower.accesses instruction target.machine, AccessAllowed target event := by
  cases shape with
  | free _ checked =>
    intro event member
    rw [(data_free_effects instruction checked target.machine).1] at member
    contradiction
  | memory load size rt rn mode plain =>
    exact memory_safe source target load size rt rn mode
      (memory_addresses keys source.machine target.machine same stack load size rt rn mode inputs) regions ghosts safe

theorem context_heap (run : Run 3) (instruction : Instr) (shape : DataShape instruction)
    (keys : List Nat) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (same : Agree keys source.machine target.machine)
    (inputs : ∀ key ∈ (effects instruction).1, key ∈ keys) (reserved : ReservedInstruction instruction) :
    Heap run (Word.exec instruction source) (Word.exec instruction target) := by
  refine ⟨heap.sourceEntry,heap.targetEntry,
    (reserved source.machine).1.trans (heap.stack.trans (reserved target.machine).1.symm),?_,?_⟩
  · cases shape with
    | free _ checked =>
      rw [no_stores_ghosts instruction source (data_free_effects instruction checked source.machine).2,
        no_stores_ghosts instruction target (data_free_effects instruction checked target.machine).2]
      exact heap.ghosts
    | memory load size rt rn mode plain =>
      exact memory_ghosts source target load size rt rn mode
        (memory_addresses keys source.machine target.machine same heap.stack load size rt rn mode inputs) heap.ghosts
  · change BytesEqual (SharedByte run) (Arm64.exec instruction source.machine).mem (Arm64.exec instruction target.machine).mem
    cases shape with
    | free _ checked =>
      rw [no_stores_memory instruction source.machine (data_free_effects instruction checked source.machine).2,
        no_stores_memory instruction target.machine (data_free_effects instruction checked target.machine).2]
      exact heap.bytes
    | memory load size rt rn mode plain =>
      apply memory_bytes (SharedByte run) source.machine target.machine load size rt rn mode plain
        (memory_addresses keys source.machine target.machine same heap.stack load size rt rn mode inputs) heap.bytes
      intro storing
      subst load
      exact store_payload keys source.machine target.machine same heap.stack size rt rn mode inputs

#print axioms context_safe
#print axioms context_heap
end SDscan.Split.Line
