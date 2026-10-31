import SDscan.Split.Line.ContextData

-- @ref LLP 0002.003#34-producers — interpret context classification as semantic proof constructors.
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

inductive ContextForm : Instr → Prop
  | scalar (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true)
      (summary : SPromote.Static.Effects) (checked : SPromote.Static.effects instruction = some summary) : ContextForm instruction
  | control (instruction : Instr) (eligible : controlOnly instruction = true) : ContextForm instruction
  | neon (instruction : Instr) (eligible : pureNeon instruction = true) : ContextForm instruction
  | adr (page : Bool) (d : Reg) (off : Addr) : ContextForm (.adr page d off)
  | memory (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) (plain : PlainMode mode) :
      ContextForm (.memory load size rt rn mode)

theorem context_form (instruction : Instr) (eligible : contextClass instruction = true) : ContextForm instruction := by
  cases instruction with
  | memory load size rt rn mode => exact .memory load size rt rn mode (plain_mode_sound mode eligible)
  | adr page d off => exact .adr page d off
  | _ =>
    simp only [contextClass,Bool.or_eq_true,Bool.and_eq_true] at eligible
    rcases eligible with ⟨pure,some⟩ | control | neon
    · obtain ⟨summary,checked⟩ := Option.isSome_iff_exists.mp some
      exact .scalar _ pure summary checked
    · exact .control _ control
    · exact .neon _ neon

theorem context_agree (instruction : Instr) (form : ContextForm instruction)
    (beforeKeys afterKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target) (pc : source.pc = target.pc) (stack : source.sp = target.sp)
    (inputs : ∀ key ∈ (effects instruction).1, key ∈ beforeKeys)
    (carry : ∀ key ∈ afterKeys, key ∉ (effects instruction).2 → key ∈ beforeKeys)
    (read : ∀ size rt rn mode, instruction = .memory true size rt rn mode →
      source.mem.readLE (Arm64.address source rn mode).1 size.bytes =
      target.mem.readLE (Arm64.address target rn mode).1 size.bytes) :
    Agree afterKeys (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  cases form with
  | scalar _ eligible summary checked =>
    have summaryEq := pure_effects instruction eligible summary checked
    apply pure_agree instruction eligible summary checked beforeKeys afterKeys source target same stack
    · intro key member
      apply inputs key
      rw [summaryEq]; exact member
    · intro key member absent
      apply carry key member
      rw [summaryEq]; exact absent
    · intro r member
      apply carry (64+r.val) member
      rw [summaryEq]
      intro present
      have small := pure_definition_bound instruction eligible summary checked (64+r.val) present
      omega
  | control _ eligible => exact control_agree instruction eligible beforeKeys afterKeys source target same pc carry
  | neon _ eligible => exact neon_agree instruction eligible beforeKeys afterKeys source target same inputs carry
  | adr page d off => exact adr_agree page d off beforeKeys afterKeys source target same pc carry
  | memory load size rt rn mode plain =>
    apply memory_agree beforeKeys afterKeys source target same stack load size rt rn mode plain inputs carry
    intro loaded
    subst load
    exact read size rt rn mode rfl

theorem linear_pc (instruction : Instr) (ordinary : controlOnly instruction = false) (state : Arm64.State) :
    (Arm64.exec instruction state).pc = state.pc+4 := by
  cases instruction <;> simp only [controlOnly] at ordinary <;> first | rfl | contradiction

theorem context_pc (instruction : Instr) (keys : List Nat) (source target : Arm64.State)
    (same : Agree keys source target) (pc : source.pc = target.pc) (stack : source.sp = target.sp)
    (inputs : ∀ key ∈ (effects instruction).1, key ∈ keys) :
    (Arm64.exec instruction source).pc = (Arm64.exec instruction target).pc := by
  by_cases branch : controlOnly instruction = true
  · exact control_pc instruction branch keys source target same pc stack inputs
  · have ordinary : controlOnly instruction = false := Bool.eq_false_iff.mpr branch
    rw [linear_pc instruction ordinary source,linear_pc instruction ordinary target,pc]

#print axioms context_agree
#print axioms context_pc
end SDscan.Split.Line
