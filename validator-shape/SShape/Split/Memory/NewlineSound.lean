import SShape.Split.Memory.NewlineCases
import SShape.Split.Memory.MacroSound

/-! [inferred] The three checked newline paths are located in the actual
source image and emit precisely the guarded pieces of the frozen projection.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the guard and cursor while composing the shortened loop.
-/
namespace SShape.Split.Memory.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroData
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem path_bounds (k : Nat) (bound : k < 3) :
    indices data k ≠ [] ∧ ∀ i ∈ indices data k, 76 ≤ i ∧ i < 91 := by
  have pin := pinned
  simp only [Newline.pin,Bool.and_eq_true,decide_eq_true_eq] at pin
  have facts := List.all_eq_true.mp pin.2 k (List.mem_range.mpr bound)
  simp only [Bool.and_eq_true,decide_eq_true_eq] at facts
  exact ⟨facts.1.1,fun i member => of_decide_eq_true (List.all_eq_true.mp facts.2 i member)⟩

theorem code_actual (i : Nat) (bounds : 76 ≤ i ∧ i < 91) : MacroData.code data i = Certificate.source i := by
  have pin := pinned
  simp only [Newline.pin,Bool.and_eq_true,decide_eq_true_eq] at pin
  have checked := of_decide_eq_true (List.all_eq_true.mp pin.1.1.1.1.1 (i-76) (List.mem_range.mpr (by omega)))
  have restore : 76+(i-76) = i := by omega
  simpa only [restore] using checked

theorem located_path (k : Nat) (bound : k < 3) (base : Addr) (source : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = base) (atPC : MacroData.At data base (indices data k) source) :
    Word.Located STune.tunedImage (old k) source := by
  have bounds := (path_bounds k bound).2
  have general (path : List Nat) (source : FragmentV1Machine.State)
      (entry : source.entry.input.imageBase = base)
      (bounds : ∀ i ∈ path, 76 ≤ i ∧ i < 91) (atPC : MacroData.At data base path source) :
      Word.Located STune.tunedImage (path.map (MacroData.code data)) source := by
    induction path generalizing source with
    | nil => trivial
    | cons i rest ih =>
      have inside := bounds i (by simp)
      have indexBound : i < 4419 := by omega
      refine ⟨⟨i,?_,?_,?_⟩,ih (Word.exec (MacroData.code data i) source) entry
        (fun j member => bounds j (List.mem_cons_of_mem i member)) atPC.2⟩
      · rw [STune.DecodeFacts.instruction_count]; exact indexBound
      · rw [code_actual i inside]
        exact MacroData.source_found i indexBound
      · rw [entry]
        exact atPC.1
  exact general (indices data k) source entry bounds atPC

theorem projected (k : Nat) (bound : k < 3) (base : Addr) (source : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = base) (atPC : MacroData.At data base (indices data k) source) :
    SShape.project (old k) source = new k := by
  have bounds := (path_bounds k bound).2
  have general (path : List Nat) (source : FragmentV1Machine.State)
      (entry : source.entry.input.imageBase = base)
      (bounds : ∀ i ∈ path, 76 ≤ i ∧ i < 91) (atPC : MacroData.At data base path source) :
      SShape.project (path.map (MacroData.code data)) source = path.flatMap Certificate.emitted := by
    induction path generalizing source with
    | nil => rfl
    | cons i rest ih =>
      have inside := bounds i (by simp)
      have index := sourceIndex_of_pc source i (by omega) (by rw [entry]; exact atPC.1)
      simp only [List.map_cons,SShape.project,index,List.flatMap_cons]
      rw [ih (Word.exec (MacroData.code data i) source) entry
        (fun j member => bounds j (List.mem_cons_of_mem i member)) atPC.2]
  rw [old,MacroData.trace,general (indices data k) source entry bounds atPC]
  have pin := pinned
  simp only [Newline.pin,Bool.and_eq_true,decide_eq_true_eq] at pin
  have facts := List.all_eq_true.mp pin.2 k (List.mem_range.mpr bound)
  simp only [Bool.and_eq_true,decide_eq_true_eq] at facts
  exact facts.1.2

theorem source_control (k : Nat) (bound : k < 3) (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*76)) (condition : Condition k source.machine) :
    MacroData.At data base (indices data k) source ∧
      (Word.execute (old k) source).machine.pc = base+BitVec.ofNat 64 (4*exit k) := by
  match k with
  | 0 => exact source0 source base pc condition
  | 1 => exact source1 source base pc condition
  | 2 => exact source2 source base pc condition
  | rest+3 => omega

theorem target_control (k : Nat) (bound : k < 3) (target : FragmentV1Machine.State) (base : Addr)
    (pc : target.machine.pc = base+BitVec.ofNat 64 (4*76)) (condition : Condition k target.machine) :
    (Word.execute (new k) target).machine.pc = base+BitVec.ofNat 64 (4*Certificate.point (exit k)) := by
  have points : Certificate.point 76 = 76 ∧ Certificate.point 91 = 84 := by decide +kernel
  match k with
  | 0 => simpa only [exit,show (0 == 2) = false from rfl,Bool.false_eq_true,↓reduceIte,points.2] using target0 target base pc condition
  | 1 => simpa only [exit,show (1 == 2) = false from rfl,Bool.false_eq_true,↓reduceIte,points.2] using target1 target base pc condition
  | 2 => simpa only [exit,show (2 == 2) = true from rfl,↓reduceIte,points.1] using target2 target base pc condition
  | rest+3 => omega

theorem cursor_equal (k : Nat) (bound : k < 3) (source target : FragmentV1Machine.State)
    (input : source.machine.x 13 = target.machine.x 13) :
    (Word.execute (old k) source).machine.x 13 = (Word.execute (new k) target).machine.x 13 := by
  match k with
  | 0 => exact cursor0 source target input
  | 1 => exact cursor1 source target input
  | 2 => exact cursor2 source target input
  | rest+3 => omega

end SShape.Split.Memory.Newline
