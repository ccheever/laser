import Layout.Dscan.Slices
import Layout.Partition

/-! [inferred] Bounded control coordinates and safe fetches for slice C.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain concrete bounded witnesses when replaying checked control edges.
-/
namespace Layout.Dscan.SliceC
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

theorem partition_checked {c : Candidate} (checked : check c = true) :
    partitions c.map = true := by
  simp only [check, structural, Bool.and_eq_true] at checked
  exact checked.1.2.1.1.1.1.2

theorem sizes_checked {c : Candidate} (checked : check c = true) :
    c.map.oldCodeWords = 4423 ∧ c.map.newCodeWords ≤ c.words.size := by
  simp only [check, structural, Bool.and_eq_true, beq_iff_eq,
    decide_eq_true_eq] at checked
  exact ⟨checked.1.1.1,checked.1.2.1.1.1.1.1.1.1.2⟩

theorem leader_bound {c : Candidate} (checked : check c = true) (o : Nat)
    (leader : c.map.isLeader o = true) : o < 4*c.map.oldCodeWords := by
  obtain ⟨index,inside,equal⟩ := Array.any_eq_true.mp leader
  let b := c.map.blocks[index]
  have equal : o = 4*b.oldStart := beq_iff_eq.mp equal
  obtain ⟨chain,positive,_⟩ := partitions_facts c.map (partition_checked checked)
  have member : b ∈ c.map.blocks.toList :=
    Array.mem_toList_iff.mpr (Array.mem_iff_getElem.mpr ⟨index,inside,rfl⟩)
  have bound := (chain_bounds _ _ _ _ _ chain b member).2
  have pos := positive b member
  omega

theorem edge {c : Candidate} (checked : check c = true)
    (oldBase newBase a z : Addr) (o n : Nat)
    (leader : c.map.isLeader o = true) (mapped : c.map.relocate o = some n)
    (oldPC : a = oldBase+BitVec.ofNat 64 o)
    (newPC : z = newBase+BitVec.ofNat 64 n) :
    CodeRel c.map oldBase newBase a z :=
  ⟨o,n,leader_bound checked o leader,mapped,oldPC,newPC⟩

theorem target_edge {c : Candidate} (checked : check c = true)
    (oldBase newBase : Addr) (o n : Nat) (off off' : Addr)
    (accepted : codeTarget c.map (4*o) (4*n) off off' = true)
    (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) :
    CodeRel c.map oldBase newBase (s.pc+off) (t.pc+off') := by
  simp only [codeTarget,Bool.and_eq_true,beq_iff_eq] at accepted
  exact edge checked oldBase newBase _ _ _ _ accepted.1 accepted.2
    (by rw [oldPC,target_at_base]) (by rw [newPC,target_at_base])

theorem fall_edge {c : Candidate} (checked : check c = true)
    (oldBase newBase : Addr) (o n : Nat)
    (accepted : fallthrough c.map (o+1) (n+1) = true) (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) :
    CodeRel c.map oldBase newBase (s.pc+4) (t.pc+4) := by
  simp only [fallthrough,Bool.and_eq_true,beq_iff_eq] at accepted
  exact edge checked oldBase newBase _ _ _ _ accepted.1 accepted.2
    (by rw [oldPC,next_address]) (by rw [newPC,next_address])

theorem code_at {c : Candidate} (checked : check c = true) (e : Entry c)
    (t : MState) (entry : t.entry = e.initial.entry) (word : Nat)
    (inside : word < c.map.newCodeWords)
    (pc : t.machine.pc = e.a.imageBase+BitVec.ofNat 64 (4*word)) :
    CodePC c.artifact.words c.artifact.codeBitmap t.entry.input.imageBase t.machine.pc := by
  have size := (sizes_checked checked).2
  have nowrap := e.artifact.noWrap
  rw [e.artifact.extent] at nowrap
  change e.a.imageBase.toNat+4*c.words.size ≤ 2^64 at nowrap
  have number : t.machine.pc.toNat = e.a.imageBase.toNat+4*word := by
    rw [pc,coordinate_toNat _ _ (by omega)]
  rw [entry,e.artifact.canonical]
  change t.machine.pc.toNat % 4 = 0 ∧
    (e.a.imageBase.toNat ≤ t.machine.pc.toNat ∧
      t.machine.pc.toNat < e.a.imageBase.toNat+4*c.words.size) ∧
    (List.replicate c.map.newCodeWords true ++
      List.replicate (c.words.size-c.map.newCodeWords) false)[
        (t.machine.pc.toNat-e.a.imageBase.toNat)/4]? = some true
  rw [number]
  refine ⟨by have := e.artifact.aligned; omega,⟨by omega,by omega⟩,?_⟩
  have quotient : (e.a.imageBase.toNat+4*word-e.a.imageBase.toNat)/4 = word := by omega
  rw [quotient,List.getElem?_append_left (by simpa using inside)]
  simp [inside]

theorem code_rel_inside {c : Candidate} (checked : check c = true)
    {e : Entry c} (p : Pairing e) (a b : Addr)
    (related : CodeRel c.map p.a.imageBase e.a.imageBase a b) :
    InsideImage oldImage.words p.a.imageBase a := by
  obtain ⟨o,n,small,_mapped,pc,_⟩ := related
  have oldSize := (sizes_checked checked).1
  have nowrap := p.artifact.noWrap
  rw [p.artifact.extent] at nowrap
  have length : oldImage.words.length = 6105 := rfl
  rw [length] at nowrap
  have offset : o < 4*6105 := by rw [oldSize] at small; omega
  unfold InsideImage
  rw [pc,coordinate_toNat _ _ (by omega),length]
  omega

end Layout.Dscan.SliceC
