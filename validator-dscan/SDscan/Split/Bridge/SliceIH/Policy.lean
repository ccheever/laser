import SDscan.Split.Bridge.Slices
import SDscan.Split.InlineIdent.Helper.Sentinel

/-! [inferred] Interior footprints for the helper's actual loads. Permission
alone does not exclude image reads; source/frame separation supplies provenance.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain every interior read byte.
-/
namespace SDscan.Split.Bridge.SliceIH
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent.Helper
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem region_public (run : Run 1) (region : Region)
    (member : region ∈ entryRegions lexerS3 run.a) (role : region.role ≠ .constant)
    (address : Addr) (inside : region.Contains address) : PublicByte run.a address := by
  have different : region ≠ SPromote.ShiftedRegions.image run.a := by
    intro equal
    exact role (by rw [equal]; rfl)
  have compatible := run.contract.2.2.2.2.2.2.2.1 region member
    (SPromote.ShiftedRegions.image run.a) (SPromote.ShiftedRegions.image_mem lexerS3 run.a) different
  have separate : region.Disjoint (SPromote.ShiftedRegions.image run.a) := by
    rcases compatible with apart | pool | pool
    · exact apart
    · exact False.elim (role pool.2.1)
    · exact False.elim (role pool.2.2.1)
  have extent : run.a.imageBytes = 24420 := by
    rw [run.entry.extent,show (after 1).words.length = 6105 from word_count 2]
  change region.base.toNat+region.bytes ≤ run.a.imageBase.toNat ∨
    run.a.imageBase.toNat+run.a.imageBytes ≤ region.base.toNat at separate
  rw [extent] at separate
  apply Or.inl
  change ¬ (run.a.imageBase.toNat ≤ address.toNat ∧ address.toNat < run.a.imageBase.toNat+24420)
  change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes at inside
  omega

theorem source_public (run : Run 1) (offset : Nat) (bound : offset < run.a.n+64) :
    PublicByte run.a (run.a.source+BitVec.ofNat 64 offset) := by
  exact region_public run (Contract.sourceRegion run.a) (Contract.source_member run.a)
    (by change BufferRole.source ≠ .constant; decide) _
    (Hoare.CoreRules.region_offset_contains _
      (Contract.source_noWrap run.a run.memory run.contract) offset bound)

theorem frame_public (run : Run 1) (offset : Nat) (bound : offset < 25904) :
    PublicByte run.a (run.a.frames+BitVec.ofNat 64 offset) := by
  exact region_public run (privateFrameRegion lexerS3 run.a) (privateFrameRegion_mem lexerS3 run.a)
    (by change BufferRole.frames ≠ .constant; decide) _
    (Hoare.CoreRules.region_offset_contains _ run.entry.frameNoWrap offset bound)

theorem free_stores (instruction : Instr) (free : accessFree instruction = true)
    (s : Arm64.State) : Arm64.Conformance.stores instruction s = [] := by
  cases instruction <;> first | rfl | contradiction

theorem free_footprint (a : EntryInput) (slots : List Nat) (code : List Instr)
    (s : FragmentV1Machine.State) (checked : code.all accessFree = true) :
    PolicyPath (Footprint a slots) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons instruction rest ih =>
    obtain ⟨first,tail⟩ := Bool.and_eq_true_iff.mp checked
    refine ⟨⟨?_,?_⟩,ih (Word.exec instruction s) tail⟩
    · intro event member
      rw [free_accesses instruction first s.machine] at member
      contradiction
    · intro _ address bytes member
      rw [free_stores instruction first s.machine] at member
      contradiction

theorem load_footprint (a : EntryInput) (slots : List Nat) (s : FragmentV1Machine.State)
    (size : Size) (dest base : Reg) (offset : BitVec 64)
    (domain : ∀ byte, byte < size.bytes → PublicByte a
      ((Arm64.address s.machine base (.offset offset)).1+BitVec.ofNat 64 byte)) :
    Footprint a slots (.memory true size dest base (.offset offset)) s := by
  constructor
  · intro event member _ byte bound
    simp only [Lower.accesses,List.mem_singleton] at member
    subst event
    exact domain byte bound
  · intro _ address bytes member
    simp [Arm64.Conformance.stores] at member

theorem loadCode_footprint (run : Run 1) (slots : List Nat) (s : FragmentV1Machine.State)
    (cursor : Nat) (base : s.machine.x 1 = run.a.source)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor) (bound : cursor ≤ run.a.n+47) :
    PolicyPath (Footprint run.a slots) loadCode s := by
  let i0 : Instr := .addSub .x64 false false 8 1 (.shifted 11 .lsl 0)
  let i1 : Instr := .memory true .q 0 8 (.offset 0)
  let i2 : Instr := .addSub .x64 false false 17 8 (.imm 1)
  let i3 : Instr := .memory true .q 1 17 (.offset 0)
  change PolicyPath (Footprint run.a slots) [i0,i1,i2,i3] s
  have public0 : ∀ byte, byte < 16 → PublicByte run.a
      (run.a.source+BitVec.ofNat 64 cursor+BitVec.ofNat 64 byte) := by
    intro byte small
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    exact source_public run (cursor+byte) (by omega)
  have public1 : ∀ byte, byte < 16 → PublicByte run.a
      (run.a.source+BitVec.ofNat 64 cursor+1+BitVec.ofNat 64 byte) := by
    intro byte small
    have eq : run.a.source+BitVec.ofNat 64 cursor+1+BitVec.ofNat 64 byte =
        run.a.source+BitVec.ofNat 64 (cursor+1+byte) := by bv_omega
    rw [eq]
    exact source_public run (cursor+1+byte) (by omega)
  refine ⟨(free_footprint run.a slots [i0] s (by decide)).1,?_,
    (free_footprint run.a slots [i2] _ (by decide)).1,?_,trivial⟩
  · apply load_footprint
    simpa [i0,i1,Word.exec,Arm64.execAdd,Arm64.State.read,
      Arm64.State.write,Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,
      Arm64.operand,Arm64.shift,Lower.add_value,Arm64.address,base,position,
      Arm64.Size.bytes,show (8 : Fin 31).val = 8 from rfl] using public0
  · apply load_footprint
    simpa [i0,i1,i2,i3,Word.exec,Arm64.execAdd,Arm64.State.read,
      Arm64.State.write,Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,
      Arm64.operand,Arm64.shift,Lower.add_value,Arm64.address,base,position,
      Arm64.execMemory,Arm64.writeback,Arm64.State.writeV,BitVec.ofNat_add,
      BitVec.add_assoc,Arm64.Size.bytes,show (17 : Fin 31).val = 17 from rfl] using public1

theorem block_footprint (run : Run 1) (slots : List Nat) (s : FragmentV1Machine.State)
    (cursor : Nat) (base : s.machine.x 1 = run.a.source)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor) (bound : cursor ≤ run.a.n+47) :
    PolicyPath (Footprint run.a slots) blockCode s := by
  rw [blockCode,List.append_assoc,policyPath_append]
  exact ⟨loadCode_footprint run slots s cursor base position bound,
    free_footprint run.a slots _ _ (by decide +kernel)⟩

theorem zero_footprint (run : Run 1) (slots : List Nat) (s : FragmentV1Machine.State)
    (cursor : Nat) (base : s.machine.x 1 = run.a.source)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor) (bound : cursor ≤ run.a.n+47) :
    PolicyPath (Footprint run.a slots) (zeroIndices.map atTarget) s := by
  rw [zero_code,policyPath_append]
  exact ⟨block_footprint run slots s cursor base position bound,
    free_footprint run.a slots _ _ (by decide +kernel)⟩

theorem hit_footprint (run : Run 1) (slots : List Nat) (s : FragmentV1Machine.State)
    (cursor : Nat) (base : s.machine.x 1 = run.a.source)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor) (bound : cursor ≤ run.a.n+47) :
    PolicyPath (Footprint run.a slots) (hitIndices.map atTarget) s := by
  rw [hit_code,policyPath_append]
  exact ⟨block_footprint run slots s cursor base position bound,
    free_footprint run.a slots _ _ (by decide +kernel)⟩

theorem entry_footprint (run : Run 1) (slots : List Nat) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = run.a.frames) :
    PolicyPath (Footprint run.a slots) entryCode s := by
  let first : List Instr := entryCode.take 2
  let load : Instr := .memory true .x 1 6 (.offset 0x20e8)
  have split : entryCode = first++load::setupCode := by decide +kernel
  rw [split,policyPath_append]
  refine ⟨free_footprint run.a slots first s (by decide +kernel),?_,
    free_footprint run.a slots setupCode _ (by decide +kernel)⟩
  apply load_footprint
  intro byte bound
  have domain := frame_public run (0x20e8+byte) (by change byte < 8 at bound; omega)
  simpa [first,entryCode,targetCode,Word.execute,Word.exec,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.writeX,Arm64.operand,Arm64.shift,Arm64.State.readX,
    Arm64.address,Arm64.Size.bytes,base,BitVec.ofNat_add,BitVec.add_assoc] using domain

end SDscan.Split.Bridge.SliceIH
