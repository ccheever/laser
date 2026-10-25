import Validator.Lower.FragmentV1.Simulation.Statements.Data.Scratch
import Validator.Lower.FragmentV1.Simulation.Frames.Support

/-!
[inferred] Scalar field addressing is proved for descriptor and pool bases.
The pool displacement is relative to the ADR's actual instruction address.
-- @ref LLP 0002.003#34-producers — execute exactly the resolved field-address recipes.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Certificate Recipe Simulation.Frames
set_option backward.isDefEq.respectTransparency false

def poolAddressCode (layout : Layout) (field : Field) (start offset : Nat) : List Arm64.Instr :=
  addressPrefix layout ++ [.adr false 1 (BitVec.ofInt 64 ((offset : Int)-(start+4*(addressPrefix layout).length)))] ++
    addressSuffix field

theorem addressPrefix_value (layout : Layout) (s : Arm64.State) :
    (Lower.execList (addressPrefix layout) s).x 0 = s.x 0*BitVec.ofNat 64 layout.stride := by
  simp [addressPrefix, mul_correct, compactConstant_value, compactConstant_other]

theorem addressSuffix_value (field : Field) (s : Arm64.State) :
    (Lower.execList (addressSuffix field) s).x 0 = s.x 1+s.x 0+BitVec.ofNat 64 field.offset := by
  simp [addressSuffix, fieldOffsetCode_value, Recipe.add_correct]

theorem poolAddress_value (a : EntryInput) (layout : Layout) (field : Field) (start offset : Nat)
    (s : Arm64.State) (pc : s.pc = a.imageBase+BitVec.ofNat 64 start) :
    (Lower.execList (poolAddressCode layout field start offset) s).x 0 =
      (a.imageBase+BitVec.ofNat 64 offset)+s.x 0*BitVec.ofNat 64 layout.stride+BitVec.ofNat 64 field.offset := by
  let middle := Lower.execList (addressPrefix layout) s
  have address : middle.pc+BitVec.ofInt 64 ((offset : Int)-(start+4*(addressPrefix layout).length)) =
      a.imageBase+BitVec.ofNat 64 offset := by
    rw [show middle.pc = s.pc+BitVec.ofNat 64 (4*(addressPrefix layout).length) from
      linear_pc _ _ (Scratch.addressPrefix layout).linear, pc,
      BitVec.add_assoc a.imageBase (BitVec.ofNat 64 start) (BitVec.ofNat 64 (4*(addressPrefix layout).length)),
      ← BitVec.ofNat_add]
    exact relative_target a.imageBase _ offset
  unfold poolAddressCode
  rw [Lower.execList_append, Lower.execList_append]
  change (Lower.execList (addressSuffix field) (Arm64.exec (.adr false (reg 1) _) middle)).x 0 = _
  rw [addressSuffix_value, adr_correct, write_reg_same, write_reg_other _ 1 0 _ (by decide), address]
  rw [addressPrefix_value]

theorem descriptorAddress_code (layout : Layout) (field : Field) (offset : Nat) :
    addressPrefix layout ++ compactMemoryAt true .x 1 6 offset ++ addressSuffix field =
      fieldAddressFromDescriptor offset layout.stride field.offset := by
  simp only [addressPrefix, addressSuffix, fieldAddressFromDescriptor, List.append_assoc, List.singleton_append]

theorem addressPrefix_safe (layout : Layout) (s : FragmentV1Machine.State) : Word.Safe (addressPrefix layout) s := by
  apply (Word.safe_append _ _ s).mpr
  exact ⟨compactConstant_safe 1 _ s, Word.safe_of_no_access _ _ (by intro i hi state; have same := List.mem_singleton.mp hi; subst i; rfl)⟩

theorem addressSuffix_safe (field : Field) (s : FragmentV1Machine.State) : Word.Safe (addressSuffix field) s := by
  apply (Word.safe_append _ _ s).mpr
  refine ⟨add_safe 0 1 0 s, ?_⟩
  unfold fieldOffsetCode
  split
  · apply (Word.safe_append _ _ _).mpr
    exact ⟨compactConstant_safe 2 _ _, add_safe 0 0 2 _⟩
  · trivial

theorem resolve_poolAddress (stream : Stream image) (layout : Layout) (field : Field)
    (name : Label) (offset start : Nat) (lookup : stream.allLabels.get? name = some offset) :
    resolveItems stream.labels stream.allLabels
      ((addressPrefix layout).map Item.instruction ++ [.adr 1 name] ++ (addressSuffix field).map Item.instruction) start =
      .ok (poolAddressCode layout field start offset) := by
  rw [resolveItems_append, Simulation.Expressions.resolve_instructions]
  simp only [bind, Except.bind]
  rw [resolveItems_append, itemBytes_instructions, resolve_adr _ _ _ _ _ lookup,
    Simulation.Expressions.resolve_instructions]
  rfl

theorem fieldAddress_runs_base (ctx : Context) (name : Name) (layout : Layout) (field : Field)
    (runs : BuildRuns (fieldAddress ctx name layout field)) : BuildRuns (bufferPart ctx name false 1) := by
  unfold fieldAddress at runs
  obtain ⟨_, runs⟩ := buildRuns_tail runs
  obtain ⟨_, runs⟩ := buildRuns_tail runs
  exact buildRuns_head runs

theorem bufferPart_nonprivate (ctx : Context) (name : Name)
    (runs : BuildRuns (bufferPart ctx name false 1)) : name ≠ ctx.program.entry.frameArea := by
  intro same
  obtain ⟨input, value, output, run⟩ := runs
  simp only [bufferPart, same, beq_self_eq_true, ite_true] at run
  cases run

theorem descriptor_runs (ctx : Context) (name : Name)
    (privateName : (name == ctx.program.entry.frameArea) = false)
    (pool : ctx.program.constants.find? (·.name == name) = none)
    (runs : BuildRuns (bufferPart ctx name false 1)) : ∃ home, descriptor ctx.frame name = .ok home := by
  obtain ⟨input, value, output, run⟩ := runs
  simp only [bufferPart, privateName, Bool.false_eq_true, ite_false, pool] at run
  cases selected : descriptor ctx.frame name with
  | error message => rw [selected] at run; cases run
  | ok home => exact ⟨home, rfl⟩

#print axioms poolAddress_value
#print axioms resolve_poolAddress
end Validator.Lower.FragmentV1.Simulation.Statements.Data
