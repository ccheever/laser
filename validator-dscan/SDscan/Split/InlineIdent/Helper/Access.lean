import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Effects
import SDscan.Split.InlineIdent.Prefix

/-! [inferred] Data safety of the actual iteration under the cursor context.
-- @ref LLP 0002.003#118-s4-the-route — both Q loads use ordinary entry read permission.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def SourceReadable (a : EntryInput) (s : FragmentV1Machine.State) : Prop :=
  ∀ offset width, 0 < width → offset+width ≤ a.n+64 →
    AccessAllowed s ⟨true,a.source+BitVec.ofNat 64 offset,width⟩

theorem readable_after (a : EntryInput) (s : FragmentV1Machine.State)
    (code : List Arm64.Instr) (readable : SourceReadable a s) :
    SourceReadable a (Word.execute code s) := by
  intro offset width positive bound
  exact read_after s code _ width (readable offset width positive bound)

theorem target_readable (run : Run 1) (code : List Arm64.Instr) :
    SourceReadable run.a (Word.execute code run.target) :=
  target_prefix_read run code

def accessFree : Arm64.Instr → Bool
  | .memory .. | .pair .. | .literal .. => false
  | _ => true

theorem free_accesses (instruction : Arm64.Instr) (free : accessFree instruction = true)
    (s : Arm64.State) : Lower.accesses instruction s = [] := by
  cases instruction <;> first | rfl | contradiction

theorem free_safe (code : List Arm64.Instr) (s : FragmentV1Machine.State)
    (checked : code.all accessFree = true) : Word.Safe code s := by
  induction code generalizing s with
  | nil => trivial
  | cons instruction rest ih =>
    have first : accessFree instruction = true := (Bool.and_eq_true_iff.mp checked).1
    have tail : rest.all accessFree = true := (Bool.and_eq_true_iff.mp checked).2
    refine ⟨?_,ih (Word.exec instruction s) tail⟩
    intro event member
    rw [free_accesses instruction first s.machine] at member
    contradiction

theorem load_safe (a : EntryInput) (s : FragmentV1Machine.State) (cursor : Nat)
    (readable : SourceReadable a s) (base : s.machine.x 1 = a.source)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor) (bound : cursor ≤ a.n+47) :
    Word.Safe loadCode s := by
  let i0 : Arm64.Instr := .addSub .x64 false false 8 1 (.shifted 11 .lsl 0)
  let i1 : Arm64.Instr := .memory true .q 0 8 (.offset 0)
  let i2 : Arm64.Instr := .addSub .x64 false false 17 8 (.imm 1)
  let i3 : Arm64.Instr := .memory true .q 1 17 (.offset 0)
  change Word.Safe [i0,i1,i2,i3] s
  have read0 := read_after s [i0] _ 16 (readable cursor 16 (by decide) (by omega))
  have read1 := read_after s [i0,i1,i2] _ 16 (readable (cursor+1) 16 (by decide) (by omega))
  refine ⟨by simp [i0,Lower.accesses],?_,by simp [i2,Lower.accesses],?_,trivial⟩
  · intro event member
    simp only [i1,Lower.accesses,List.mem_singleton] at member
    subst event
    simpa [i0,i1,Word.execute,Word.exec,Arm64.execAdd,Arm64.State.read,
      Arm64.State.write,Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,
      Arm64.operand,Arm64.shift,Lower.add_value,Arm64.address,base,position,
      Arm64.Size.bytes,show (8 : Fin 31).val = 8 from rfl] using read0
  · intro event member
    simp only [i3,Lower.accesses,List.mem_singleton] at member
    subst event
    simpa [i0,i1,i2,i3,Word.execute,Word.exec,Arm64.execAdd,Arm64.State.read,
      Arm64.State.write,Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,
      Arm64.operand,Arm64.shift,Lower.add_value,Arm64.address,base,position,
      Arm64.execMemory,Arm64.writeback,Arm64.State.writeV,BitVec.ofNat_add,
      BitVec.add_assoc,Arm64.Size.bytes,show (17 : Fin 31).val = 17 from rfl] using read1

theorem block_safe (a : EntryInput) (s : FragmentV1Machine.State) (cursor : Nat)
    (readable : SourceReadable a s) (base : s.machine.x 1 = a.source)
    (position : s.machine.x 11 = BitVec.ofNat 64 cursor) (bound : cursor ≤ a.n+47) :
    Word.Safe blockCode s := by
  rw [blockCode,List.append_assoc,Word.safe_append]
  refine ⟨load_safe a s cursor readable base position bound,?_⟩
  apply free_safe
  decide +kernel

#print axioms block_safe
end SDscan.Split.InlineIdent.Helper
