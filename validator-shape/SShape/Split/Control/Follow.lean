import SShape.Split.Control.Locations
import SShape.Split.Control.Coordinate

/-! [inferred] A small labelled trace records actual PCs beside its actual
instructions. This separates finite CFG paths from image lookup and projection.
-- @ref LLP 0002.003#34-producers — connect local arithmetic replay to actual image coordinates.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def follows (code : Nat → Instr) (base : Addr) : List Nat → FragmentV1Machine.State → Prop
  | [],_ => True
  | index::rest,state => state.machine.pc = base+BitVec.ofNat 64 (4*index) ∧
      follows code base rest (Word.exec (code index) state)

 theorem located_of_follows (indices : List Nat) (source : FragmentV1Machine.State)
    (followed : follows Certificate.source source.entry.input.imageBase indices source)
    (bounds : ∀ index ∈ indices, index < 4419) :
    Word.Located STune.tunedImage (indices.map Certificate.source) source := by
  induction indices generalizing source with
  | nil => trivial
  | cons index rest ih =>
    have bound := bounds index (List.mem_cons_self ..)
    have lookup := Lookup.source index bound
    have within : index < STune.tunedImage.intentions.length := by rw [STune.DecodeFacts.instruction_count]; exact bound
    rw [List.getElem?_eq_getElem within,Option.getD_some] at lookup
    refine ⟨⟨index,within,?_,followed.1⟩,ih (Word.exec (Certificate.source index) source) followed.2 ?_⟩
    · rw [List.getElem?_eq_getElem within,lookup]
    · intro j member
      exact bounds j (List.mem_cons_of_mem index member)

 theorem target_located_of_follows (indices : List Nat) (target : FragmentV1Machine.State)
    (followed : follows Certificate.target target.entry.input.imageBase indices target)
    (bounds : ∀ index ∈ indices, index < 4359) :
    Word.Located shapedImage (indices.map Certificate.target) target := by
  induction indices generalizing target with
  | nil => trivial
  | cons index rest ih =>
    have bound := bounds index (List.mem_cons_self ..)
    refine ⟨(target_singleton index bound target followed.1).1,ih (Word.exec (Certificate.target index) target) followed.2 ?_⟩
    intro j member
    exact bounds j (List.mem_cons_of_mem index member)

 theorem project_of_follows (indices : List Nat) (source : FragmentV1Machine.State)
    (followed : follows Certificate.source source.entry.input.imageBase indices source)
    (bounds : ∀ index ∈ indices, index < 4419) :
    project (indices.map Certificate.source) source = indices.flatMap Certificate.emitted := by
  induction indices generalizing source with
  | nil => rfl
  | cons index rest ih =>
    have bound := bounds index (List.mem_cons_self ..)
    have actual := sourceIndex_of_pc source index bound followed.1
    rw [List.map_cons,project,actual,List.flatMap_cons]
    congr 1
    exact ih (Word.exec (Certificate.source index) source) followed.2 (fun j member => bounds j (List.mem_cons_of_mem index member))

end SShape.Split.Control
