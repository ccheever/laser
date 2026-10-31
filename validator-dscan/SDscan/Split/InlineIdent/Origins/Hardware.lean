import SDscan.Split.InlineIdent.Origins.ControlCore
import SDscan.Split.InlineIdent.Scalar.RegisterFrame
import SPromote.ScalarFrame

/-! [inferred] Actual scalar hardware respects its computed definition set.
-- @ref LLP 0002.003#34-producers — the BL effect is its hardware LR write.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

def originHardwareForm (instruction : Instr) : Bool :=
  if scalarIsCall instruction then true else
  SShape.Split.Control.noWriteback instruction && (SPromote.Static.effects instruction).isSome

theorem origin_hardware_register_frame (instruction : Instr) (form : originHardwareForm instruction = true)
    (s : Arm64.State) (r : Fin 31)
    (absent : r.val ∉ ((SShape.Split.Values.hardwareEffects instruction).getD ([],[])).2) :
    (Arm64.exec instruction s).x r = s.x r := by
  by_cases call : scalarIsCall instruction = true
  · cases instruction <;> simp only [scalarIsCall] at call <;> try contradiction
    rename_i link offset
    cases link <;> simp only at call <;> try contradiction
    have different : r.val ≠ 30 := by
      simpa only [SShape.Split.Values.hardwareEffects,Option.getD_some,List.mem_singleton] using absent
    exact SPromote.SummarySound.register_write_frame s 30 _ false r different
  · have parts : SShape.Split.Control.noWriteback instruction = true ∧
        (SPromote.Static.effects instruction).isSome = true := by simpa [originHardwareForm,call] using form
    have hardware : SShape.Split.Values.hardwareEffects instruction = STune.Checker.effects instruction := by
      cases instruction <;> first | rfl | skip
      rename_i link offset
      cases link <;> first | rfl | contradiction
    rw [hardware] at absent
    cases actual : SPromote.Static.effects instruction with
    | none => simp [actual] at parts
    | some summary =>
      apply SPromote.SummarySound.register_frame instruction summary actual
        (SShape.Split.Control.noWriteback_sound instruction parts.1) s r
      intro member
      apply absent
      simp only [STune.Checker.effects,actual,Bind.bind,Option.bind,Pure.pure,Option.getD_some]
      exact List.mem_filter.mpr ⟨member,by have bound := r.isLt; simp; omega⟩

theorem origin_write_flags (s : Arm64.State) (r : Reg) (value : Addr) (stack : Bool) :
    (s.writeX r value stack).flags = s.flags := by
  unfold Arm64.State.writeX
  split <;> first | rfl | (split <;> rfl)

theorem origin_writeback_flags (s : Arm64.State) (r : Reg) (value : Option Addr) :
    (Arm64.writeback s r value).flags = s.flags := by
  cases value <;> simp [Arm64.writeback,origin_write_flags]

theorem origin_hardware_flags_frame (instruction : Instr) (form : originHardwareForm instruction = true)
    (s : Arm64.State)
    (absent : 32 ∉ ((SShape.Split.Values.hardwareEffects instruction).getD ([],[])).2) :
    (Arm64.exec instruction s).flags = s.flags := by
  by_cases pure : SPromote.PureSound.supported instruction = true
  · have hardware := SShape.Split.Values.pure_hardware instruction pure
    rw [hardware] at absent
    cases actual : SPromote.Static.effects instruction with
    | none => cases instruction <;> simp_all [SPromote.PureSound.supported,SPromote.Static.effects]
    | some summary =>
      apply SPromote.ScalarFrame.flags_frame instruction summary actual pure s
      intro member
      apply absent
      simp only [STune.Checker.effects,actual,Bind.bind,Option.bind,Pure.pure,Option.getD_some]
      exact List.mem_filter.mpr ⟨member,by decide +kernel⟩
  · cases instruction with
    | branch link offset => cases link <;> first | rfl | exact origin_write_flags s 30 _ false
    | branchCond cond offset => rfl
    | compareBranch width nonzero register offset => rfl
    | testBranch nonzero register bit offset => rfl
    | branchReg register returned => rfl
    | adr page r offset => exact origin_write_flags s r _ false
    | memory load size rt rn mode =>
      change (Arm64.execMemory s load size rt rn mode).flags = _
      simp [Arm64.execMemory,origin_writeback_flags]
      all_goals cases load <;> cases size <;> simp [origin_write_flags,Arm64.State.writeV]
    | _ => first
      | exact False.elim (pure rfl)
      | simp [originHardwareForm,scalarIsCall,SPromote.Static.effects] at form

theorem origin_default_actual_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (instruction : Instr) (holds : OriginCoreHolds a host facts s)
    (form : originHardwareForm instruction = true) :
    OriginCoreHolds a host (originDefault facts instruction) (Arm64.exec instruction s) :=
  origin_default_core a host facts s _ instruction holds
    (origin_hardware_register_frame instruction form s) (origin_hardware_flags_frame instruction form s)

#print axioms origin_default_actual_core
end SDscan.Split.InlineIdent
