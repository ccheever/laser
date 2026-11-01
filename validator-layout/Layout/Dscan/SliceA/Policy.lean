import Layout.Dscan.SliceA.Pools
import SPromote.ProtectedMemory

/-! [inferred] The entry producer supplies the frozen kept domain and every
saved-link slot. Frame geometry, rather than the producer's choice, excludes
overlap with either constant pool.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge the fixed memory policy without weakening its domains.
-/
namespace Layout.Dscan.SliceA
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def slots (a : EntryInput) : List Addr :=
  SPromote.Context.links.map (fun off => a.frames+BitVec.ofNat 64 off)

theorem slots_separate (a : EntryInput) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (left : Addr) (leftMember : left ∈ slots a) (right : Addr) (rightMember : right ∈ slots a)
    (different : left ≠ right) (address : Addr) (inside : Window left 8 address) :
    ¬ Window right 8 address := by
  obtain ⟨l,hl,rfl⟩ := List.mem_map.mp leftMember
  obtain ⟨r,hr,rfl⟩ := List.mem_map.mp rightMember
  obtain ⟨i,hi,ei⟩ := inside
  rintro ⟨j,hj,ej⟩
  have lb := SPromote.ProtectedMemory.link_bounds l hl
  have rb := SPromote.ProtectedMemory.link_bounds r hr
  have offsets : l ≠ r := by intro equal; exact different (congrArg (fun o => a.frames+BitVec.ofNat 64 o) equal)
  have equal := congrArg BitVec.toNat (ei.symm.trans ej)
  simp only [BitVec.add_assoc,←BitVec.ofNat_add] at equal
  rw [SPromote.PrivateMemory.byte_toNat a.frames (l+i) 25904 nowrap (by omega),
    SPromote.PrivateMemory.byte_toNat a.frames (r+j) 25904 nowrap (by omega)] at equal
  omega

theorem slots_avoid_pool (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (pool : Addr) (member : thresholdRegion pool ∈ entryRegions lexerS3 a)
    (slot : Addr) (slotMember : slot ∈ slots a) (j : Nat) (bound : j < 309) :
    ¬ Window slot 8 (pool+BitVec.ofNat 64 j) := by
  obtain ⟨offset,present,rfl⟩ := List.mem_map.mp slotMember
  have separate := privateFrameRegion_disjoint contract member (by intro impossible; cases impossible)
  have nowrap := (contract.2.2.2.2.2.2.1 _ (privateFrameRegion_mem lexerS3 a)).1
  have inside := pool_contains a memory contract pool member j bound
  have outside := SPromote.PrivateMemory.outside_of_region a.frames SPromote.Context.links
    (thresholdRegion pool) 25904 nowrap
    (fun off member => (SPromote.ProtectedMemory.link_bounds off member).2)
    separate.symm _ inside
  rintro ⟨byte,small,equal⟩
  apply outside offset present byte small
  simpa only [BitVec.add_assoc,←BitVec.ofNat_add] using equal

def policy {c : Candidate} (checked : check c = true) (e : Entry c)
    (base : Nat) (space : Space e.a base e.initial) : MemoryPolicy := {
  keep := KeptByte (input e.a base)
  slots := slots (input e.a base)
  oldPool := (input e.a base).imageBase+24108
  newPool := e.a.imageBase+BitVec.ofNat 64 (newPoolOffset c)
  poolBytes := 309
  hidden := by
    intro slot member address kept
    obtain ⟨offset,present,rfl⟩ := List.mem_map.mp member
    exact kept.2 offset present
  separate := slots_separate (input e.a base) e.artifact.frameNoWrap
  poolSeparate := by
    intro slot member j bound
    constructor
    · exact slots_avoid_pool (input e.a base) _ (Contract.admitted e base space) _
        (threshold_member _ _ (old_found e.a base)) slot member j bound
    · exact slots_avoid_pool e.a e.memory e.contract _
        (threshold_member _ _ (new_found checked e)) slot member j bound }

end Layout.Dscan.SliceA
