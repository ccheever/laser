import SShape.Split.Safety.Macro03
import SShape.Split.Safety.MacroInterface

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — lift all nine scalar regions to the actual universal macro execution relation.
namespace SShape.Split.Safety.Macro03
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem demand : (Local.live 3967).all (fun q => decide
    (q ≠ 17 ∧ q ≠ 5 ∧ (q = 7 ∨ q ∈ Local.live 3934))) = true := by decide +kernel

theorem flags_dead : 32 ∉ Local.live 3967 := by decide +kernel

theorem sound : MacroSound 3934 3967 := by
  intro run source machine related
  have input := related.values.1 (4 : Fin 31) (by decide +kernel)
  have targetPC : machine.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3896) := by
    have pin : Certificate.point 3934 = 3896 := by decide +kernel
    simpa only [pin] using related.targetPC
  have stopPin : Certificate.point 3967 = 3907 := by decide +kernel
  have selected := in_zone (source.machine.x 4)
  generalize picked : zone (source.machine.x 4) = n at selected
  have carry : ∀ q ∈ Local.live 3967, q ≠ 7 → q ∈ Local.live 3934 := by
    intro q member different
    have fields := of_decide_eq_true (List.all_eq_true.mp demand q member)
    exact fields.2.2.resolve_left different
  match n with
  | 0 =>
    have leftRange : InZone 0 (source.machine.x 4) := selected.2
    have rightRange : InZone 0 (machine.machine.x 4) := by rw [←input]; exact leftRange
    have values : EqualLive (Local.live 3967) (Word.execute (stepCode source0) source).machine (Word.execute target machine).machine := by
      apply macro_values run 3934 3967 7 (stepCode source0) target source machine related flags_dead carry
      · intro physical
        change (Word.execute (stepCode source0) source).machine.x (7 : Fin 31) = (Word.execute target machine).machine.x (7 : Fin 31)
        rw [value0 source leftRange,target_value0 machine rightRange]
      · intro q member different
        have fields := of_decide_eq_true (List.all_eq_true.mp demand q.val member)
        exact ⟨frame0 source q different fields.2.1,target_frame machine q different fields.1⟩
    apply macro_assemble run 3934 3967 source machine related source0 target (by decide +kernel) checked0
      (positions0 run.a.imageBase source related.sourcePC leftRange) emitted0 quiet_source0 quiet_target values
      (final0 run.a.imageBase source related.sourcePC leftRange)
    rw [stopPin]
    exact target_pc run.a.imageBase machine targetPC
  | 1 =>
    have leftRange : InZone 1 (source.machine.x 4) := selected.2
    have rightRange : InZone 1 (machine.machine.x 4) := by rw [←input]; exact leftRange
    have values : EqualLive (Local.live 3967) (Word.execute (stepCode source1) source).machine (Word.execute target machine).machine := by
      apply macro_values run 3934 3967 7 (stepCode source1) target source machine related flags_dead carry
      · intro physical
        change (Word.execute (stepCode source1) source).machine.x (7 : Fin 31) = (Word.execute target machine).machine.x (7 : Fin 31)
        rw [value1 source leftRange,target_value1 machine rightRange]
      · intro q member different
        have fields := of_decide_eq_true (List.all_eq_true.mp demand q.val member)
        exact ⟨frame1 source q different fields.2.1,target_frame machine q different fields.1⟩
    apply macro_assemble run 3934 3967 source machine related source1 target (by decide +kernel) checked1
      (positions1 run.a.imageBase source related.sourcePC leftRange) emitted1 quiet_source1 quiet_target values
      (final1 run.a.imageBase source related.sourcePC leftRange)
    rw [stopPin]
    exact target_pc run.a.imageBase machine targetPC
  | 2 =>
    have leftRange : InZone 2 (source.machine.x 4) := selected.2
    have rightRange : InZone 2 (machine.machine.x 4) := by rw [←input]; exact leftRange
    have values : EqualLive (Local.live 3967) (Word.execute (stepCode source2) source).machine (Word.execute target machine).machine := by
      apply macro_values run 3934 3967 7 (stepCode source2) target source machine related flags_dead carry
      · intro physical
        change (Word.execute (stepCode source2) source).machine.x (7 : Fin 31) = (Word.execute target machine).machine.x (7 : Fin 31)
        rw [value2 source leftRange,target_value2 machine rightRange]
      · intro q member different
        have fields := of_decide_eq_true (List.all_eq_true.mp demand q.val member)
        exact ⟨frame2 source q different fields.2.1,target_frame machine q different fields.1⟩
    apply macro_assemble run 3934 3967 source machine related source2 target (by decide +kernel) checked2
      (positions2 run.a.imageBase source related.sourcePC leftRange) emitted2 quiet_source2 quiet_target values
      (final2 run.a.imageBase source related.sourcePC leftRange)
    rw [stopPin]
    exact target_pc run.a.imageBase machine targetPC
  | 3 =>
    have leftRange : InZone 3 (source.machine.x 4) := selected.2
    have rightRange : InZone 3 (machine.machine.x 4) := by rw [←input]; exact leftRange
    have values : EqualLive (Local.live 3967) (Word.execute (stepCode source3) source).machine (Word.execute target machine).machine := by
      apply macro_values run 3934 3967 7 (stepCode source3) target source machine related flags_dead carry
      · intro physical
        change (Word.execute (stepCode source3) source).machine.x (7 : Fin 31) = (Word.execute target machine).machine.x (7 : Fin 31)
        rw [value3 source leftRange,target_value3 machine rightRange]
      · intro q member different
        have fields := of_decide_eq_true (List.all_eq_true.mp demand q.val member)
        exact ⟨frame3 source q different fields.2.1,target_frame machine q different fields.1⟩
    apply macro_assemble run 3934 3967 source machine related source3 target (by decide +kernel) checked3
      (positions3 run.a.imageBase source related.sourcePC leftRange) emitted3 quiet_source3 quiet_target values
      (final3 run.a.imageBase source related.sourcePC leftRange)
    rw [stopPin]
    exact target_pc run.a.imageBase machine targetPC
  | 4 =>
    have leftRange : InZone 4 (source.machine.x 4) := selected.2
    have rightRange : InZone 4 (machine.machine.x 4) := by rw [←input]; exact leftRange
    have values : EqualLive (Local.live 3967) (Word.execute (stepCode source4) source).machine (Word.execute target machine).machine := by
      apply macro_values run 3934 3967 7 (stepCode source4) target source machine related flags_dead carry
      · intro physical
        change (Word.execute (stepCode source4) source).machine.x (7 : Fin 31) = (Word.execute target machine).machine.x (7 : Fin 31)
        rw [value4 source leftRange,target_value4 machine rightRange]
      · intro q member different
        have fields := of_decide_eq_true (List.all_eq_true.mp demand q.val member)
        exact ⟨frame4 source q different fields.2.1,target_frame machine q different fields.1⟩
    apply macro_assemble run 3934 3967 source machine related source4 target (by decide +kernel) checked4
      (positions4 run.a.imageBase source related.sourcePC leftRange) emitted4 quiet_source4 quiet_target values
      (final4 run.a.imageBase source related.sourcePC leftRange)
    rw [stopPin]
    exact target_pc run.a.imageBase machine targetPC
  | 5 =>
    have leftRange : InZone 5 (source.machine.x 4) := selected.2
    have rightRange : InZone 5 (machine.machine.x 4) := by rw [←input]; exact leftRange
    have values : EqualLive (Local.live 3967) (Word.execute (stepCode source5) source).machine (Word.execute target machine).machine := by
      apply macro_values run 3934 3967 7 (stepCode source5) target source machine related flags_dead carry
      · intro physical
        change (Word.execute (stepCode source5) source).machine.x (7 : Fin 31) = (Word.execute target machine).machine.x (7 : Fin 31)
        rw [value5 source leftRange,target_value5 machine rightRange]
      · intro q member different
        have fields := of_decide_eq_true (List.all_eq_true.mp demand q.val member)
        exact ⟨frame5 source q different fields.2.1,target_frame machine q different fields.1⟩
    apply macro_assemble run 3934 3967 source machine related source5 target (by decide +kernel) checked5
      (positions5 run.a.imageBase source related.sourcePC leftRange) emitted5 quiet_source5 quiet_target values
      (final5 run.a.imageBase source related.sourcePC leftRange)
    rw [stopPin]
    exact target_pc run.a.imageBase machine targetPC
  | 6 =>
    have leftRange : InZone 6 (source.machine.x 4) := selected.2
    have rightRange : InZone 6 (machine.machine.x 4) := by rw [←input]; exact leftRange
    have values : EqualLive (Local.live 3967) (Word.execute (stepCode source6) source).machine (Word.execute target machine).machine := by
      apply macro_values run 3934 3967 7 (stepCode source6) target source machine related flags_dead carry
      · intro physical
        change (Word.execute (stepCode source6) source).machine.x (7 : Fin 31) = (Word.execute target machine).machine.x (7 : Fin 31)
        rw [value6 source leftRange,target_value6 machine rightRange]
      · intro q member different
        have fields := of_decide_eq_true (List.all_eq_true.mp demand q.val member)
        exact ⟨frame6 source q different fields.2.1,target_frame machine q different fields.1⟩
    apply macro_assemble run 3934 3967 source machine related source6 target (by decide +kernel) checked6
      (positions6 run.a.imageBase source related.sourcePC leftRange) emitted6 quiet_source6 quiet_target values
      (final6 run.a.imageBase source related.sourcePC leftRange)
    rw [stopPin]
    exact target_pc run.a.imageBase machine targetPC
  | 7 =>
    have leftRange : InZone 7 (source.machine.x 4) := selected.2
    have rightRange : InZone 7 (machine.machine.x 4) := by rw [←input]; exact leftRange
    have values : EqualLive (Local.live 3967) (Word.execute (stepCode source7) source).machine (Word.execute target machine).machine := by
      apply macro_values run 3934 3967 7 (stepCode source7) target source machine related flags_dead carry
      · intro physical
        change (Word.execute (stepCode source7) source).machine.x (7 : Fin 31) = (Word.execute target machine).machine.x (7 : Fin 31)
        rw [value7 source leftRange,target_value7 machine rightRange]
      · intro q member different
        have fields := of_decide_eq_true (List.all_eq_true.mp demand q.val member)
        exact ⟨frame7 source q different fields.2.1,target_frame machine q different fields.1⟩
    apply macro_assemble run 3934 3967 source machine related source7 target (by decide +kernel) checked7
      (positions7 run.a.imageBase source related.sourcePC leftRange) emitted7 quiet_source7 quiet_target values
      (final7 run.a.imageBase source related.sourcePC leftRange)
    rw [stopPin]
    exact target_pc run.a.imageBase machine targetPC
  | 8 =>
    have leftRange : InZone 8 (source.machine.x 4) := selected.2
    have rightRange : InZone 8 (machine.machine.x 4) := by rw [←input]; exact leftRange
    have values : EqualLive (Local.live 3967) (Word.execute (stepCode source8) source).machine (Word.execute target machine).machine := by
      apply macro_values run 3934 3967 7 (stepCode source8) target source machine related flags_dead carry
      · intro physical
        change (Word.execute (stepCode source8) source).machine.x (7 : Fin 31) = (Word.execute target machine).machine.x (7 : Fin 31)
        rw [value8 source leftRange,target_value8 machine rightRange]
      · intro q member different
        have fields := of_decide_eq_true (List.all_eq_true.mp demand q.val member)
        exact ⟨frame8 source q different fields.2.1,target_frame machine q different fields.1⟩
    apply macro_assemble run 3934 3967 source machine related source8 target (by decide +kernel) checked8
      (positions8 run.a.imageBase source related.sourcePC leftRange) emitted8 quiet_source8 quiet_target values
      (final8 run.a.imageBase source related.sourcePC leftRange)
    rw [stopPin]
    exact target_pc run.a.imageBase machine targetPC
  | n+9 => omega

#print axioms sound
end SShape.Split.Safety.Macro03
