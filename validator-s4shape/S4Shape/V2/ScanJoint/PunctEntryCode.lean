import S4Shape.V2.ScanJoint.IdentDirect
import Validator.Showcase.LexerCore.ScanIdentPunct.NonIdentifier

-- @ref LLP 0002.003#118-s4-the-route — exclude decimal and quoted arms by their actual literal predicates before punctuation.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanSplit.IdentPunct (pickPrep pickYes pickNo)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def afterDigit (variant : Bool) := pickNo (nonIdentifier variant)
def afterQuote (variant : Bool) := pickNo (afterDigit variant)
def afterTemplate (variant : Bool) := pickNo (afterQuote variant)
def punctBody (variant : Bool) := pickNo (afterTemplate variant)
def digitPrep (variant : Bool) := pickPrep (nonIdentifier variant)
def quotePrep (variant : Bool) := pickPrep (afterDigit variant)
def templatePrep (variant : Bool) := pickPrep (afterQuote variant)
def colorPrep (variant : Bool) := pickPrep (afterTemplate variant)
def digitTest (variant : Bool) : Expr := if variant then
  .andThen (.binary .ge .unsigned (.local "c@1484") (.lit (u8 48)))
    (.binary .le .unsigned (.local "c@1484") (.lit (u8 57))) else .local "$shortCircuitResult78"
def quoteTest (variant : Bool) : Expr := if variant then
  .binary .eq .unsigned (.local "c@1484") (.lit (u8 34)) else
  .andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209"))
def templateTest (variant : Bool) : Expr := if variant then
  .binary .eq .unsigned (.local "c@1484") (.lit (u8 96)) else
  .andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256"))
def colorTest (variant : Bool) : Expr := if variant then
  .binary .eq .unsigned (.local "c@1484") (.lit (u8 35)) else
  .andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272"))

theorem digit_shape (variant : Bool) : nonIdentifier variant =
    .ite (digitPrep variant) (digitTest variant) (pickYes (nonIdentifier variant)) (afterDigit variant) := by cases variant <;> rfl
theorem quote_shape (variant : Bool) : afterDigit variant =
    .ite (quotePrep variant) (quoteTest variant) (pickYes (afterDigit variant)) (afterQuote variant) := by cases variant <;> rfl
theorem template_shape (variant : Bool) : afterQuote variant =
    .ite (templatePrep variant) (templateTest variant) (pickYes (afterQuote variant)) (afterTemplate variant) := by cases variant <;> rfl
theorem color_shape (variant : Bool) : afterTemplate variant =
    .ite (colorPrep variant) (colorTest variant) (pickYes (afterTemplate variant)) (punctBody variant) := by cases variant <;> rfl

theorem digit_false_certificate (variant : Bool) (byte : BitVec 8) (digit : digitByte byte.toNat = false) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("c@1484",.bits .w8 byte)]
      (digitPrep variant) = .ok (out,none) ∧
      Symbolic.eval out noLengths (digitTest variant) = .ok (.bool false) := by
  cases variant
  · obtain ⟨out,run,test⟩ := ScanSplit.IdentPunct.digit_false_exec byte digit
    refine ⟨out,?_,test⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.digitPrep
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.digitPrep_shape]) _).trans run
  · refine ⟨[("c@1484",.bits .w8 byte)],rfl,?_⟩
    by_cases lo : 48 ≤ byte.toNat <;> by_cases hi : byte.toNat ≤ 57
    all_goals simp [digitByte,lo,hi] at digit
    all_goals simp [digitTest,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
      byte_ge_eval,byte_le_eval,u8,lo,hi,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem quote_false_certificate (variant : Bool) (byte : BitVec 8) (ne : byte.toNat ≠ 34) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("c@1484",.bits .w8 byte)]
      (quotePrep variant) = .ok (out,none) ∧
      Symbolic.eval out noLengths (quoteTest variant) = .ok (.bool false) := by
  cases variant
  · obtain ⟨out,run,test⟩ := ScanSplit.IdentPunct.quote_false_exec byte ne
    refine ⟨out,?_,test⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.quotePrep
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.quotePrep_shape]) _).trans run
  · refine ⟨[("c@1484",.bits .w8 byte)],rfl,?_⟩
    have neq : byte ≠ 34#8 := fun h => ne (by rw [h]; rfl)
    simp [quoteTest,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,u8,byte_eq_eval,neq,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem template_false_certificate (variant : Bool) (byte : BitVec 8) (ne : byte.toNat ≠ 96) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("c@1484",.bits .w8 byte)]
      (templatePrep variant) = .ok (out,none) ∧
      Symbolic.eval out noLengths (templateTest variant) = .ok (.bool false) := by
  cases variant
  · obtain ⟨out,run,test⟩ := ScanSplit.IdentPunct.template_false_exec byte ne
    refine ⟨out,?_,test⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.templatePrep
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.templatePrep_shape]) _).trans run
  · refine ⟨[("c@1484",.bits .w8 byte)],rfl,?_⟩
    have neq : byte ≠ 96#8 := fun h => ne (by rw [h]; rfl)
    simp [templateTest,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,u8,byte_eq_eval,neq,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem color_false_certificate (variant : Bool) (byte : BitVec 8) (ne : byte.toNat ≠ 35) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("c@1484",.bits .w8 byte)]
      (colorPrep variant) = .ok (out,none) ∧
      Symbolic.eval out noLengths (colorTest variant) = .ok (.bool false) := by
  cases variant
  · obtain ⟨out,run,test⟩ := ScanSplit.IdentPunct.color_false_exec byte ne
    refine ⟨out,?_,test⟩
    exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
      LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.colorPrep
      (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.colorPrep_shape]) _).trans run
  · refine ⟨[("c@1484",.bits .w8 byte)],rfl,?_⟩
    have neq : byte ≠ 35#8 := fun h => ne (by rw [h]; rfl)
    simp [colorTest,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,u8,byte_eq_eval,neq,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms digit_false_certificate
#print axioms quote_false_certificate
#print axioms template_false_certificate
#print axioms color_false_certificate
end S4Shape.V2.ScanJoint.Identifier
