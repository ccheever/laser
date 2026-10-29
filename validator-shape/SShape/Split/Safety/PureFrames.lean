import SShape.Split.Safety.Frames

/-!
[inferred] The four whole pure replacements have no data accesses. Their
actual execution preserves memory, initialized bytes, the frame base, SP and
LR, with no assumption about the input values or path predicates.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frame the heap around each independently interpreted pure CFG.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open STune.Split.Control (readByte BytesEqual LinkWords)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def quiet (instruction : Instr) : Bool := PureCases.eligible instruction && shapeReserved instruction &&
  match SPromote.Static.effects instruction with
  | some summary => !summary.definitions.contains 30
  | none => false

theorem quiet_accesses (instruction : Instr) (checked : quiet instruction = true) (state : Arm64.State) :
    Lower.accesses instruction state = [] ∧ Conformance.stores instruction state = [] ∧
      SPromote.SummarySound.NoWriteback instruction := by
  have eligible := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).1
  cases instruction <;> simp only [PureCases.eligible] at eligible <;> first | contradiction | skip
  case branch link off => cases link <;> first | exact ⟨rfl,rfl,trivial⟩ | contradiction
  all_goals exact ⟨rfl,rfl,trivial⟩

theorem quiet_reserved (instruction : Instr) (checked : quiet instruction = true) : ReservedInstruction instruction :=
  shapeReserved_sound instruction (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).2

theorem quiet_link (instruction : Instr) (checked : quiet instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 30 = state.x 30 := by
  have shape := (Bool.and_eq_true_iff.mp checked).2
  unfold quiet at checked
  cases effect : SPromote.Static.effects instruction with
  | none => rw [effect] at shape; contradiction
  | some summary =>
    rw [effect] at shape
    dsimp only at shape
    have absent : 30 ∉ summary.definitions := by
      intro member
      rw [List.contains_iff_mem.mpr member] at shape
      contradiction
    exact SPromote.SummarySound.register_frame instruction summary effect
      (quiet_accesses instruction checked state).2.2 state 30 absent

structure PureFrame (code : List Instr) (state : FragmentV1Machine.State) : Prop where
  entry : (Word.execute code state).entry = state.entry
  stack : (Word.execute code state).machine.sp = state.machine.sp
  base : (Word.execute code state).machine.x 6 = state.machine.x 6
  memory : (Word.execute code state).machine.mem = state.machine.mem
  initialized : (Word.execute code state).initialized = state.initialized
  link : (Word.execute code state).machine.x 30 = state.machine.x 30

theorem quiet_frame (code : List Instr) (state : FragmentV1Machine.State) (checked : code.all quiet = true) :
    PureFrame code state := by
  induction code generalizing state with
  | nil => exact ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  | cons instruction rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    have first := SPromote.MemoryFrame.no_stores (fun _ => True) instruction state (quiet_accesses instruction parts.1 state.machine).2.1
    have reserved := quiet_reserved instruction parts.1 state.machine
    have later := ih (Word.exec instruction state) parts.2
    refine ⟨later.entry,later.stack.trans reserved.1,later.base.trans reserved.2.1,?_,?_,later.link.trans (quiet_link instruction parts.1 state.machine)⟩
    · exact later.memory.trans (funext (fun address => (first address trivial).1))
    · exact later.initialized.trans (funext (fun address => (first address trivial).2))

theorem quiet_safe (code : List Instr) (state : FragmentV1Machine.State) (checked : code.all quiet = true) :
    Word.Safe code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    refine ⟨?_,ih (Word.exec instruction state) parts.2⟩
    intro event member
    rw [(quiet_accesses instruction parts.1 state.machine).1] at member
    contradiction

theorem heap_quiet (run : Run) (source target : FragmentV1Machine.State) (left right : List Instr)
    (heap : Heap run source target) (leftChecked : left.all quiet = true) (rightChecked : right.all quiet = true) :
    Heap run (Word.execute left source) (Word.execute right target) := by
  have first := quiet_frame left source leftChecked
  have second := quiet_frame right target rightChecked
  apply heap_advance run source target (Word.execute left source) (Word.execute right target) heap
    first.entry second.entry first.base second.base first.stack second.stack
  · intro address member
    rw [first.memory,second.memory]
    exact heap.bytes address member
  · intro address
    rw [first.initialized,second.initialized]
    exact heap.ghosts address
  · rw [first.link,second.link]
    exact heap.link
  · apply STune.Split.Control.link_words_frame _ _ source target _ _ heap.words
    · intro offset member byte bound
      exact ⟨congrFun first.memory _,congrFun first.initialized _⟩
    · intro offset member byte bound
      exact congrFun second.memory _

end SShape.Split.Safety
