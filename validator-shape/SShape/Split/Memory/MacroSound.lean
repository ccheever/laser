import SShape.Split.Memory.MacroPins
import SShape.Split.Memory.Prefix
import SShape.Split.Memory.PC

/-! [inferred] Interpret the literal region pins and checked paths on actual
states. Source locations determine the exact frozen variable-width projection.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — attach pure CFG checks to real execution and complete memory/ghost framing.
-/
namespace SShape.Split.Memory.MacroData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure Interface (m : Data) : Prop where
  before : m.start < m.stop
  bound : m.stop < 4419
  srcBound : m.src < 31
  dstBound : m.dst < 31
  startPoint : m.targetStart = Certificate.point m.start
  stopPoint : Certificate.point m.stop = m.targetStart+m.target.length
  inputLive : m.src ∈ (Demand.row m.start).live
  definitions : (Demand.row m.start).defs = clobbers m
  successor : m.stop ∈ (Demand.row m.start).next
  flagsDead : 32 ∉ (Demand.row m.stop).live
  linkDead : 30 ∉ clobbers m
  nine : m.paths.size = 9

theorem interface (m : Data) (checked : regionCheck m = true) : Interface m := by
  simp only [regionCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  obtain ⟨a,b,c,d,e,f,g,h,i,j,k,l⟩ := checked.1.1.1.1.1
  exact ⟨a,b,c,d,e,f,g,h,i,j,k,l⟩

theorem code_actual (m : Data) (pinned : pin m = true) (i : Nat)
    (bounds : m.start ≤ i ∧ i < m.stop) : code m i = Certificate.source i := by
  simp only [pin,Bool.and_eq_true,decide_eq_true_eq] at pinned
  have member : i-m.start ∈ List.range (m.stop-m.start) := List.mem_range.mpr (by omega)
  have checked := of_decide_eq_true (List.all_eq_true.mp pinned.1.1.1 (i-m.start) member)
  have restore : m.start+(i-m.start) = i := by omega
  simpa only [restore] using checked

theorem path_bounds (m : Data) (pinned : pin m = true) (checked : regionCheck m = true)
    (k : Nat) (bound : k < 9) :
    indices m k ≠ [] ∧ ∀ i ∈ indices m k, m.start ≤ i ∧ i < m.stop := by
  have geometry := interface m checked
  simp only [pin,Bool.and_eq_true,decide_eq_true_eq] at pinned
  have arrayBound : k < m.paths.size := by rw [geometry.nine]; exact bound
  have facts := Array.all_eq_true.mp pinned.2 k arrayBound
  simp only [Bool.and_eq_true,decide_eq_true_eq] at facts
  have actual : indices m k = m.paths[k] := by simp only [indices,Array.getElem?_eq_getElem arrayBound,Option.getD_some]
  rw [actual]
  exact ⟨facts.1.1.1,fun i member => of_decide_eq_true (List.all_eq_true.mp facts.1.2 i member)⟩

theorem source_found (i : Nat) (bound : i < 4419) :
    STune.tunedImage.intentions[i]? = some (Certificate.source i) := by
  have inside : i < STune.tunedImage.intentions.length := by rw [STune.DecodeFacts.instruction_count]; exact bound
  have actual := Lookup.source i bound
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at actual
  rw [List.getElem?_eq_getElem inside,actual]

theorem located_indices (m : Data) (pinned : pin m = true) (checked : regionCheck m = true)
    (base : Addr) (path : List Nat) (source : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = base)
    (bounds : ∀ i ∈ path, m.start ≤ i ∧ i < m.stop) (atPC : At m base path source) :
    Word.Located STune.tunedImage (path.map (code m)) source := by
  induction path generalizing source with
  | nil => trivial
  | cons i rest ih =>
    have inside := bounds i (by simp)
    have geometry := interface m checked
    have stopBound := geometry.bound
    have bound : i < 4419 := by omega
    constructor
    · refine ⟨i,?_,?_,?_⟩
      · rw [STune.DecodeFacts.instruction_count]; exact bound
      · rw [code_actual m pinned i inside]
        exact source_found i bound
      · rw [entry]
        exact atPC.1
    · exact ih (Word.exec (code m i) source) entry (fun j member => bounds j (List.mem_cons_of_mem i member)) atPC.2

theorem project_indices (m : Data) (checked : regionCheck m = true)
    (base : Addr) (path : List Nat) (source : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = base)
    (bounds : ∀ i ∈ path, m.start ≤ i ∧ i < m.stop) (atPC : At m base path source) :
    SShape.project (path.map (code m)) source = path.flatMap Certificate.emitted := by
  induction path generalizing source with
  | nil => rfl
  | cons i rest ih =>
    have inside := bounds i (by simp)
    have geometry := interface m checked
    have stopBound := geometry.bound
    have index := sourceIndex_of_pc source i (by omega) (by rw [entry]; exact atPC.1)
    simp only [List.map_cons,SShape.project,index,List.flatMap_cons]
    rw [ih (Word.exec (code m i) source) entry (fun j member => bounds j (List.mem_cons_of_mem i member)) atPC.2]

theorem projected (m : Data) (pinned : pin m = true) (checked : regionCheck m = true)
    (k : Nat) (bound : k < 9) (base : Addr) (source : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = base) (atPC : At m base (indices m k) source) :
    SShape.project (trace m k) source = m.target := by
  have bounds := (path_bounds m pinned checked k bound).2
  rw [trace,project_indices m checked base (indices m k) source entry bounds atPC]
  have geometry := interface m checked
  simp only [regionCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  have arrayBound : k < m.paths.size := by rw [geometry.nine]; exact bound
  have actual : indices m k = m.paths[k] := by simp only [indices,Array.getElem?_eq_getElem arrayBound,Option.getD_some]
  rw [actual]
  exact of_decide_eq_true (Array.all_eq_true.mp checked.2 k arrayBound)

theorem trace_frames (m : Data) (checked : regionCheck m = true) (k : Nat) :
    (trace m k).all (RegionFrame.check (clobbers m)) = true ∧
      m.target.all (RegionFrame.check (clobbers m)) = true := by
  simp only [regionCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  refine ⟨?_,checked.1.1.2⟩
  apply List.all_eq_true.mpr
  intro word member
  obtain ⟨i,present,rfl⟩ := List.mem_map.mp member
  unfold code
  cases found : m.source[i-m.start]? with
  | none => rfl
  | some word =>
    obtain ⟨bound,same⟩ := Array.getElem?_eq_some_iff.mp found
    have result := Array.all_eq_true.mp checked.1.1.1.2 (i-m.start) bound
    simpa only [Option.getD_some,same] using result

end SShape.Split.Memory.MacroData
