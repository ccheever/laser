import SDscan.Split.InlineIdent.Origins.Computations

/-! [inferred] Code origins follow actual ADR and BL values at the checked PC.
-- @ref LLP 0002.003#34-producers — track real return addresses without an ABI call abstraction.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_adr_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (d : Reg) (offset : Addr)
    (pc : s.pc = a.imageBase+BitVec.ofNat 64 (4*index)) :
    OriginCoreHolds a host (originTransfer index (.adr false d offset) facts) (Arm64.exec (.adr false d offset) s) := by
  let instruction := Instr.adr false d offset
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  apply origin_write_computed a host _ _ current d _
  intro bound
  have output : (Arm64.exec instruction s).x ⟨d.toNat,bound⟩ = s.pc+offset := by
    change (s.writeX d (s.pc+offset)).x ⟨d.toNat,bound⟩ = _
    simp [Arm64.State.writeX,bound]
  rw [output,pc,BitVec.add_assoc]
  simpa only [OriginAtom.value,BitVec.ofNat_toNat,BitVec.setWidth_eq] using
    origin_atom_holds a host (.code (BitVec.ofNat 64 (4*index)+offset).toNat)

theorem origin_call_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (offset : Addr)
    (pc : s.pc = a.imageBase+BitVec.ofNat 64 (4*index)) :
    OriginCoreHolds a host (originTransfer index (.branch true offset) facts) (Arm64.exec (.branch true offset) s) := by
  have current := origin_default_actual_core a host facts s (.branch true offset) holds rfl
  apply origin_write_computed a host _ _ current 30 _
  intro bound
  have output : (Arm64.exec (.branch true offset) s).x ⟨(30 : Reg).toNat,bound⟩ = s.pc+4 := by
    change (Arm64.exec (.branch true offset) s).x (30 : Fin 31) = s.pc+4
    simp [Arm64.exec,Arm64.State.writeX,show (30 : Fin 31).val = 30 from rfl]
  rw [output,pc]
  have actual : a.imageBase+BitVec.ofNat 64 (4*index)+4 = a.imageBase+BitVec.ofNat 64 (4*(index+1)) := by
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rw [actual]
  exact origin_atom_holds a host (.code (4*(index+1)))

#print axioms origin_call_core
end SDscan.Split.InlineIdent
