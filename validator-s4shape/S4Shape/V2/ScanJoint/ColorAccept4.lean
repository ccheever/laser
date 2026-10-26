import S4Shape.V2.ScanJoint.ColorAccept3Rest

-- @ref LLP 0002.003#118-s4-the-route — finite color count and following-byte acceptance in both actual instruction streams.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem frozen_accept_4_0 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 0 ≤ byteAt a m next ∧ byteAt a m next ≤ 44) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = false := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = true := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_0 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 0 ≤ byteAt a m next ∧ byteAt a m next ≤ 44) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = false := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = true := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_1 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 45 ≤ byteAt a m next ∧ byteAt a m next ≤ 45) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = false := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = true := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = true := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_1 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 45 ≤ byteAt a m next ∧ byteAt a m next ≤ 45) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = false := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = true := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = true := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_2 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 46 ≤ byteAt a m next ∧ byteAt a m next ≤ 47) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = false := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = true := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_2 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 46 ≤ byteAt a m next ∧ byteAt a m next ≤ 47) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = false := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = true := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_3 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 48 ≤ byteAt a m next ∧ byteAt a m next ≤ 57) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = true := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_3 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 48 ≤ byteAt a m next ∧ byteAt a m next ≤ 57) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = true := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_4 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 58 ≤ byteAt a m next ∧ byteAt a m next ≤ 64) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_4 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 58 ≤ byteAt a m next ∧ byteAt a m next ≤ 64) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = false := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_5 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 65 ≤ byteAt a m next ∧ byteAt a m next ≤ 90) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_5 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 65 ≤ byteAt a m next ∧ byteAt a m next ≤ 90) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = true := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_6 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 91 ≤ byteAt a m next ∧ byteAt a m next ≤ 94) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_6 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 91 ≤ byteAt a m next ∧ byteAt a m next ≤ 94) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_7 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 95 ≤ byteAt a m next ∧ byteAt a m next ≤ 95) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = true := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_7 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 95 ≤ byteAt a m next ∧ byteAt a m next ≤ 95) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = true := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_8 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 96 ≤ byteAt a m next ∧ byteAt a m next ≤ 96) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_8 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 96 ≤ byteAt a m next ∧ byteAt a m next ≤ 96) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = false := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_9 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 97 ≤ byteAt a m next ∧ byteAt a m next ≤ 122) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = true := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_9 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 97 ≤ byteAt a m next ∧ byteAt a m next ≤ 122) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool true) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = true := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = true := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem frozen_accept_4_10 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 123 ≤ byteAt a m next ∧ byteAt a m next ≤ 255) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 4) (acceptPrep false) = .ok (out,.normal) ∧
      Hoare.CoreRules.Symbolic.eval out Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = true := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = false := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.CoreRules.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

theorem variant_accept_4_10 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : 123 ≤ byteAt a m next ∧ byteAt a m next ≤ 255) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 4) (acceptPrep true) = .ok (out,.normal) ∧
      Hoare.Symbolic.eval out Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool false) := by
  have byteBound : byteAt a m next < 256 := (m _).isLt
  have p0 : decide (65 ≤ byteAt a m next) = true := by simp; omega
  have p1 : decide (byteAt a m next ≤ 90) = false := by simp; omega
  have p2 : decide (97 ≤ byteAt a m next) = true := by simp; omega
  have p3 : decide (byteAt a m next ≤ 122) = false := by simp; omega
  have p4 : decide (48 ≤ byteAt a m next) = true := by simp; omega
  have p5 : decide (byteAt a m next ≤ 57) = false := by simp; omega
  have p6 : decide (byteAt a m next = 95) = false := by simp; omega
  have p7 : decide (byteAt a m next = 45) = false := by simp; omega
  refine ⟨_,(by change Hoare.Symbolic.execControl _ _ _ _ _ _ = _; joint_color_accept_certificate),?_⟩
  rfl

end S4Shape.V2.ScanJoint.Quoted.Color
