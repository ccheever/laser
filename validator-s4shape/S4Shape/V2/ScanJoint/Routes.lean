import S4Shape.V2.ScanJoint.White
import S4Shape.V2.ScanJoint.Comment

-- @ref LLP 0002.003#118-s4-the-route — the three token routes are the only lexical hypotheses of the joint scan replay.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

structure Rows : Prop where
  identifier : EmitRefines → IdentRefines → Route ScanProgress.Identifier
  decimal : EmitRefines → Route ScanProgress.Decimal
  quoted : EmitRefines → Route ScanProgress.Quoted

def Rows.values (rows : Rows) : ScanValues.TokenRows where
  identifier := fun emit ident => (rows.identifier emit ident).values
  decimal := fun emit => (rows.decimal emit).values
  quoted := fun emit => (rows.quoted emit).values

def Rows.memory (rows : Rows) : ScanMemory.RouteReplay.Rows where
  whitespace := whitespace.memory
  comment := comment.memory
  identifier := fun emit ident => (rows.identifier emit ident).memory
  decimal := fun emit => (rows.decimal emit).memory
  quoted := fun emit => (rows.quoted emit).memory

end S4Shape.V2.ScanJoint
