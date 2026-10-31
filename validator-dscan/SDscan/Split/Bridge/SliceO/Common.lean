import SDscan.Split.Bridge.Slices
import SDscan.Split.Bridge.IdentifierInitial
import SDscan.Split.InlineIdent.Replay.PureStep
import SDscan.Split.InlineIdent.Replay.ADRValues
import SShape.Split.Safety.FactsSound

/-! [inferred] Ordinary replay bookkeeping uses the same scalar instruction
and the same emitted prefix. No shape-policy theorem is assumed here.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain one encoded path and its interior policies.
-/
namespace SDscan.Split.Bridge.SliceO
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem policy_append (policy : Instr → FragmentV1Machine.State → Prop)
    (left right : List Instr) (state : FragmentV1Machine.State) :
    PolicyPath policy (left++right) state ↔
      PolicyPath policy left state ∧ PolicyPath policy right (Word.execute left state) := by
  induction left generalizing state with
  | nil => simp [PolicyPath,Word.execute]
  | cons instruction rest ih => simp [PolicyPath,Word.execute,ih,and_assoc]

theorem encoded_append (image : Image) (policy : Instr → FragmentV1Machine.State → Prop)
    (left right : List Instr) (state : FragmentV1Machine.State)
    (first : EncodedPath image policy left state)
    (second : EncodedPath image policy right (Word.execute left state)) :
    EncodedPath image policy (left++right) state := by
  exact ⟨(Word.decodes_append ..).mpr ⟨first.decoded,second.decoded⟩,
    (Word.inCode_append ..).mpr ⟨first.inCode,second.inCode⟩,
    (policy_append policy left right state).mpr ⟨first.holds,second.holds⟩⟩

theorem hardware_form (index : Nat) (bound : index < 4359) :
    originHardwareForm (sourceInstruction index) = true := by
  have checked := origin_form_checked index bound
  change originTransferForm (sourceInstruction index) = true at checked
  unfold originTransferForm at checked
  exact (Bool.and_eq_true_iff.mp checked).1

theorem source_effects (instruction : Instr) (form : originHardwareForm instruction = true) :
    ∃ summary uses definitions, SPromote.Static.effects instruction = some summary ∧
      SShape.Split.Values.hardwareEffects instruction = some (uses,definitions) := by
  by_cases call : scalarIsCall instruction = true
  · cases instruction <;> simp only [scalarIsCall] at call <;> try contradiction
    rename_i link off
    cases link <;> simp only at call <;> try contradiction
    exact ⟨_,[],[30],rfl,rfl⟩
  · have someEffect : (SPromote.Static.effects instruction).isSome = true := by
      have parts : SShape.Split.Control.noWriteback instruction = true ∧
          (SPromote.Static.effects instruction).isSome = true := by
        simpa [originHardwareForm,call] using form
      exact parts.2
    cases found : SPromote.Static.effects instruction with
    | none => simp [found] at someEffect
    | some summary =>
      refine ⟨summary,summary.uses.filter (· < 34),summary.definitions.filter (· < 34),rfl,?_⟩
      rw [replay_notcall_hardware instruction (by simpa using call)]
      simp only [STune.Checker.effects,found,Bind.bind,Option.bind_some,Pure.pure]

theorem footprint_transfer (a : EntryInput) (slots : List Nat) (instruction : Instr)
    (summary : SPromote.Static.Effects) (checked : SPromote.Static.effects instruction = some summary)
    (form : originHardwareForm instruction = true)
    (source target : FragmentV1Machine.State)
    (inputs : SPromote.PureSound.EqualInputs summary.uses source.machine target.machine)
    (stack : source.machine.sp = target.machine.sp)
    (footprint : Footprint a slots instruction source) : Footprint a slots instruction target := by
  have addresses (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
      (actual : instruction = .memory load size rt rn mode) :
      (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine rn mode).1 := by
    subst instruction
    have noWriteback : SShape.Split.Control.noWriteback (.memory load size rt rn mode) = true := by
      have parts : SShape.Split.Control.noWriteback (.memory load size rt rn mode) = true ∧
          (SPromote.Static.effects (.memory load size rt rn mode)).isSome = true := by
        simpa [originHardwareForm,scalarIsCall] using form
      exact parts.1
    have plain : STune.Split.Control.plainMode mode := by
      cases mode <;> simp_all [SShape.Split.Control.noWriteback,STune.Split.Control.plainMode]
    exact SShape.Split.Control.address_agree summary.uses source.machine target.machine inputs stack rn mode plain
      (SShape.Split.Control.memory_effect_address load size rt rn mode summary checked)
  have access : Lower.accesses instruction source.machine = Lower.accesses instruction target.machine := by
    cases instruction <;> first | rfl | skip
    case memory load size rt rn mode => simp only [Lower.accesses,addresses load size rt rn mode rfl]
    all_goals simp [originHardwareForm,scalarIsCall,SPromote.Static.effects] at form
  have stores : Arm64.Conformance.stores instruction source.machine = Arm64.Conformance.stores instruction target.machine := by
    cases instruction <;> first | rfl | skip
    case memory load size rt rn mode =>
      cases load with
      | false => simp only [Arm64.Conformance.stores,addresses false size rt rn mode rfl]
      | true => rfl
    all_goals simp [originHardwareForm,scalarIsCall,SPromote.Static.effects] at form
  exact ⟨fun event member => footprint.reads event (access ▸ member),
    fun direct address bytes member => footprint.stores direct address bytes (stores ▸ member)⟩

theorem input_base (c : IdentifierContext) (slots : List Nat) (head : List Instr)
    (target : FragmentV1Machine.State) (related : IdentifierRelated c slots head target) :
    target.entry.input.imageBase = c.old.a.imageBase := by
  rw [related.entry,c.run.entry.canonical,c.input]
  rfl

theorem initial : ∀ (c : IdentifierContext) (slots : List Nat), GoodSlots slots →
    IdentifierRelated c slots [] c.run.target := by
  intro c slots _good
  exact identifier_related_initial c slots

end SDscan.Split.Bridge.SliceO
