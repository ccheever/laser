import SShape.Split.Memory.Bytes
import SDscan.Split.Bridge.Statements

/-! [inferred] Retain the stronger byte domain through the native substitutions.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — the monitor covers every actual read byte and excludes saved links.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev Domain := SShape.Split.Memory.Bytes.Domain

abbrev Ordinary := SClean.MachineMemory.Ordinary
abbrev KeptDomain (a : EntryInput) (address : Addr) :=
  Ordinary a address ∧ SShape.Split.Memory.OutsideLinks a.frames address

def poolInstruction : Instr := .memory true .b 10 1 (.reg 9 .uxtx 0)

def ReadDomain (a : EntryInput) (_i : Instr) (pc address : Addr) : Prop :=
  Domain a address ∧ (pc = a.imageBase+9352 ∨ Ordinary a address)

theorem read_of_kept (a : EntryInput) (i : Instr) (address : Addr) {pc : Addr}
    (kept : KeptDomain a address) : ReadDomain a i pc address :=
  ⟨⟨Or.inl kept.1,kept.2⟩,Or.inr kept.1⟩

def ReadGuard (a : EntryInput) (i : Instr) (s : FragmentV1Machine.State) : Prop :=
  ∀ size rt rn mode, i = .memory true size rt rn mode → rt.toNat ≠ 30 →
    ∀ byte, byte < size.bytes → ReadDomain a i s.machine.pc ((Arm64.address s.machine rn mode).1+BitVec.ofNat 64 byte)

structure NativeFootprint (a : EntryInput) (slots : List Nat)
    (instruction : Instr) (state : FragmentV1Machine.State) : Prop where
  reads : ∀ event ∈ Lower.accesses instruction state.machine, event.load = true →
    ∀ byte, byte < event.bytes → KeptDomain a (event.addr+BitVec.ofNat 64 byte)
  stores : Bridge.DirectFrameStore instruction = false →
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside a.frames slots address bytes

theorem native_guard (a : EntryInput) (slots : List Nat) (i : Instr) (s : FragmentV1Machine.State)
    (footprint : NativeFootprint a slots i s) : ReadGuard a i s := by
  intro size rt rn mode actual _ordinary byte bound
  subst i
  exact read_of_kept a _ _ (footprint.reads _ (List.mem_singleton_self _) rfl byte bound)

theorem native_path (a : EntryInput) (slots : List Nat) (code : List Instr) (s : FragmentV1Machine.State)
    (footprints : Bridge.PolicyPath (NativeFootprint a slots) code s) :
    Bridge.PolicyPath (ReadGuard a) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih => exact ⟨native_guard a slots i s footprints.1,ih _ footprints.2⟩

theorem source_domain (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (frameNoWrap : a.frames.toNat+25904 ≤ 2^64) (offset : Nat) (bound : offset < a.n+64) :
    KeptDomain a (a.source+BitVec.ofNat 64 offset) := by
  have inside := Hoare.CoreRules.region_offset_contains (Contract.sourceRegion a)
    (Contract.source_noWrap a memory contract) offset bound
  refine ⟨⟨Contract.sourceRegion a,?_,inside⟩,?_⟩
  · exact List.mem_cons_self
  · have outside : ¬ (a.frames.toNat ≤ (a.source+BitVec.ofNat 64 offset).toNat ∧
        (a.source+BitVec.ofNat 64 offset).toNat < a.frames.toNat+25904) :=
      SClean.PrivateFrame.outside a memory contract (a.source+BitVec.ofNat 64 offset)
      ⟨Contract.sourceRegion a,by exact List.mem_cons_self,by change BufferRole.source ≠ .frames; decide,inside⟩
    intro off member byte small same
    have bounds : off%8 = 0 ∧ off+8 ≤ 25904 :=
      of_decide_eq_true (List.all_eq_true.mp SShape.Split.Memory.link_bounds off member)
    apply outside
    change a.frames.toNat ≤ (a.source+BitVec.ofNat 64 offset).toNat ∧ _
    rw [same,SPromote.PrivateMemory.byte_toNat a.frames (off+byte) 25904 frameNoWrap (by omega)]
    omega

theorem frame_domain (a : EntryInput) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (slot : Fin 3238) (separate : 8*slot.val ∉ SClean.Links.proposal.links)
    (byte : Nat) (bound : byte < 8) :
    KeptDomain a (a.frames+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) := by
  have outside := SPromote.Scope.direct_slot a.frames 3238 SClean.Links.proposal.links nowrap
    (fun off member => (of_decide_eq_true (List.all_eq_true.mp SShape.Split.Memory.link_bounds off member)).1)
    (fun off member => (of_decide_eq_true (List.all_eq_true.mp SShape.Split.Memory.link_bounds off member)).2) slot separate
  refine ⟨⟨privateFrameRegion lexerS3 a,by simp [SPromote.ShiftedRegions.fixedRegions],?_⟩,outside byte bound⟩
  have slotBound := slot.isLt
  change a.frames.toNat ≤ _ ∧ _ < a.frames.toNat+25904
  rw [BitVec.add_assoc,←BitVec.ofNat_add,
    SPromote.PrivateMemory.byte_toNat a.frames (8*slot.val+byte) 25904 nowrap (by omega)]
  omega

#print axioms source_domain
#print axioms frame_domain
end Layout.Dscan.SlicePR
