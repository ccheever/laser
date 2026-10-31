import SDscan.Split.InlineIdent.Origins.Hardware
import SDscan.Split.InlineIdent.Origins.CoreWrite
import SDscan.Split.InlineIdent.Origins.Arithmetic

/-! [inferred] Actual immediate arithmetic strengthens the forgotten destination.
-- @ref LLP 0002.003#34-producers — origin transfers are connected to pinned scalar semantics.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_write_computed (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (r : Reg) (fact : OriginFact)
    (value : ∀ bound : r.toNat < 31, fact.Holds a host (s.x ⟨r.toNat,bound⟩)) :
    OriginCoreHolds a host (originWriteGP facts r fact) s := by
  by_cases bound : r.toNat < 31
  · apply origin_write_gp_core a host facts s holds r fact
    simpa only [Arm64.State.readX,bound,↓reduceDIte] using value bound
  · simpa only [originWriteGP,bound,ite_false] using holds

theorem origin_movz_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (d : Reg) (imm : BitVec 16) (amount : Nat) :
    OriginCoreHolds a host (originTransfer index (.moveWide .x64 .movz d imm amount) facts)
      (Arm64.exec (.moveWide .x64 .movz d imm amount) s) := by
  let instruction := Instr.moveWide .x64 .movz d imm amount
  have form : originHardwareForm instruction = true := by simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  apply origin_write_computed a host _ _ current d _
  intro bound
  have output : (Arm64.exec instruction s).x ⟨d.toNat,bound⟩ = imm.setWidth 64 <<< amount := by
    simp [instruction,Arm64.execMoveWide,Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX,bound]
  rw [output]
  simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using
    origin_literal_holds a host ((imm.setWidth 64 <<< amount).toNat) (BitVec.isLt _)

theorem origin_add_imm_computed (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (subtract : Bool) (d source : Reg) (amount : Addr)
    (sourceBound : source.toNat < 31) (bound : a.n+64 < 2^64) :
    OriginCoreHolds a host
      (originWriteGP (originDefault facts (.addSub .x64 subtract false d source (.imm amount))) d
        (if subtract then originSub (originGP facts source) amount.toNat else originAdd (originGP facts source) amount.toNat))
      (Arm64.exec (.addSub .x64 subtract false d source (.imm amount)) s) := by
  let instruction := Instr.addSub .x64 subtract false d source (.imm amount)
  have form : originHardwareForm instruction = true := by simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  apply origin_write_computed a host _ _ current d _
  intro destBound
  have input := origin_gp_holds a host facts s holds.1 source
  have sourceRead : s.readX source true = s.readX source := by simp [Arm64.State.readX,sourceBound]
  cases subtract with
  | false =>
    have output : (Arm64.exec instruction s).x ⟨d.toNat,destBound⟩ = s.readX source+amount := by
      change (Arm64.exec (.addSub .x64 false false d source (.imm amount)) s).x ⟨d.toNat,destBound⟩ = _
      rw [SShape.Split.Values.Asm.add_imm_r]
      simp [Arm64.State.writeX,destBound,sourceRead]

    rw [output]
    change OriginFact.Holds a host (originAdd (originGP facts source) amount.toNat) (s.readX source+amount)
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using
      origin_add_holds a host (s.readX source) (originGP facts source) amount.toNat input bound
  | true =>
    have output : (Arm64.exec instruction s).x ⟨d.toNat,destBound⟩ = s.readX source-amount := by
      change (Arm64.exec (.addSub .x64 true false d source (.imm amount)) s).x ⟨d.toNat,destBound⟩ = _
      rw [SShape.Split.Values.Asm.sub_imm_r]
      simp [Arm64.State.writeX,destBound,sourceRead]

    rw [output]
    change OriginFact.Holds a host (originSub (originGP facts source) amount.toNat) (s.readX source-amount)
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using
      origin_sub_holds a host (s.readX source) (originGP facts source) amount.toNat input

theorem origin_add_imm_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (subtract : Bool) (d source : Reg) (amount : Addr)
    (sourceBound : source.toNat < 31) (bound : a.n+64 < 2^64) :
    OriginCoreHolds a host (originTransfer index (.addSub .x64 subtract false d source (.imm amount)) facts)
      (Arm64.exec (.addSub .x64 subtract false d source (.imm amount)) s) := by
  cases subtract with
  | false => exact origin_add_imm_computed a host facts s holds index false d source amount sourceBound bound
  | true => exact origin_add_imm_computed a host facts s holds index true d source amount sourceBound bound

#print axioms origin_add_imm_core
end SDscan.Split.InlineIdent
