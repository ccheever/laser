import Layout.Dscan.SlicePR.Domain
import SDscan.Split.Bridge.PolicyAdapters
import SDscan.Split.InlineIdent.Entry

/-! [inferred] Adapted locally from the dscan native policy traversal; its read field now retains Domain.

[inferred] Interior policies for the frozen inline replacement. Source
and descriptor addresses are justified by admission and region separation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain byte provenance at every emitted load.
-/
namespace Layout.Dscan.SlicePR.II
open SDscan SDscan.Split SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem source_public (old : SShape.Run) (offset : Nat) (bound : offset < old.a.n+64) :
    KeptDomain old.a (old.a.source+BitVec.ofNat 64 offset) :=
  source_domain old.a old.memory old.contract old.entry.frameNoWrap offset bound

theorem frame_public (old : SShape.Run) (byte : Nat) (bound : byte < 8) :
    KeptDomain old.a (old.a.frames+BitVec.ofNat 64 (18376+byte)) := by
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    frame_domain old.a old.entry.frameNoWrap ⟨2297,by decide⟩ (by decide +kernel) byte bound

theorem free_footprint (a : EntryInput) (slots : List Nat) (instruction : Instr)
    (free : accessFree instruction = true) (s : FragmentV1Machine.State) :
    NativeFootprint a slots instruction s := by
  have nonstoring : SShape.Split.Control.nonStoring instruction = true := by
    cases instruction <;> first | rfl | contradiction
  refine ⟨?_,?_⟩
  · intro event member
    rw [free_accesses instruction free s.machine] at member
    contradiction
  · intro _ address bytes member
    rw [SShape.Split.Control.nonStoring_stores instruction nonstoring s.machine] at member
    contradiction

theorem free_policy (a : EntryInput) (slots : List Nat) (code : List Instr)
    (s : FragmentV1Machine.State) (checked : code.all accessFree = true) :
    PolicyPath (NativeFootprint a slots) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons instruction rest ih =>
    obtain ⟨first,last⟩ := Bool.and_eq_true_iff.mp checked
    exact ⟨free_footprint a slots instruction first s,ih (Word.exec instruction s) last⟩

theorem load_footprint (a : EntryInput) (slots : List Nat) (size : Size) (rt rn : Reg)
    (mode : Address) (s : FragmentV1Machine.State)
    (domain : ∀ byte, byte < size.bytes →
      KeptDomain a ((Arm64.address s.machine rn mode).1+BitVec.ofNat 64 byte)) :
    NativeFootprint a slots (.memory true size rt rn mode) s := by
  refine ⟨?_,?_⟩
  · intro event member _ byte bound
    have same : event = ⟨true,(Arm64.address s.machine rn mode).1,size.bytes⟩ :=
      List.mem_singleton.mp member
    subst event
    exact domain byte bound
  · intro _ address bytes member
    simp [Arm64.Conformance.stores] at member

theorem load_policy (old : SShape.Run) (slots : List Nat) (s : FragmentV1Machine.State)
    (cursor : Nat) (base : s.machine.x 1 = old.a.source)
    (position : s.machine.x 5 = BitVec.ofNat 64 cursor) (bound : cursor ≤ old.a.n+47) :
    PolicyPath (NativeFootprint old.a slots) loadCode s := by
  let i0 : Instr := .addSub .x64 false false 8 1 (.shifted 5 .lsl 0)
  let i1 : Instr := .memory true .q 0 8 (.offset 0)
  let i2 : Instr := .addSub .x64 false false 17 8 (.imm 1)
  let i3 : Instr := .memory true .q 1 17 (.offset 0)
  change PolicyPath (NativeFootprint old.a slots) [i0,i1,i2,i3] s
  refine ⟨free_footprint _ _ i0 rfl _,?_,free_footprint _ _ i2 rfl _,?_,trivial⟩
  · apply load_footprint
    intro byte byteBound
    have domain := source_public old (cursor+byte) (by change byte < 16 at byteBound; omega)
    simpa [i0,Word.exec,Arm64.execAdd,Arm64.State.read,Arm64.State.write,
      Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,Arm64.operand,Arm64.shift,
      Lower.add_value,Arm64.address,base,position,BitVec.ofNat_add,BitVec.add_assoc,
      show (8 : Fin 31).val = 8 from rfl] using domain
  · apply load_footprint
    intro byte byteBound
    have domain := source_public old (cursor+1+byte) (by change byte < 16 at byteBound; omega)
    simpa [i0,i1,i2,Word.exec,Arm64.execAdd,Arm64.State.read,Arm64.State.write,
      Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,Arm64.operand,Arm64.shift,
      Lower.add_value,Arm64.address,Arm64.execMemory,Arm64.writeback,Arm64.State.writeV,
      base,position,BitVec.ofNat_add,BitVec.add_assoc,
      show (17 : Fin 31).val = 17 from rfl] using domain

theorem block_policy (old : SShape.Run) (slots : List Nat) (s : FragmentV1Machine.State)
    (cursor : Nat) (base : s.machine.x 1 = old.a.source)
    (position : s.machine.x 5 = BitVec.ofNat 64 cursor) (bound : cursor ≤ old.a.n+47) :
    PolicyPath (NativeFootprint old.a slots) blockCode s := by
  rw [blockCode,List.append_assoc,policyPath_append]
  exact ⟨load_policy old slots s cursor base position bound,free_policy _ _ _ _ (by decide +kernel)⟩

theorem zero_policy (old : SShape.Run) (slots : List Nat) (s : FragmentV1Machine.State)
    (cursor : Nat) (base : s.machine.x 1 = old.a.source)
    (position : s.machine.x 5 = BitVec.ofNat 64 cursor) (bound : cursor ≤ old.a.n+47) :
    PolicyPath (NativeFootprint old.a slots) (zeroIndices.map atTarget) s := by
  rw [zero_code,policyPath_append]
  exact ⟨block_policy old slots s cursor base position bound,free_policy _ _ _ _ (by decide +kernel)⟩

theorem hit_policy (old : SShape.Run) (slots : List Nat) (s : FragmentV1Machine.State)
    (cursor : Nat) (base : s.machine.x 1 = old.a.source)
    (position : s.machine.x 5 = BitVec.ofNat 64 cursor) (bound : cursor ≤ old.a.n+47) :
    PolicyPath (NativeFootprint old.a slots) (hitIndices.map atTarget) s := by
  rw [hit_code,policyPath_append]
  exact ⟨block_policy old slots s cursor base position bound,free_policy _ _ _ _ (by decide +kernel)⟩

theorem entry_policy (old : SShape.Run) (slots : List Nat) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = old.a.frames) : PolicyPath (NativeFootprint old.a slots) entryCode s := by
  let first : List Instr := entryCode.take 2
  let load : Instr := .memory true .x 1 6 (.offset 0x47c8)
  have split : entryCode = first++load::setupCode := by decide +kernel
  rw [split,policyPath_append]
  refine ⟨free_policy _ _ _ _ (by decide +kernel),?_,free_policy _ _ _ _ (by decide +kernel)⟩
  apply load_footprint
  intro byte byteBound
  have domain := frame_public old byte byteBound
  simpa [first,entryCode,targetCode,Word.execute,Word.exec,Arm64.execAdd,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX,
    Arm64.operand,Arm64.shift,Arm64.State.readX,Arm64.address,base,
    BitVec.ofNat_add,BitVec.add_assoc] using domain

end Layout.Dscan.SlicePR.II
