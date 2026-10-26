import S4Shape.V2.ScanJoint.ColorAcceptMacro

-- @ref LLP 0002.003#118-s4-the-route — finite color count and following-byte acceptance in both actual instruction streams.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem frozen_accept_3_0 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : byteAt a m next ≤ 44) :
    ∃ out, Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom a m)
      LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
      (countOut false begin next finish 3) (acceptPrep false) = .ok (out,.normal) ∧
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

theorem variant_accept_3_0 (a : EntryInput) (m : Mem) (begin next finish : Nat)
    (small : next < 2^64) (bound : next < a.n+64)
    (range : byteAt a m next ≤ 44) :
    ∃ out, Hoare.Symbolic.execControl (atAtom a m)
      shapeScan.locals postKeep Hoare.Symbolic.noLengths
      (countOut true begin next finish 3) (acceptPrep true) = .ok (out,.normal) ∧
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

end S4Shape.V2.ScanJoint.Quoted.Color
