import SDscan.Split.InlineIdent.Origins.Computations

/-! [inferred] Descriptor and frame loads recover facts from the real memory word.
-- @ref LLP 0002.003#34-producers — no descriptor fact is inferred from source completion alone.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_load_word (s : Arm64.State) (rt rn : Reg) (offset : Addr) :
    Arm64.exec (.memory true .x rt rn (.offset offset)) s =
      {s.writeX rt (s.mem.readLE (s.readX rn true+offset) 8) with pc := s.pc+4} := by
  change {Arm64.execMemory s true .x rt rn (.offset offset) with pc := s.pc+4} = _
  simp [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes]

theorem origin_frame_load_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : FragmentV1Machine.State)
    (holds : facts.Holds a host s) (index : Nat) (d : Reg) (offset : Addr) (base : s.machine.x 6 = a.frames) :
    OriginCoreHolds a host (originTransfer index (.memory true .x d 6 (.offset offset)) facts)
      (Arm64.exec (.memory true .x d 6 (.offset offset)) s.machine) := by
  let instruction := Instr.memory true .x d 6 (.offset offset)
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s.machine instruction (origin_core_of_holds a host facts s holds) form
  apply origin_write_computed a host _ _ current d _
  intro bound
  have word : (Arm64.exec instruction s.machine).x ⟨d.toNat,bound⟩ =
      s.machine.mem.readLE (a.frames+offset) 8 := by
    change (Arm64.exec (.memory true .x d 6 (.offset offset)) s.machine).x ⟨d.toNat,bound⟩ = _
    rw [origin_load_word]
    have read6 : s.machine.readX (6#5) true = s.machine.x 6 := rfl
    simp [Arm64.State.writeX,bound,read6,base]
  rw [word]
  simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using origin_home_holds a host facts s holds offset.toNat

theorem origin_indirect_load_computed (a : EntryInput) (host : Addr) (facts : OriginState) (s : FragmentV1Machine.State)
    (holds : facts.Holds a host s) (d base : Reg) (offset : Addr) (start : Nat)
    (known : (originGP facts base).exact = some (.frame start)) :
    OriginCoreHolds a host
      (originWriteGP (originDefault facts (.memory true .x d base (.offset offset))) d
        (originHome facts (start+offset.toNat)))
      (Arm64.exec (.memory true .x d base (.offset offset)) s.machine) := by
  let instruction := Instr.memory true .x d base (.offset offset)
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have old := origin_core_of_holds a host facts s holds
  have current := origin_default_actual_core a host facts s.machine instruction old form
  apply origin_write_computed a host _ _ current d _
  intro bound
  have baseBound : base.toNat < 31 := by
    by_cases small : base.toNat < 31
    · exact small
    · simp [originGP,small,originLiteral] at known
  have pointer : s.machine.readX base = a.frames+BitVec.ofNat 64 start :=
    (origin_gp_holds a host facts s.machine old.1 base).1 (.frame start) known
  have readBase : s.machine.readX base true = s.machine.readX base := by simp [Arm64.State.readX,baseBound]
  have output : (Arm64.exec instruction s.machine).x ⟨d.toNat,bound⟩ =
      s.machine.mem.readLE (a.frames+BitVec.ofNat 64 (start+offset.toNat)) 8 := by
    change (Arm64.exec (.memory true .x d base (.offset offset)) s.machine).x ⟨d.toNat,bound⟩ = _
    rw [origin_load_word]
    simp [Arm64.State.writeX,bound,readBase,pointer,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
  rw [output]
  exact origin_home_holds a host facts s holds (start+offset.toNat)

#print axioms origin_frame_load_core
end SDscan.Split.InlineIdent
