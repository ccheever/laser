import SDscan.Split.InlineIdent.Origins.Copy
import SDscan.Split.InlineIdent.Origins.Compare
import SDscan.Split.InlineIdent.Origins.RegisterArithmetic
import SDscan.Split.InlineIdent.Origins.Loads
import SDscan.Split.InlineIdent.Origins.Narrow
import SDscan.Split.InlineIdent.Origins.Select
import SDscan.Split.InlineIdent.Origins.Addresses
import SDscan.Split.InlineIdent.Origins.CoreView
import SDscan.Split.InlineIdent.Origins.Forms
import SDscan.Split.InlineIdent.Origins.Bounds

/-! [inferred] The origin transfer's control component follows actual scalar instructions.
-- @ref LLP 0002.003#34-producers — assemble only closed instruction-family semantics.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_cmp_form_bound (source : Reg) (rhs : Arm64.Operand)
    (form : originTransferForm (.addSub .x64 true true 31 source rhs) = true) : source.toNat < 31 := by
  cases rhs with
  | imm value => simpa [originTransferForm,originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback] using form
  | shifted r shift amount =>
    cases shift <;> cases amount <;>
      simpa [originTransferForm,originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback] using form
  | extended r extension amount => simpa [originTransferForm,originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback] using form

theorem origin_store_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (form : originHardwareForm (.memory false size rt rn mode) = true) :
    OriginCoreHolds a host (originTransfer index (.memory false size rt rn mode) facts)
      (Arm64.exec (.memory false size rt rn mode) s) :=
  origin_core_view_sound a host _ _ _ (origin_store_core_view index facts size rt rn mode).symm
    (origin_default_actual_core a host facts s _ holds form)

theorem origin_step_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : FragmentV1Machine.State)
    (holds : facts.Holds a host s) (index : Nat) (instruction : Instr)
    (form : originTransferForm instruction = true) (arithmetic : originArithmeticForm instruction = true)
    (base : s.machine.x 6 = a.frames) (small : a.n+64 < 2^64)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (4*index)) :
    OriginCoreHolds a host (originTransfer index instruction facts) (Arm64.exec instruction s.machine) := by
  have old := origin_core_of_holds a host facts s holds
  have hardware : originHardwareForm instruction = true := (Bool.and_eq_true_iff.mp form).1
  have current := origin_default_actual_core a host facts s.machine instruction old hardware
  unfold originTransfer
  split
  · rename_i _ d source
    exact origin_move_core a host facts s.machine old index d source
  · rename_i _ d immediate amount
    exact origin_movz_core a host facts s.machine old index d immediate amount
  · rename_i _ subtract flags d source amount
    have parts : source.toNat < 31 ∧ (flags = false ∨ (subtract = true ∧ d = 31)) :=
      of_decide_eq_true (Bool.and_eq_true_iff.mp form).2
    cases flags with
    | false => exact origin_add_imm_core a host facts s.machine old index subtract d source amount parts.1 small
    | true =>
      have specifics : subtract = true ∧ d = 31 := by simpa using parts.2
      obtain ⟨rfl,rfl⟩ := specifics
      exact origin_cmp_core a host facts s.machine old index source (.imm amount) parts.1
  · rename_i _ source rhs notImmediate
    have bound := origin_cmp_form_bound source rhs form
    have proved := origin_cmp_core a host facts s.machine old index source rhs bound
    rw [origin_cmp_transfer index facts source rhs bound] at proved
    simp only [bound,↓reduceDIte]
    have literal : (31 : Reg) = 31#5 := rfl
    rw [literal] at proved
    exact proved
  · rename_i _ subtract flags d source operand notCmp
    have parts : source.toNat < 31 ∧ (flags = false ∨ (subtract = true ∧ d = 31)) :=
      of_decide_eq_true (Bool.and_eq_true_iff.mp form).2
    cases flags with
    | false =>
      have proved := origin_add_reg_core a host facts s.machine old index subtract d source operand parts.1 small
      rw [origin_add_reg_transfer] at proved
      exact proved
    | true =>
      have specifics : subtract = true ∧ d = 31 := by simpa using parts.2
      obtain ⟨rfl,rfl⟩ := specifics
      simp_all
  · rename_i _ d source top
    have bits : top = 7 ∨ top = 31 := of_decide_eq_true (Bool.and_eq_true_iff.mp form).2
    exact origin_narrow_core a host facts s.machine old index d source top bits
  · rename_i _ d offset
    exact origin_frame_load_core a host facts s holds index d offset base
  · rename_i _ rt offset
    exact origin_store_core a host facts s.machine old index .x rt 6 (.offset offset) hardware
  · rename_i _ size rt mode notWord
    exact current
  · rename_i _ d rn offset notFrame
    cases known : (originGP facts rn).exact with
    | none => exact current
    | some atom =>
      cases atom <;> try exact current
      rename_i start
      exact origin_indirect_load_computed a host facts s holds d rn offset start known
  · rename_i _ rt rn offset notFrame
    cases known : (originGP facts rn).exact with
    | none => exact current
    | some atom => cases atom <;> exact current
  · rename_i _ offset
    exact origin_call_core a host facts s.machine old index offset pc
  · rename_i _ d offset
    exact origin_adr_core a host facts s.machine old index d offset pc
  · rename_i _ d left right cond
    exact origin_csel_core a host facts s.machine old index d left right cond
  · rename_i _ d cond
    have bound : d.toNat < 31 := of_decide_eq_true (Bool.and_eq_true_iff.mp form).2
    exact origin_csinc_core a host facts s.machine old index d cond bound
  · exact current

#print axioms origin_step_core
end SDscan.Split.InlineIdent
