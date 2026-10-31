import SDscan.Split.InlineIdent.Scalar.AtReturn
import SDscan.Split.InlineIdent.Scalar.WordFrame
import SDscan.Split.InlineIdent.Scalar.Memory

/-! [inferred] A complete active call to the original bounded-byte helper.
-- @ref LLP 0002.003#34-producers — retain only the byte result and caller return origin.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarAtPrologue : List Instr := [atScalarAt 1267]
def scalarAtCall : List Instr := scalarAtPrologue++scalarAtBody++scalarAtReturn

theorem scalar_at_prologue_base (s : Arm64.State) :
    (Lower.execList scalarAtPrologue s).x 6 = s.x 6 := rfl

theorem scalar_at_body_mem (s : Arm64.State) :
    (Lower.execList scalarAtBody s).mem = s.mem := by
  exact scalar_nonstoring_memory scalarAtBody s (by decide +kernel)

theorem scalar_at_prologue_link (s : Arm64.State) :
    (Lower.execList scalarAtPrologue s).mem.readLE (s.x 6+0xaf8) 8 = s.x 30 := by
  simp [scalarAtPrologue,atScalarAt,scalarAtCode,Lower.execList_cons,Lower.execList_nil,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.readX,readLE_writeLE]

theorem scalar_at_body_ten (s : Arm64.State) :
    (Lower.execList scalarAtBody s).x 10 =
      (s.mem (s.mem.readLE (s.x 6+0x8e0) 8+s.mem.readLE (s.x 6+0x8b0) 8)).setWidth 64 := by
  simp [scalarAtBody,scalarAtBodyIndices,atScalarAt,scalarAtCode,
    Lower.execList_cons,Lower.execList_nil,Arm64.execMemory,Arm64.address,Arm64.writeback,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.readX,Arm64.State.writeX,Arm64.operand,Arm64.shift,Arm64.extend,
    Arm64.execLogical,Arm64.Size.bytes,scalar_read_one,
    show (10 : Fin 31).val = 10 from rfl]

theorem scalar_at_call_base (s : Arm64.State) :
    (Lower.execList scalarAtCall s).x 6 = s.x 6 := by
  have checked : scalarAtCall.all (scalarFrameCheck [0,1,9,10,12,30]) = true := by decide +kernel
  exact scalar_frame_list _ _ (List.all_eq_true.mp checked) s 6 (by decide +kernel)

theorem scalar_at_body_base (s : Arm64.State) :
    (Lower.execList scalarAtBody s).x 6 = s.x 6 := by
  have checked : scalarAtBody.all (scalarFrameCheck [0,1,9,10,12]) = true := by decide +kernel
  exact scalar_frame_list _ _ (List.all_eq_true.mp checked) s 6 (by decide +kernel)

theorem scalar_at_prologue_word (s : Arm64.State) (home : Nat)
    (nowrap : (s.x 6).toNat+25904 ≤ 2^64) (checked : scalarAtPrologue.all (scalarWordCheck home) = true) :
    (Lower.execList scalarAtPrologue s).mem.readLE (s.x 6+BitVec.ofNat 64 home) 8 =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 home) 8 :=
  scalar_word_frame home _ s (List.all_eq_true.mp checked) _ rfl nowrap

theorem scalar_at_call_pc (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarAtCall s).pc = s.x 30 := by
  rw [scalarAtCall,Lower.execList_append,Lower.execList_append,scalar_at_return_pc]
  · rw [scalar_at_body_base,scalar_at_prologue_base,scalar_at_body_mem,scalar_at_prologue_link]
  · rw [scalar_at_body_base,scalar_at_prologue_base]
    exact nowrap

theorem scalar_at_call_result (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (outside : OutsidePrivate (s.x 6)
      (s.mem.readLE (s.x 6+0x8e0) 8+s.mem.readLE (s.x 6+0x8b0) 8)) :
    (Lower.execList scalarAtCall s).mem.readLE (s.x 6+0x8f0) 8 =
      (s.mem (s.mem.readLE (s.x 6+0x8e0) 8+s.mem.readLE (s.x 6+0x8b0) 8)).setWidth 64 := by
  have result := scalar_at_return_result (Lower.execList scalarAtBody (Lower.execList scalarAtPrologue s))
  rw [scalar_at_body_base,scalar_at_prologue_base] at result
  have source : (Lower.execList scalarAtPrologue s).mem.readLE (s.x 6+0x8e0) 8 = s.mem.readLE (s.x 6+0x8e0) 8 :=
    scalar_at_prologue_word s 0x8e0 nowrap (by decide +kernel)
  have index : (Lower.execList scalarAtPrologue s).mem.readLE (s.x 6+0x8b0) 8 = s.mem.readLE (s.x 6+0x8b0) 8 :=
    scalar_at_prologue_word s 0x8b0 nowrap (by decide +kernel)
  rw [scalarAtCall,Lower.execList_append,Lower.execList_append,result,scalar_at_body_ten,
    scalar_at_prologue_base,source,index]
  congr 1
  exact scalar_private_memory scalarAtPrologue s (by decide +kernel) _ rfl nowrap _ outside

#print axioms scalar_at_call_result

#print axioms scalar_at_call_pc
end SDscan.Split.InlineIdent
