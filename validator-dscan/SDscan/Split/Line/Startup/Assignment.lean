import SDscan.Split.Line.Startup.ISA

-- @ref LLP 0002.003#34-producers — supply semantic evidence for every checked startup assignment.
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem assignment (a : EntryInput) (r : RootRow) (s : Arm64.State) (base : s.x 6 = a.frames)
    (held : Holds a r s) (instruction : Instr) (slot ref : Nat)
    (assigned : action r instruction = some (slot,ref)) :
    slot < 33 ∧ ref ≤ 34 ∧ value a (Arm64.exec instruction s) slot = sourceValue a s ref := by
  unfold action at assigned
  dsimp only at assigned
  split at assigned
  case h_1 =>
    rename_i load rt off
    by_cases first : off = 19664
    · rw [if_pos first] at assigned
      subst off
      cases load with
      | true =>
        apply dst_assignment a s _ rt 31 slot ref assigned (by decide)
        intro physical
        rw [value_gp a _ rt physical]
        exact root_home_load a s rt 19664 base physical
      | false =>
        obtain ⟨slotSame,refSame⟩ := Prod.mk.inj (Option.some.inj assigned)
        rw [←slotSame,←refSame]
        refine ⟨by decide,by have := root_ref_bound rt; omega,?_⟩
        change (Arm64.exec (.memory false .x rt 6 (.offset 19664)) s).mem.readLE (a.frames+19664) 8 = _
        rw [root_home_store a s rt 19664 base,read_value]
    · rw [if_neg first] at assigned
      by_cases second : off = 19720
      · rw [if_pos second] at assigned
        subst off
        cases load with
        | true =>
          apply dst_assignment a s _ rt 32 slot ref assigned (by decide)
          intro physical
          rw [value_gp a _ rt physical]
          exact root_home_load a s rt 19720 base physical
        | false =>
          obtain ⟨slotSame,refSame⟩ := Prod.mk.inj (Option.some.inj assigned)
          rw [←slotSame,←refSame]
          refine ⟨by decide,by have := root_ref_bound rt; omega,?_⟩
          change (Arm64.exec (.memory false .x rt 6 (.offset 19720)) s).mem.readLE (a.frames+19720) 8 = _
          rw [root_home_store a s rt 19720 base,read_value]
      · rw [if_neg second] at assigned
        contradiction
  case h_2 =>
    rename_i rd rn
    apply dst_assignment a s _ rd (rootRegisterRef rn) slot ref assigned (by have := root_ref_bound rn; omega)
    intro physical
    rw [value_gp a _ rd physical]
    exact (root_copy_value a s rd rn physical).trans (read_value a s rn).symm
  case h_3 =>
    rename_i width rd amount
    apply dst_assignment a s _ rd 33 slot ref assigned (by decide)
    intro physical
    rw [value_gp a _ rd physical]
    exact root_move_zero a s width rd amount physical
  case h_4 =>
    rename_i rd rn
    by_cases zero : (rootRead r rn).getLsbD 3 = true
    · rw [if_pos zero] at assigned
      apply dst_assignment a s _ rd 33 slot ref assigned (by decide)
      intro physical
      exact bitfield_zero a s rd rn physical (read_zero a r s held rn zero)
    · rw [if_neg zero] at assigned
      contradiction
  case h_5 =>
    rename_i rd rn rm
    by_cases right : (rootRead r rm).getLsbD 3 = true
    · rw [if_pos right] at assigned
      apply dst_assignment a s _ rd (rootRegisterRef rn) slot ref assigned (by have := root_ref_bound rn; omega)
      intro physical
      rw [add_right_zero a s rd rn rm physical (read_zero a r s held rm right),read_value]
    · rw [if_neg right] at assigned
      by_cases left : (rootRead r rn).getLsbD 3 = true
      · rw [if_pos left] at assigned
        apply dst_assignment a s _ rd (rootRegisterRef rm) slot ref assigned (by have := root_ref_bound rm; omega)
        intro physical
        rw [add_left_zero a s rd rn rm physical (read_zero a r s held rn left),read_value]
      · rw [if_neg left] at assigned
        contradiction
  case h_6 =>
    rename_i rd rn
    by_cases scratch : (rootRead r rn).getLsbD 1 = true
    · rw [if_pos scratch] at assigned
      apply dst_assignment a s _ rd 34 slot ref assigned (by decide)
      intro physical
      have sourcePhysical : rn.toNat < 31 := by
        by_cases valid : rn.toNat < 31
        · exact valid
        · simp +decide [rootRead,valid] at scratch
      exact add_eight a s rd rn physical sourcePhysical (read_scratch a r s held rn scratch)
    · rw [if_neg scratch] at assigned
      contradiction
  case h_7 => contradiction

#print axioms assignment
end SDscan.Split.Line.Startup
