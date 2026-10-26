import S4Shape.V2.RootJoint.ScalarLocal
import S4Shape.V2.RootMemory.RefusalFields

-- @ref LLP 0002.003#118-s4-the-route — finite literal recovery controls and saved-count preparation.
namespace S4Shape.V2.RootJoint.Refusal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def preparation : Stmt := match Stages.recovery with | .ite p _ _ _ => p | _ => .skip

def preparationCode : Stmt :=
Stmt.seq
  (Stmt.skip)
  (Stmt.skip)
theorem preparation_shape : preparation = preparationCode := rfl

def restoreLead : Stmt := left CopyCode.setup

def restoreLeadCode : Stmt :=
Stmt.seq
  (Stmt.skip)
  (Stmt.seq
    (Stmt.assign
      "count@5214"
      (Expr.local "saved_count@6571"))
    (Stmt.skip))
theorem restoreLead_shape : restoreLead = restoreLeadCode := rfl

def restoreRange : Stmt := left (right CopyCode.setup)

def restoreRangeCode : Stmt :=
Stmt.seq
  (Stmt.assign "$rangeEnd273" (Expr.local "count@5214"))
  (Stmt.assign
    "j@8094"
    (Expr.lit
      (Value.bits (Width.w64) 0x0000000000000000#64)))
theorem restoreRange_shape : restoreRange = restoreRangeCode := rfl

def restoreCursor : Stmt := left (right (right CopyCode.setup))

def restoreCursorCode : Stmt :=
Stmt.assign
  "$rangeCursor274"
  (Expr.lit
    (Value.bits (Width.w64) 0x0000000000000000#64))
theorem restoreCursor_shape : restoreCursor = restoreCursorCode := rfl

def depthPart : Stmt := left (right (left CopyCode.refused))

def depthPartCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.ite
      (Stmt.seq
        (Stmt.skip)
        (Stmt.skip))
      (Expr.binary
        (BinOp.gt)
        (Signedness.unsigned)
        (Expr.local "s@5117.seen")
        (Expr.lit
          (Value.bits (Width.w64) 0x0000000000000000#64)))
      (Stmt.assign
        "$ifResult283"
        (Expr.lit
          (Value.bits (Width.w64) 0x0000000000000000#64)))
      (Stmt.assign
        "$ifResult283"
        (Expr.local "saved_depth@6599")))
    (Stmt.skip))
  (Stmt.seq
    (Stmt.assign "s@5117.depth" (Expr.local "$ifResult283"))
    (Stmt.skip))
theorem depthPart_shape : depthPart = depthPartCode := rfl

def incPart : Stmt := left (right (right RefusalFieldCode.other))

def incPartCode : Stmt :=
Stmt.seq
  (Stmt.skip)
  (Stmt.guard
    (Expr.safe
      (BinOp.add)
      (Signedness.unsigned)
      (Expr.local "s@5117.nref")
      (Expr.lit
        (Value.bits (Width.w64) 0x0000000000000001#64))
      0
      9007199254740991)
    { file := "lexer.lsr", line := 303, column := 7, inlineFrames := [] }
    "E_OVERFLOW")
theorem incPart_shape : incPart = incPartCode := rfl

def setRef : Stmt := left (right (right (right RefusalFieldCode.other)))

def setRefCode : Stmt :=
Stmt.assign
  "s@5117.nref"
  (Expr.binary
    (BinOp.add)
    (Signedness.unsigned)
    (Expr.local "s@5117.nref")
    (Expr.lit
      (Value.bits (Width.w64) 0x0000000000000001#64)))
theorem setRef_shape : setRef = setRefCode := rfl

def stopPart : Stmt := right (right (right (right RefusalFieldCode.other)))

def stopPartCode : Stmt :=
Stmt.ite
  (Stmt.seq
    (Stmt.skip)
    (Stmt.skip))
  (Expr.binary
    (BinOp.eq)
    (Signedness.unsigned)
    (Expr.local "s@5117.nref")
    (Expr.lit
      (Value.bits (Width.w64) 0x0000000000000014#64)))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.assign "consumed@5293" (Expr.local "next@5638"))
      (Stmt.breakLoop)))
  (Stmt.skip)
theorem stopPart_shape : stopPart = stopPartCode := rfl

def test : Expr := match Stages.recovery with | .ite _ e _ _ => e | _ => .lit (.bool false)
def stopPrep : Stmt := match stopPart with | .ite p _ _ _ => p | _ => .skip
def stopTest : Expr := match stopPart with | .ite _ e _ _ => e | _ => .lit (.bool false)
def stopBody : Stmt := match stopPart with | .ite _ _ yes _ => yes | _ => .skip

theorem recovery_shape : Stages.recovery = .ite preparation test CopyCode.refused AttributeCode.success := rfl
theorem test_shape : test = .boolNot (.binary .eq .unsigned (.local "refusal@6753") (.lit (u32 0))) := rfl
theorem refused_shape : CopyCode.refused = .seq (.seq CopyCode.setup (.seq depthPart RefusalFieldCode.idPart)) RefusalFieldCode.other := rfl
theorem setup_shape : CopyCode.setup = .seq restoreLead (.seq restoreRange (.seq restoreCursor CopyCode.loop)) := rfl
theorem other_shape : RefusalFieldCode.other = .seq RefusalFieldCode.linePart (.seq RefusalFieldCode.colPart (.seq incPart (.seq setRef stopPart))) := rfl
end S4Shape.V2.RootJoint.Refusal
