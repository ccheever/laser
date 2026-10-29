import STune.Split.Control.SourceReads
import STune.Split.Control.MemoryOps

/-!
[inferred] The read domain contains caller data and the unchanged literal
tail. Saved-link bytes are disjoint from both parts of that domain.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compare actual read bytes while retaining relocated link payloads.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal bundle SClean.bundle SPromote.Context.proposal

theorem initial_read_bytes (run : Run) :
    BytesEqual (readByte run.a) (Reference.state run.a run.target) run.target := by
  intro address member
  rcases member with data | ⟨byte,bound,rfl⟩
  · exact initial_bytes run address data
  · exact initial_pool run byte bound

theorem read_not_link (run : Run) (address : Addr) (member : readByte run.a address) :
    notLinkByte run.a.frames address := by
  rcases member with data | ⟨byte,bound,rfl⟩
  · exact data.2
  · let image := SPromote.ShiftedRegions.image run.a
    let frame := privateFrameRegion lexerS3 run.a
    have different : image ≠ frame := by
      intro same
      have roles := congrArg Region.role same
      change BufferRole.constant = BufferRole.frames at roles
      cases roles
    have compatible := run.contract.2.2.2.2.2.2.2.1 image (SPromote.ShiftedRegions.image_mem lexerS3 run.a)
      frame (privateFrameRegion_mem lexerS3 run.a) different
    have disjoint : image.Disjoint frame := by
      rcases compatible with apart | pool | pool
      · exact apart
      · have impossible := pool.2.2.1
        contradiction
      · have impossible := pool.2.1
        contradiction
    have nowrap := run.entry.noWrap
    have extent : run.a.imageBytes = 24420 := by
      rw [run.entry.extent,DecodeFacts.word_count]
    have inside : image.Contains (run.a.imageBase+24108+BitVec.ofNat 64 byte) := by
      change run.a.imageBase.toNat ≤ _ ∧ _ < run.a.imageBase.toNat+run.a.imageBytes
      have address : run.a.imageBase+24108+BitVec.ofNat 64 byte = run.a.imageBase+BitVec.ofNat 64 (24108+byte) := by
        rw [BitVec.ofNat_add,←BitVec.add_assoc]
        rfl
      rw [address,Lower.add_toNat _ _ (by rw [extent] at nowrap; omega),extent]
      omega
    apply outside_not_link
    apply SPromote.PrivateMemory.outside_of_region run.a.frames SPromote.Context.links image 25904
      run.entry.frameNoWrap (fun off found => (SPromote.ProtectedMemory.link_bounds off found).2) ?_ _ inside
    exact disjoint

theorem no_stores_bytes (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (left right : Instr) (equal : BytesEqual domain source target)
    (sourceNone : Arm64.Conformance.stores left source.machine = [])
    (targetNone : Arm64.Conformance.stores right target.machine = []) :
    BytesEqual domain (Word.exec left source) (Word.exec right target) := by
  intro address member
  rw [show (Word.exec left source).machine.mem address = source.machine.mem address from
    (SPromote.MemoryFrame.no_stores domain left source sourceNone address member).1,
    show (Word.exec right target).machine.mem address = target.machine.mem address from
    (SPromote.MemoryFrame.no_stores domain right target targetNone address member).1]
  exact equal address member

theorem store_memory_plain (state : Arm64.State) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : plainMode mode) (scalar : size ≠ .q) :
    (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) state).mem =
      state.mem.writeLE (Arm64.address state (Recipe.reg rn) mode).1 size.bytes
        ((state.x rt).setWidth (8*size.bytes)) := by
  rw [memory_plain state false size (Recipe.reg rt) (Recipe.reg rn) mode plain,
    Recipe.store_offset state size rt rn _ scalar]
  have address : state.x rn+((Arm64.address state (Recipe.reg rn) mode).1-state.readX (Recipe.reg rn) true) =
      (Arm64.address state (Recipe.reg rn) mode).1 := by rw [Recipe.read_reg]; bv_omega
  rw [address]

theorem common_store_bytes (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (size : Arm64.Size) (rt rn dst base : Fin 31) (mode addr : Address)
    (leftPlain : plainMode mode) (rightPlain : plainMode addr) (scalar : size ≠ .q)
    (equal : BytesEqual domain source target)
    (addresses : (Arm64.address source.machine (Recipe.reg rn) mode).1 =
      (Arm64.address target.machine (Recipe.reg base) addr).1)
    (values : source.machine.x rt = target.machine.x dst) :
    BytesEqual domain
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source)
      (Word.exec (.memory false size (Recipe.reg dst) (Recipe.reg base) addr) target) := by
  intro address member
  change (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).mem address =
    (Arm64.exec (.memory false size (Recipe.reg dst) (Recipe.reg base) addr) target.machine).mem address
  rw [store_memory_plain source.machine size rt rn mode leftPlain scalar,
    store_memory_plain target.machine size dst base addr rightPlain scalar,addresses,values]
  exact SPromote.PrivateMemory.common_store domain source.machine.mem target.machine.mem equal _ _ _ address member

theorem saved_store_bytes (run : Run) (source target : FragmentV1Machine.State) (offset : Addr)
    (member : offset.toNat ∈ SPromote.Context.links)
    (leftBase : source.machine.x 6 = run.a.frames) (rightBase : target.machine.x 6 = run.a.frames)
    (equal : BytesEqual (readByte run.a) source target) :
    BytesEqual (readByte run.a)
      (Word.exec (.memory false .x 30 6 (.offset offset)) source)
      (Word.exec (.memory false .x 30 6 (.offset offset)) target) := by
  intro address visible
  have outside : ∀ byte, byte < 8 → address ≠ run.a.frames+offset+BitVec.ofNat 64 byte := by
    intro byte bound
    have known := read_not_link run address visible offset.toNat member byte bound
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using known
  have left := Arm64.Conformance.exec_frame (.memory false .x 30 6 (.offset offset)) source.machine address
    (by intro base bytes stored byte bound
        simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,Prod.mk.injEq,
          show source.machine.readX 6 true = source.machine.x 6 from rfl,leftBase] at stored
        rcases stored with ⟨rfl,rfl⟩
        exact outside byte bound)
  have right := Arm64.Conformance.exec_frame (.memory false .x 30 6 (.offset offset)) target.machine address
    (by intro base bytes stored byte bound
        simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,Prod.mk.injEq,
          show target.machine.readX 6 true = target.machine.x 6 from rfl,rightBase] at stored
        rcases stored with ⟨rfl,rfl⟩
        exact outside byte bound)
  exact left.trans ((equal address visible).trans right.symm)

end STune.Split.Control
