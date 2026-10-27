import SInline.RootScalarPath
import SInline.CallerDeclarations
import S4Shape.V2.RootJoint.RangeControl

-- @ref LLP 0002.003#118-s4-the-route — reuse V2's range code and numeric certificates; only the cursor declaration lookup changes under the larger frame.
namespace SInline.RootIndentation.JointRange
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.IndentScan
open S4Shape.V2.RootJoint.Indentation.JointRange

abbrev Code := S4Shape.V2.RootJoint.Indentation.JointRange.Code
abbrev inputsV := S4Shape.V2.RootJoint.Indentation.JointRange.inputsV

theorem rankSignV (v : Code r) (live : LiveFrame inlineRoot c) : rankSign c.frame v.ann.rank = .ok .unsigned := by
  obtain ⟨decl,found,ty⟩ := CallerDeclarations.root r.cursor _ v.cursorDecl
  obtain ⟨binding,lookup,equal⟩ := Hoare.binding_of_decl live.shape found
  simp [v.rank,rankSign,lookup,equal,ty,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms rankSignV
end SInline.RootIndentation.JointRange
