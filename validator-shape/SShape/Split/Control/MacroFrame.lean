import SShape.Split.Control.HeapSteps
import SShape.Split.Control.MacroPaths

/-! [inferred] Finite region checks bound actual GP writes and exclude stores
and writeback. Their interpretation preserves every unlisted GP register for
arbitrary actual machine states, including the real link register.
-- @ref LLP 0002.003#34-producers — frame macro scratch writes explicitly.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def noWriteback : Instr → Bool
  | .memory _ _ _ _ (.pre _) | .memory _ _ _ _ (.post _) => false
  | _ => true

 theorem noWriteback_sound (instruction : Instr) (checked : noWriteback instruction = true) :
    SPromote.SummarySound.NoWriteback instruction := by
  cases instruction <;> first | trivial | skip
  rename_i load size rt rn mode
  cases mode <;> first | trivial | contradiction

def stepFrame (written : List Nat) (instruction : Instr) : Bool :=
  nonStoring instruction && noWriteback instruction && match SPromote.Static.effects instruction with
    | none => false
    | some summary => summary.definitions.all (fun q => if q < 31 then written.contains q else true)

def regionFrame (written : List Nat) (code : Array Instr) : Bool := code.toList.all (stepFrame written)

 theorem frame_nonStoring (written : List Nat) (instruction : Instr) (checked : stepFrame written instruction = true) :
    nonStoring instruction = true := by
  simp only [stepFrame,Bool.and_eq_true] at checked
  exact checked.1.1

 theorem frame_register (written : List Nat) (instruction : Instr) (checked : stepFrame written instruction = true)
    (state : Arm64.State) (q : Fin 31) (outside : q.val ∉ written) :
    (Arm64.exec instruction state).x q = state.x q := by
  simp only [stepFrame,Bool.and_eq_true] at checked
  cases effect : SPromote.Static.effects instruction with
  | none => simp [effect] at checked
  | some summary =>
    rw [effect] at checked
    apply SPromote.SummarySound.register_frame instruction summary effect
      (noWriteback_sound instruction checked.1.2) state q
    intro member
    have allowed := List.all_eq_true.mp checked.2 q.val member
    have found : written.contains q.val = true := by simpa only [q.isLt,↓reduceIte] using allowed
    exact outside (List.contains_iff_mem.mp found)

 theorem execute_frame_register (written : List Nat) (code : List Instr)
    (checked : ∀ instruction ∈ code, stepFrame written instruction = true)
    (state : FragmentV1Machine.State) (q : Fin 31) (outside : q.val ∉ written) :
    (Word.execute code state).machine.x q = state.machine.x q := by
  induction code generalizing state with
  | nil => rfl
  | cons instruction rest ih =>
    exact (ih (fun candidate member => checked candidate (List.mem_cons_of_mem instruction member)) (Word.exec instruction state)).trans
      (frame_register written instruction (checked instruction (List.mem_cons_self ..)) state.machine q outside)

 theorem array_frame (written : List Nat) (code : Array Instr) (checked : regionFrame written code = true)
    (index : Nat) (bound : index < code.size) : stepFrame written (codeAt code index) = true := by
  have actual : codeAt code index = code[index] := by simp only [codeAt,Array.getElem?_eq_getElem bound,Option.getD_some]
  rw [actual]
  exact List.all_eq_true.mp checked _ (by simpa using Array.getElem_mem bound)

 theorem path_frames (written : List Nat) (code : Array Instr) (checked : regionFrame written code = true)
    (indices : List Nat) (bounds : ∀ index ∈ indices, index < code.size) :
    ∀ instruction ∈ indices.map (codeAt code), stepFrame written instruction = true := by
  intro instruction member
  obtain ⟨index,inside,rfl⟩ := List.mem_map.mp member
  exact array_frame written code checked index (bounds index inside)

 theorem region_frames (written : List Nat) (code : Array Instr) (checked : regionFrame written code = true) :
    ∀ instruction ∈ code.toList, stepFrame written instruction = true := List.all_eq_true.mp checked

end SShape.Split.Control
