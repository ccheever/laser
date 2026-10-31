import SDscan.Split.InlineIdent.Origins.Edge
import SDscan.Split.InlineIdent.Origins.Computations

/-! [inferred] CMP records a proved snapshot of both compared values.
-- @ref LLP 0002.003#34-producers — cached bounds are attached to the actual flag operands.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_cmp_state (s : Arm64.State) (source : Reg) (rhs : Arm64.Operand) (bound : source.toNat < 31) :
    Arm64.exec (.addSub .x64 true true 31 source rhs) s =
      {s with flags := (Arm64.addWithCarry (s.readX source) (~~~(Arm64.operand s .x64 rhs)) true).2,pc := s.pc+4} := by
  simp [Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX,Arm64.State.readX,bound]

theorem origin_compare_operand_value (s : Arm64.State) (rhs : Arm64.Operand) (operand : OriginOperand)
    (found : originCompareOperand rhs = some operand) : operand.value s = Arm64.operand s .x64 rhs := by
  cases rhs with
  | imm value =>
    have same : OriginOperand.literal value = operand := Option.some.inj found
    subst operand
    rfl
  | shifted r shift amount =>
    cases shift <;> cases amount <;> simp only [originCompareOperand] at found <;> try contradiction
    split at found
    · rename_i bound
      have same : OriginOperand.reg ⟨r.toNat,bound⟩ = operand := Option.some.inj found
      subst operand
      simp [OriginOperand.value,Arm64.operand,Arm64.State.read,Arm64.Width.bits,Arm64.State.readX,Arm64.shift,bound]
    · rename_i bound
      have same : OriginOperand.literal 0 = operand := Option.some.inj found
      subst operand
      simp [OriginOperand.value,Arm64.operand,Arm64.State.read,Arm64.Width.bits,Arm64.State.readX,Arm64.shift,bound]
  | extended r extend amount => simp [originCompareOperand] at found

theorem origin_operand_after_cmp (s : Arm64.State) (source : Reg) (rhs : Arm64.Operand) (operand : OriginOperand) :
    operand.value (Arm64.exec (.addSub .x64 true true 31 source rhs) s) = operand.value s := by
  cases operand with
  | literal value => rfl
  | reg r =>
    simp [OriginOperand.value,Arm64.execAdd,Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX]

theorem origin_cmp_transfer (index : Nat) (facts : OriginState) (source : Reg) (rhs : Arm64.Operand)
    (bound : source.toNat < 31) :
    originTransfer index (.addSub .x64 true true 31 source rhs) facts =
      {originDefault facts (.addSub .x64 true true 31 source rhs) with
        compare := (originCompareOperand rhs).map fun right =>
          ⟨some (.reg ⟨source.toNat,bound⟩),some right,originGP facts source,originOperandFact facts right⟩} := by
  cases rhs <;> simp [originTransfer,originWriteGP,bound]

theorem origin_cmp_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (source : Reg) (rhs : Arm64.Operand)
    (bound : source.toNat < 31) :
    OriginCoreHolds a host (originTransfer index (.addSub .x64 true true 31 source rhs) facts)
      (Arm64.exec (.addSub .x64 true true 31 source rhs) s) := by
  let instruction := Instr.addSub .x64 true true 31 source rhs
  let t := Arm64.exec instruction s
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  rw [origin_cmp_transfer index facts source rhs bound]
  refine ⟨current.1,?_,current.2.2⟩
  intro comparison equal
  cases found : originCompareOperand rhs with
  | none => simp [found] at equal
  | some right =>
    have comparisonEq :
        (⟨some (.reg ⟨source.toNat,bound⟩),some right,originGP facts source,originOperandFact facts right⟩ : OriginCompare) = comparison := by
      simpa only [found,Option.map_some,Option.some.injEq] using equal
    subst comparison
    have sourceRead : s.readX source true = s.readX source := by simp [Arm64.State.readX,bound]
    have operandValue := origin_compare_operand_value s rhs right found
    refine ⟨s.readX source,right.value s,?_,origin_gp_holds a host facts s holds.1 source,?_,?_,?_⟩
    · rw [origin_cmp_state s source rhs bound,operandValue]
    · exact origin_read_operand_holds a host facts s holds.1 right
    · intro op same
      have opEq : OriginOperand.reg ⟨source.toNat,bound⟩ = op := Option.some.inj same
      subst op
      rw [origin_operand_after_cmp]
      simp [OriginOperand.value,Arm64.State.readX,bound]
    · intro op same
      have opEq : right = op := Option.some.inj same
      subst op
      exact origin_operand_after_cmp s source rhs right

#print axioms origin_cmp_core
end SDscan.Split.InlineIdent
