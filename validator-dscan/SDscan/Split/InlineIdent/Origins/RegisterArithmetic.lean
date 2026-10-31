import SDscan.Split.InlineIdent.Origins.Computations

/-! [inferred] A proved literal register operand supports the same bounded arithmetic.
-- @ref LLP 0002.003#34-producers — use the exact runtime operand before applying cursor bounds.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_add_operand_eq (s : Arm64.State) (subtract flags : Bool) (d source : Reg)
    (left right : Arm64.Operand) (sourceBound : source.toNat < 31) (destBound : d.toNat < 31) (same : Arm64.operand s .x64 left = Arm64.operand s .x64 right) :
    Arm64.exec (.addSub .x64 subtract flags d source left) s =
      Arm64.exec (.addSub .x64 subtract flags d source right) s := by
  change {Arm64.execAdd s .x64 subtract flags d source left with pc := s.pc+4} =
    {Arm64.execAdd s .x64 subtract flags d source right with pc := s.pc+4}
  unfold Arm64.execAdd
  have sourceRead : ∀ stack, s.read .x64 source stack = s.read .x64 source false := by
    intro stack
    simp [Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,sourceBound]
  have destWrite : ∀ (value : Addr) stack, s.write .x64 d value stack = s.write .x64 d value false := by
    intro value stack
    simp [Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX,destBound]
  simp only [sourceRead,destWrite]
  rw [same]

theorem origin_add_immediate_value (s : Arm64.State) (subtract : Bool) (d source : Reg) (amount : Addr)
    (sourceBound : source.toNat < 31) (destBound : d.toNat < 31) :
    (Arm64.exec (.addSub .x64 subtract false d source (.imm amount)) s).x ⟨d.toNat,destBound⟩ =
      if subtract then s.readX source-amount else s.readX source+amount := by
  have read : s.readX source true = s.readX source := by simp [Arm64.State.readX,sourceBound]
  cases subtract with
  | false => rw [SShape.Split.Values.Asm.add_imm_r]; simp [Arm64.State.writeX,destBound,read]
  | true => rw [SShape.Split.Values.Asm.sub_imm_r]; simp [Arm64.State.writeX,destBound,read]

theorem origin_add_reg_literal_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (subtract : Bool) (d source operand : Reg) (amount : Nat)
    (known : (originGP facts operand).exact = some (.literal amount))
    (sourceBound : source.toNat < 31) (inputBound : a.n+64 < 2^64) :
    OriginCoreHolds a host
      (originWriteGP (originDefault facts (.addSub .x64 subtract false d source (.shifted operand .lsl 0))) d
        (if subtract then originSub (originGP facts source) amount else originAdd (originGP facts source) amount))
      (Arm64.exec (.addSub .x64 subtract false d source (.shifted operand .lsl 0)) s) := by
  let instruction := Instr.addSub .x64 subtract false d source (.shifted operand .lsl 0)
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  apply origin_write_computed a host _ _ current d _
  intro bound
  have literal : s.readX operand = BitVec.ofNat 64 amount :=
    (origin_gp_holds a host facts s holds.1 operand).1 (.literal amount) known
  have equivalent := origin_add_operand_eq s subtract false d source (.shifted operand .lsl 0) (.imm (BitVec.ofNat 64 amount)) sourceBound bound (by
    simp [Arm64.operand,Arm64.State.read,Arm64.Width.bits,Arm64.shift,literal,BitVec.shiftLeft_zero])
  rw [equivalent,origin_add_immediate_value s subtract d source _ sourceBound bound]
  cases subtract with
  | false =>
    change OriginFact.Holds a host (originAdd (originGP facts source) amount) (s.readX source+BitVec.ofNat 64 amount)
    exact origin_add_holds a host (s.readX source) (originGP facts source) amount
      (origin_gp_holds a host facts s holds.1 source) inputBound
  | true =>
    change OriginFact.Holds a host (originSub (originGP facts source) amount) (s.readX source-BitVec.ofNat 64 amount)
    exact origin_sub_holds a host (s.readX source) (originGP facts source) amount
      (origin_gp_holds a host facts s holds.1 source)

theorem origin_add_reg_transfer (index : Nat) (facts : OriginState) (subtract : Bool) (d source operand : Reg) :
    originTransfer index (.addSub .x64 subtract false d source (.shifted operand .lsl 0)) facts =
      match (originGP facts operand).exact with
      | some (.literal amount) => originWriteGP (originDefault facts (.addSub .x64 subtract false d source (.shifted operand .lsl 0))) d
          (if subtract then originSub (originGP facts source) amount else originAdd (originGP facts source) amount)
      | _ => originDefault facts (.addSub .x64 subtract false d source (.shifted operand .lsl 0)) := by
  cases subtract <;> rfl

theorem origin_add_reg_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (subtract : Bool) (d source operand : Reg)
    (sourceBound : source.toNat < 31) (inputBound : a.n+64 < 2^64) :
    OriginCoreHolds a host (originTransfer index (.addSub .x64 subtract false d source (.shifted operand .lsl 0)) facts)
      (Arm64.exec (.addSub .x64 subtract false d source (.shifted operand .lsl 0)) s) := by
  let instruction := Instr.addSub .x64 subtract false d source (.shifted operand .lsl 0)
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  rw [origin_add_reg_transfer]
  cases known : (originGP facts operand).exact with
  | none => exact current
  | some atom =>
    cases atom <;> try exact current
    rename_i amount
    exact origin_add_reg_literal_core a host facts s holds subtract d source operand amount known sourceBound inputBound

#print axioms origin_add_reg_core

#print axioms origin_add_reg_literal_core
end SDscan.Split.InlineIdent
