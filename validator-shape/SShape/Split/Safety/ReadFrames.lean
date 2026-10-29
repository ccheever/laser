import SShape.Split.Safety.PureFrames

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frame non-storing prefixes, including actual descriptor and byte loads.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def frameOnly (instruction : Instr) : Bool := !SClean.SafetyShape.writes instruction && shapeReserved instruction &&
  (match instruction with | .memory _ _ _ _ (.pre _) | .memory _ _ _ _ (.post _) => false | _ => true) &&
  match SPromote.Static.effects instruction with
  | some summary => !summary.definitions.contains 30
  | none => false

theorem frameOnly_parts (instruction : Instr) (checked : frameOnly instruction = true) (state : Arm64.State) :
    Conformance.stores instruction state = [] ∧ ReservedInstruction instruction ∧
      SPromote.SummarySound.NoWriteback instruction := by
  simp only [frameOnly,Bool.and_eq_true] at checked
  refine ⟨SClean.SafetyShape.no_stores instruction (by simpa only [Bool.not_eq_true'] using checked.1.1.1) state,
    shapeReserved_sound instruction checked.1.1.2,?_⟩
  cases instruction <;> first | trivial | skip
  rename_i load size rt rn mode
  cases mode <;> first | trivial | (simp at checked)

theorem frameOnly_link (instruction : Instr) (checked : frameOnly instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 30 = state.x 30 := by
  have shape := (Bool.and_eq_true_iff.mp checked).2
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
      (frameOnly_parts instruction checked state).2.2 state 30 absent

theorem frameOnly_frame (code : List Instr) (state : FragmentV1Machine.State) (checked : code.all frameOnly = true) :
    PureFrame code state := by
  induction code generalizing state with
  | nil => exact ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  | cons instruction rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    have fields := frameOnly_parts instruction parts.1 state.machine
    have first := SPromote.MemoryFrame.no_stores (fun _ => True) instruction state fields.1
    have reserved := fields.2.1 state.machine
    have later := ih (Word.exec instruction state) parts.2
    refine ⟨later.entry,later.stack.trans reserved.1,later.base.trans reserved.2.1,?_,?_,later.link.trans (frameOnly_link instruction parts.1 state.machine)⟩
    · exact later.memory.trans (funext (fun address => (first address trivial).1))
    · exact later.initialized.trans (funext (fun address => (first address trivial).2))

def changesOnly (changed : List Nat) (instruction : Instr) : Bool :=
  match SPromote.Static.effects instruction with
  | some summary => summary.definitions.all (fun q => decide (q ∈ changed ∨ q = 32))
  | none => false

theorem frameOnly_register (code : List Instr) (changed : List Nat) (state : FragmentV1Machine.State)
    (checked : code.all frameOnly = true) (effects : code.all (changesOnly changed) = true)
    (q : Fin 31) (outside : q.val ∉ changed) :
    (Word.execute code state).machine.x q = state.machine.x q := by
  induction code generalizing state with
  | nil => rfl
  | cons instruction rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    have demands := Bool.and_eq_true_iff.mp effects
    have after := ih (Word.exec instruction state) parts.2 demands.2
    change (Word.execute rest (Word.exec instruction state)).machine.x q = state.machine.x q
    rw [after]
    have fields := frameOnly_parts instruction parts.1 state.machine
    cases found : SPromote.Static.effects instruction with
    | none => simp [changesOnly,found] at demands
    | some summary =>
      have definitions := demands.1
      simp only [changesOnly,found] at definitions
      apply SPromote.SummarySound.register_frame instruction summary found fields.2.2 state.machine q
      intro member
      rcases of_decide_eq_true (List.all_eq_true.mp definitions q.val member) with changed | flag
      · exact outside changed
      · have := q.isLt; omega

theorem heap_read_frames (run : Run) (source target : FragmentV1Machine.State) (left right : List Instr)
    (heap : Heap run source target) (leftChecked : left.all frameOnly = true) (rightChecked : right.all frameOnly = true) :
    Heap run (Word.execute left source) (Word.execute right target) := by
  have first := frameOnly_frame left source leftChecked
  have second := frameOnly_frame right target rightChecked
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
