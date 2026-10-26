import S4Shape.V2.ScanJoint.NondashRouting
import S4Shape.V2.ScanJoint.PunctEntryCode

-- @ref LLP 0002.003#118-s4-the-route — the three quoted branches use literal byte selectors at the same common route checkpoint.
namespace S4Shape.V2.ScanJoint.Quoted
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

inductive Flavor where
  | stringLiteral | template | color
  deriving DecidableEq

def Flavor.byte : Flavor → Nat
  | .stringLiteral => 34
  | .template => 96
  | .color => 35

def arm (variant : Bool) : Flavor → Stmt
  | .stringLiteral => ScanSplit.IdentPunct.pickYes (afterDigit variant)
  | .template => ScanSplit.IdentPunct.pickYes (afterQuote variant)
  | .color => ScanSplit.IdentPunct.pickYes (afterTemplate variant)

theorem quote_true_certificate (variant : Bool) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("c@1484",u8 34)] (quotePrep variant) =
      .ok (out,none) ∧ Symbolic.eval out noLengths (quoteTest variant) = .ok (.bool true) := by
  cases variant <;> exact ⟨_,rfl,rfl⟩

theorem template_true_certificate (variant : Bool) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("c@1484",u8 96)] (templatePrep variant) =
      .ok (out,none) ∧ Symbolic.eval out noLengths (templateTest variant) = .ok (.bool true) := by
  cases variant <;> exact ⟨_,rfl,rfl⟩

theorem color_true_certificate (variant : Bool) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("c@1484",u8 35)] (colorPrep variant) =
      .ok (out,none) ∧ Symbolic.eval out noLengths (colorTest variant) = .ok (.bool true) := by
  cases variant <;> exact ⟨_,rfl,rfl⟩

#print axioms quote_true_certificate
#print axioms template_true_certificate
#print axioms color_true_certificate
end S4Shape.V2.ScanJoint.Quoted
