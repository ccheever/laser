import SDscan.Split.Line.Safety

/-! [inferred] Data-safety of the actual vector loop, including the load
after its address-producing ADD and loads that straddle the logical end.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — every real 16-byte event uses padded source permission.
-/
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem no_access_safe (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (empty : ∀ instruction ∈ code, ∀ raw, Lower.accesses instruction raw = []) : Word.Safe code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    refine ⟨?_,ih _ (fun i member => empty i (by simp [member]))⟩
    intro event member
    rw [empty instruction (by simp) state.machine] at member
    cases member

theorem gather_safe (a : EntryInput) (state : FragmentV1Machine.State) (area : SourceArea a state)
    (cursor : Nat) (inside : cursor ≤ a.n)
    (pointer : state.machine.x 1 = a.source)
    (position : state.machine.x 13 = BitVec.ofNat 64 cursor) : Word.Safe gather state := by
  change Word.Safe (instruction 2::instruction 3::[instruction 4,instruction 5,instruction 6]) state
  refine ⟨?_,?_,?_⟩
  · intro event member
    change event ∈ ([] : List Lower.Access) at member
    cases member
  · let next := Word.exec (instruction 2) state
    have nextArea : SourceArea a next := area.execute a state [instruction 2]
    have permission := source_vector_permission a next nextArea cursor inside
    have produced : next.machine.readX 8 true = a.source+BitVec.ofNat 64 cursor := by
      simp +decide [next,Word.exec,instruction,gapCode,Arm64.execAdd,Arm64.State.read,
        Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
        Arm64.operand,Arm64.shift,Lower.add_value,pointer,position]
    intro event member
    change event ∈ [⟨true,next.machine.readX 8 true+0,16⟩] at member
    have equal := List.mem_singleton.mp member
    rw [equal,produced]
    simpa using permission
  · apply no_access_safe
    intro instruction member raw
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> rfl

theorem miss_safe (a : EntryInput) (state : FragmentV1Machine.State) (area : SourceArea a state)
    (cursor : Nat) (inside : cursor ≤ a.n)
    (pointer : state.machine.x 1 = a.source)
    (position : state.machine.x 13 = BitVec.ofNat 64 cursor) : Word.Safe miss state := by
  rw [miss,Word.safe_append]
  refine ⟨gather_safe a state area cursor inside pointer position,?_⟩
  apply no_access_safe
  intro instruction member raw
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl <;> rfl

theorem hit_safe (a : EntryInput) (state : FragmentV1Machine.State) (area : SourceArea a state)
    (cursor : Nat) (inside : cursor ≤ a.n)
    (pointer : state.machine.x 1 = a.source)
    (position : state.machine.x 13 = BitVec.ofNat 64 cursor) : Word.Safe hit state := by
  rw [hit,Word.safe_append]
  refine ⟨gather_safe a state area cursor inside pointer position,?_⟩
  apply no_access_safe
  intro instruction member raw
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

#print axioms gather_safe
end SDscan.Split.Line
