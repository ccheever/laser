import SDscan.Split.InlineIdent.Scalar.RegisterFrame
import SPromote.MemoryFrame

/-! [inferred] Scalar scan stores are confined to the private frame.
-- @ref LLP 0002.003#118-s4-the-route — preserve source and padding bytes through real spill instructions.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarPrivateStore : Instr → Bool
  | .memory false .x _ _ (.offset off) => decide (off.toNat+8 ≤ 25904)
  | .memory false .. | .pair false .. => false
  | _ => true

def scalarPrivateBase : Instr → Bool
  | .memory false _ _ base _ => decide (base.toNat = 6)
  | _ => true

def scalarPrivateCheck (instruction : Instr) : Bool :=
  scalarPrivateStore instruction && scalarPrivateBase instruction && scalarFrameCheck ((List.range 31).filter (· != 6)) instruction

def OutsidePrivate (base address : Addr) : Prop :=
  ¬(base.toNat ≤ address.toNat ∧ address.toNat < base.toNat+25904)

theorem scalar_private_store_outside (instruction : Instr) (s : Arm64.State)
    (checked : scalarPrivateStore instruction = true) (baseChecked : scalarPrivateBase instruction = true)
    (base : Addr) (baseEq : s.x 6 = base) (nowrap : base.toNat+25904 ≤ 2^64)
    (address : Addr) (outside : OutsidePrivate base address) :
    ∀ start bytes, (start,bytes) ∈ Arm64.Conformance.stores instruction s →
      ∀ byte, byte < bytes → address ≠ start+BitVec.ofNat 64 byte := by
  cases instruction with
  | memory load size rt rn mode =>
    cases load with
    | true => simp [Arm64.Conformance.stores]
    | false =>
      have rnEq : rn = 6 := BitVec.eq_of_toNat_eq (of_decide_eq_true baseChecked)
      subst rn
      cases size <;> cases mode <;> simp only [scalarPrivateStore] at checked <;> try contradiction
      rename_i offset
      have bound : offset.toNat+8 ≤ 25904 := of_decide_eq_true checked
      intro start bytes member byte small same
      have read6 : s.readX (6 : Reg) true = s.x 6 := rfl
      simp only [Arm64.Conformance.stores,Arm64.address,read6,List.mem_singleton,
        Prod.mk.injEq,Arm64.Size.bytes] at member
      obtain ⟨rfl,rfl⟩ := member
      have numeric : (base+offset+BitVec.ofNat 64 byte).toNat = base.toNat+offset.toNat+byte := by
        have encoded : base+offset+BitVec.ofNat 64 byte = base+BitVec.ofNat 64 (offset.toNat+byte) := by
          simp only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
        rw [encoded,Lower.add_toNat _ _ (by omega)]
        omega
      apply outside
      rw [same,baseEq,numeric]
      omega
  | pair load width rt rt2 rn mode =>
    cases load <;> first | contradiction | simp [Arm64.Conformance.stores]
  | _ => simp [Arm64.Conformance.stores]

theorem scalar_private_frame (code : List Instr) (s : FragmentV1Machine.State)
    (checked : ∀ instruction ∈ code, scalarPrivateCheck instruction = true)
    (base : Addr) (baseEq : s.machine.x 6 = base) (nowrap : base.toNat+25904 ≤ 2^64) :
    ∀ address, OutsidePrivate base address →
      (Word.execute code s).machine.mem address = s.machine.mem address ∧
      (Word.execute code s).initialized address = s.initialized address := by
  induction code generalizing s with
  | nil => intros; exact ⟨rfl,rfl⟩
  | cons instruction rest ih =>
    have current := checked instruction (List.mem_cons_self ..)
    simp only [scalarPrivateCheck,Bool.and_eq_true] at current
    have first := SPromote.MemoryFrame.exec_frame (OutsidePrivate base) instruction s
      (fun address outside => scalar_private_store_outside instruction s.machine current.1.1 current.1.2
        base baseEq nowrap address outside)
    have nextBase : (Word.exec instruction s).machine.x 6 = base := by
      exact (scalar_frame_step _ instruction current.2 s.machine 6 (by decide +kernel)).trans baseEq
    have later := ih (Word.exec instruction s) (fun next member => checked next (List.mem_cons_of_mem instruction member)) nextBase
    intro address outside
    exact ⟨(later address outside).1.trans (first address outside).1,
      (later address outside).2.trans (first address outside).2⟩

theorem source_outside_private (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (index : Nat) (bound : index < a.n+64) :
    OutsidePrivate a.frames (a.source+BitVec.ofNat 64 index) := by
  have disjoint := privateFrameRegion_disjoint contract (Contract.source_member a)
    (by change BufferRole.source ≠ .frames; decide)
  have inside := Hoare.CoreRules.region_offset_contains (Contract.sourceRegion a)
    (Contract.source_noWrap a memory contract) index bound
  dsimp only [Region.Disjoint,privateFrameRegion] at disjoint
  change a.source.toNat ≤ (a.source+BitVec.ofNat 64 index).toNat ∧
    (a.source+BitVec.ofNat 64 index).toNat < a.source.toNat+(a.n+64) at inside
  change ¬(a.frames.toNat ≤ (a.source+BitVec.ofNat 64 index).toNat ∧
    (a.source+BitVec.ofNat 64 index).toNat < a.frames.toNat+25904)
  change a.frames.toNat+25904 ≤ a.source.toNat ∨ a.source.toNat+(a.n+64) ≤ a.frames.toNat at disjoint
  omega

#print axioms scalar_private_frame
#print axioms source_outside_private
end SDscan.Split.InlineIdent
