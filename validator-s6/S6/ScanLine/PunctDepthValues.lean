import S6.ScanLine.FieldsUpdate
import S6.ScanLine.Syntax
import Validator.Showcase.LexerCore.ScanIdentPunct.Depth

/-!
[observed] Bracket tests and compound updates are exact source projections.
[inferred] Shared expression rules agree with S3's bracket predicates.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source bracket tests.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s : Scope} {byte : BitVec 8} {layouts : List Layout} {p : Surface.Program}

def punctOpenSource : Surface.Stmt := (punctuation[3]?).getD .breakLoop
def punctCloseSource : Surface.Stmt := (punctuation[4]?).getD .breakLoop
def punctDepthSource : List Surface.Stmt := [punctOpenSource,punctCloseSource]
def punctOpenTest : Surface.Expr := match punctOpenSource with | .branch e _ _ => e | _ => .boolean false
def punctCloseTest : Surface.Expr := match punctCloseSource with | .branch e _ _ => e | _ => .boolean false

theorem punct_open_source_shape : punctOpenSource = .branch punctOpenTest [.addAssign (.field "s" "depth") (.num .size 1)] [] := rfl
theorem punct_close_source_shape : punctCloseSource = .branch punctCloseTest [.subAssign (.field "s" "depth") (.num .size 1)] [] := rfl

theorem size_gt_expr (left : ExprPath layouts p lhs s (Val.nat .size x) s)
    (right : ExprPath layouts p rhs s (Val.nat .size y) s) (hx : x < 2^64) (hy : y < 2^64) :
    ExprPath layouts p (.binary .gt lhs rhs) s (.bool (decide (x > y))) s := by
  apply ExprPath.nat_binary left right rfl rfl hx hy
  simp [checkedBinary,Val.nat,IntTy.signed,IntTy.width,Value.asNat,Width.bits,
    BitVec.toNat_ofNat,Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy,lift,Except.mapError,
    show (IntTy.size != IntTy.size) = false from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem punct_open_test (read : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat)) :
    ExprPath fullLayouts fullProgram punctOpenTest s (.bool (opens byte)) s := by
  have e40 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .u8) (n := 40) (by decide)) (BitVec.isLt byte) (by decide)
  have e91 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .u8) (n := 91) (by decide)) (BitVec.isLt byte) (by decide)
  have e123 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .u8) (n := 123) (by decide)) (BitVec.isLt byte) (by decide)
  have value := ExprPath.orElse (ExprPath.orElse e40 e91) e123
  apply expr_result value
  congr 1
  apply Bool.eq_iff_iff.mpr
  simp [opens,←BitVec.toNat_inj,or_assoc]

theorem punct_close_test (read : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat))
    (depthRead : (do getField (← machineRead s.context s.loans "s") "depth") = .ok (Val.nat .size depth))
    (bound : depth < 2^64) :
    ExprPath fullLayouts fullProgram punctCloseTest s (.bool (closes byte && decide (0 < depth))) s := by
  have e41 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .u8) (n := 41) (by decide)) (BitVec.isLt byte) (by decide)
  have e93 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .u8) (n := 93) (by decide)) (BitVec.isLt byte) (by decide)
  have e125 := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var read)
    (ExprPath.num (k := .u8) (n := 125) (by decide)) (BitVec.isLt byte) (by decide)
  have byteTest := ExprPath.orElse (ExprPath.orElse e41 e93) e125
  have byteTest : ExprPath fullLayouts fullProgram
      (.binary .orElse (.binary .orElse (.binary .eq (.var "c") (.num .u8 41))
        (.binary .eq (.var "c") (.num .u8 93))) (.binary .eq (.var "c") (.num .u8 125))) s (.bool (closes byte)) s := by
    apply expr_result byteTest
    congr 1
    apply Bool.eq_iff_iff.mpr
    simp [closes,←BitVec.toNat_inj,or_assoc]
  exact ExprPath.andThen (ExprPath.group byteTest)
    (size_gt_expr (ExprPath.field depthRead) (ExprPath.num (k := .size) (n := 0) (by decide)) bound (by decide))

end S6.ScanLine
