import SDscan.Split.Line.RootModel

-- @ref LLP 0002.003#34-producers — discharge the positive assignments of the exact-value analysis in the ISA model.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem root_assignment (a : EntryInput) (state : Arm64.State) (base : state.x 6 = a.frames)
    (instruction : Instr) (slot ref : Nat) (action : rootAction instruction = some (slot,ref)) :
    slot < 33 ∧ ref ≤ 33 ∧
      rootValue a (Arm64.exec instruction state) slot = rootSourceValue a state ref := by
  unfold rootAction at action
  split at action
  case h_1 =>
    rename_i load rt rn off
    simp only [Bool.and_eq_true,decide_eq_true_eq] at action
    by_cases first : rn.toNat = 6 ∧ off = 18944
    · rw [if_pos first] at action
      have rnSame : rn = 6 := by have numeric := first.1; bv_omega
      have offSame := first.2
      subst rn off
      cases load with
      | false =>
        change some (31,rootRegisterRef rt) = some (slot,ref) at action
        have equal := Option.some.inj action
        have slotSame : slot = 31 := (congrArg Prod.fst equal).symm
        have refSame : ref = rootRegisterRef rt := (congrArg Prod.snd equal).symm
        subst slot ref
        refine ⟨by decide,root_ref_bound rt,?_⟩
        change (Arm64.exec (.memory false .x rt 6 (.offset 18944)) state).mem.readLE
          (a.frames+18944) 8 = rootSourceValue a state (rootRegisterRef rt)
        rw [root_home_store a state rt 18944 base,root_register_value]
      | true =>
        by_cases valid : rt.toNat < 31
        · simp only [valid,↓reduceIte] at action
          have equal := Option.some.inj action
          have slotSame : slot = rt.toNat := (congrArg Prod.fst equal).symm
          have refSame : ref = 31 := (congrArg Prod.snd equal).symm
          subst slot ref
          refine ⟨by omega,by decide,?_⟩
          exact root_home_load a state rt 18944 base valid
        · simp only [valid,↓reduceIte] at action
          contradiction
    · rw [if_neg first] at action
      by_cases second : rn.toNat = 6 ∧ off = 19616
      · rw [if_pos second] at action
        have rnSame : rn = 6 := by have numeric := second.1; bv_omega
        have offSame := second.2
        subst rn off
        cases load with
        | false =>
          change some (32,rootRegisterRef rt) = some (slot,ref) at action
          have equal := Option.some.inj action
          have slotSame : slot = 32 := (congrArg Prod.fst equal).symm
          have refSame : ref = rootRegisterRef rt := (congrArg Prod.snd equal).symm
          subst slot ref
          refine ⟨by decide,root_ref_bound rt,?_⟩
          change (Arm64.exec (.memory false .x rt 6 (.offset 19616)) state).mem.readLE
            (a.frames+19616) 8 = rootSourceValue a state (rootRegisterRef rt)
          rw [root_home_store a state rt 19616 base,root_register_value]
        | true =>
          by_cases valid : rt.toNat < 31
          · simp only [valid,↓reduceIte] at action
            have equal := Option.some.inj action
            have slotSame : slot = rt.toNat := (congrArg Prod.fst equal).symm
            have refSame : ref = 32 := (congrArg Prod.snd equal).symm
            subst slot ref
            refine ⟨by omega,by decide,?_⟩
            exact root_home_load a state rt 19616 base valid
          · simp only [valid,↓reduceIte] at action
            contradiction
      · simp only [second,↓reduceIte] at action
        contradiction
  case h_2 =>
    rename_i rd rn
    by_cases valid : rd.toNat < 31
    · simp only [valid,↓reduceIte] at action
      have equal := Option.some.inj action
      have slotSame : slot = rd.toNat := (congrArg Prod.fst equal).symm
      have refSame : ref = rootRegisterRef rn := (congrArg Prod.snd equal).symm
      subst slot ref
      refine ⟨by omega,root_ref_bound rn,?_⟩
      exact (root_copy_value a state rd rn valid).trans (root_register_value a state rn).symm
    · simp only [valid,↓reduceIte] at action
      contradiction
  case h_3 =>
    rename_i width rd immediate amount
    by_cases zero : immediate = 0
    · simp only [zero,↓reduceIte] at action
      by_cases valid : rd.toNat < 31
      · simp only [valid,↓reduceIte] at action
        have equal := Option.some.inj action
        have slotSame : slot = rd.toNat := (congrArg Prod.fst equal).symm
        have refSame : ref = 33 := (congrArg Prod.snd equal).symm
        subst slot ref immediate
        exact ⟨by omega,by decide,root_move_zero a state width rd amount valid⟩
      · simp only [valid,↓reduceIte] at action
        contradiction
    · simp only [zero,↓reduceIte] at action
      contradiction
  case h_4 => contradiction

#print axioms root_assignment
end SDscan.Split.Line
