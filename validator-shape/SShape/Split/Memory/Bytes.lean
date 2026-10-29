import SShape.Split.Memory.State
import SClean.PoolBytes
import SClean.Split.Safety.SourceOrigins

/-!
[inferred] The selected recipes retain the complete ordinary byte memory.
Only saved-link slots are masked because their code pointers relocate.
All ghost bits in the observed output remain part of this relation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compare complete output buffers while separating code origins.
-/
namespace SShape.Split.Memory.Bytes
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Pool (a : EntryInput) (address : Addr) : Prop :=
  ∃ i, i < 309 ∧ address = a.imageBase+24108+BitVec.ofNat 64 i

def Domain (a : EntryInput) (address : Addr) : Prop :=
  (Ordinary a address ∨ Pool a address) ∧ OutsideLinks a.frames address

abbrev Related (a : EntryInput) := EqualOn (Domain a)

theorem initial (run : Run) : Related run.a (Reference.state run.a run.target) run.target := by
  have source := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have target := SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine
  have found : run.a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,run.a.imageBase+24108⟩ := by rw [run.entry.pools]; rfl
  intro address member
  constructor
  · rcases member.1 with ordinary | pool
    · exact (ordinary_entry run address ordinary).1
    · obtain ⟨i,bound,rfl⟩ := pool
      have size : i < SClean.PoolBytes.threshold.bytes.length := by rw [SClean.PoolBytes.threshold_size]; exact bound
      have left := SClean.PoolBytes.matched lexerS3 run.a _ source.2.2.2.2.2.2.2.2.2
        _ SClean.PoolBytes.threshold_member _ found i size
      have right := SClean.PoolBytes.matched lexerS3 run.a _ target.2.2.2.2.2.2.2.2.2
        _ SClean.PoolBytes.threshold_member _ found i size
      exact left.trans right.symm
  · change entryInitialized lexerS3 run.a address = run.target.initialized address
    exact congrFun run.machine.2.1.symm address

theorem visible (run : Run) (address : Addr) (member : Visible run.a address) : Domain run.a address := by
  obtain ⟨region,present,role,inside⟩ := member
  refine ⟨Or.inl ⟨region,present,inside⟩,?_⟩
  have outside := SClean.PrivateFrame.outside run.a run.memory run.contract address ⟨region,present,role,inside⟩
  intro offset offsetMember byte byteBound same
  have bounds : offset%8 = 0 ∧ offset+8 ≤ 25904 := of_decide_eq_true (List.all_eq_true.mp link_bounds offset offsetMember)
  apply outside
  rw [same,SPromote.PrivateMemory.byte_toNat run.a.frames (offset+byte) 25904 run.entry.frameNoWrap (by omega)]
  omega

theorem output (run : Run) (source target : FragmentV1Machine.State) (related : Related run.a source target) :
    Endpoint.OutputMemory run.a source target :=
  output_of_visible run source target (fun address member => related address (visible run address member))

theorem ordinary_range (run : Run) (event : Lower.Access)
    (range : SClean.Split.Safety.FixedRange run.a event)
    (outside : ∀ i, i < event.bytes → OutsideLinks run.a.frames (event.addr+BitVec.ofNat 64 i)) :
    ∀ i, i < event.bytes → Domain run.a (event.addr+BitVec.ofNat 64 i) := by
  obtain ⟨region,member,nowrap,lower,upper⟩ := range
  intro i bound
  exact ⟨Or.inl ⟨region,member,SClean.RegionMemory.region_range region event.addr event.bytes nowrap lower upper i bound⟩,
    outside i bound⟩

theorem direct_range (run : Run) (slot : Fin 3238)
    (separate : 8*slot.val ∉ SClean.Links.proposal.links) :
    ∀ i, i < 8 → Domain run.a (run.a.frames+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 i) := by
  have outside := SPromote.Scope.direct_slot run.a.frames 3238 SClean.Links.proposal.links run.entry.frameNoWrap
    (fun offset member => (of_decide_eq_true (List.all_eq_true.mp link_bounds offset member)).1)
    (fun offset member => (of_decide_eq_true (List.all_eq_true.mp link_bounds offset member)).2) slot separate
  intro i bound
  refine ⟨Or.inl ⟨privateFrameRegion lexerS3 run.a,by simp [SPromote.ShiftedRegions.fixedRegions],?_⟩,outside i bound⟩
  have slotBound := slot.isLt
  change run.a.frames.toNat ≤ _ ∧ _ < run.a.frames.toNat+25904
  rw [BitVec.add_assoc,←BitVec.ofNat_add,
    SPromote.PrivateMemory.byte_toNat run.a.frames (8*slot.val+i) 25904 run.entry.frameNoWrap (by omega)]
  omega

theorem pool_nowrap (run : Run) : (run.a.imageBase+24108).toNat+309 ≤ 2^64 := by
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,DecodeFacts.word_count]
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  have added := Lower.add_toNat run.a.imageBase 24108 (by omega)
  change (run.a.imageBase+BitVec.ofNat 64 24108).toNat+309 ≤ 2^64
  rw [added]
  omega

theorem pool_byte (run : Run) (i : Nat) (bound : i < 309) :
    Domain run.a (run.a.imageBase+24108+BitVec.ofNat 64 i) := by
  refine ⟨Or.inr ⟨i,bound,rfl⟩,?_⟩
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,DecodeFacts.word_count]
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  have separate := privateFrameRegion_disjoint run.contract
    (SPromote.ShiftedRegions.image_mem lexerS3 run.a) (by change BufferRole.constant ≠ .frames; decide)
  apply SPromote.PrivateMemory.outside_of_region run.a.frames SClean.Links.proposal.links
    (SPromote.ShiftedRegions.image run.a) 25904 run.entry.frameNoWrap
    (fun offset member => (of_decide_eq_true (List.all_eq_true.mp link_bounds offset member)).2)
  · change run.a.imageBase.toNat+run.a.imageBytes ≤ run.a.frames.toNat ∨
      run.a.frames.toNat+25904 ≤ run.a.imageBase.toNat
    change run.a.frames.toNat+25904 ≤ run.a.imageBase.toNat ∨
      run.a.imageBase.toNat+run.a.imageBytes ≤ run.a.frames.toNat at separate
    omega
  · change run.a.imageBase.toNat ≤ _ ∧ _ < run.a.imageBase.toNat+run.a.imageBytes
    rw [show run.a.imageBase+24108+BitVec.ofNat 64 i = run.a.imageBase+BitVec.ofNat 64 (24108+i) by bv_omega,
      Lower.add_toNat run.a.imageBase (24108+i) (by omega),extent]
    omega

theorem pool_inside (run : Run) (address : Addr)
    (inside : (run.a.imageBase+24108).toNat ≤ address.toNat ∧
      address.toNat < (run.a.imageBase+24108).toNat+309) : Domain run.a address := by
  let i := address.toNat-(run.a.imageBase+24108).toNat
  have bound : i < 309 := by
    change address.toNat-(run.a.imageBase+24108).toNat < 309
    omega
  have equal : address = run.a.imageBase+24108+BitVec.ofNat 64 i := by
    apply BitVec.eq_of_toNat_eq
    rw [Lower.add_toNat (run.a.imageBase+24108) i (by have := pool_nowrap run; omega)]
    change address.toNat = (run.a.imageBase+24108).toNat+
      (address.toNat-(run.a.imageBase+24108).toNat)
    omega
  rw [equal]
  exact pool_byte run i bound

theorem saved_store_frame (a : EntryInput) (source : FragmentV1Machine.State)
    (slot : Fin 3238) (member : 8*slot.val ∈ SClean.Links.proposal.links)
    (base : source.machine.x 6 = a.frames) :
    ∀ address, Domain a address →
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem address = source.machine.mem address ∧
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized address = source.initialized address := by
  apply SPromote.MemoryFrame.exec_frame
  intro address inside location bytes stored byte byteBound
  simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,Prod.mk.injEq,
    show source.machine.readX 6 true = source.machine.x 6 from rfl,base] at stored
  rcases stored with ⟨rfl,rfl⟩
  simpa only [BitVec.add_assoc,←BitVec.ofNat_add] using inside.2 (8*slot.val) member byte byteBound

theorem saved_store (run : Run) (source target : FragmentV1Machine.State)
    (slot : Fin 3238) (member : 8*slot.val ∈ SClean.Links.proposal.links)
    (left : source.machine.x 6 = run.a.frames) (right : target.machine.x 6 = run.a.frames)
    (related : Related run.a source target) :
    Related run.a
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) :=
  SPromote.MemoryFrame.pair_frame _ source target _ _ related
    (saved_store_frame run.a source slot member left) (saved_store_frame run.a target slot member right)

#print axioms initial
#print axioms output
#print axioms saved_store
end SShape.Split.Memory.Bytes
