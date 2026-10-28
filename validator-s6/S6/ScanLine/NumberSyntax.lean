import S6.ScanLine.DigitLoop

/-!
[observed] Decimal fragments are exact projections of the frozen surface term.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve decimal source control.
-/
namespace S6.ScanLine
open S6.Surface S6.Pilot

def fractionStmt : Surface.Stmt := (decimal[1]?).getD .breakLoop
def fractionTest : Surface.Expr := match fractionStmt with | .branch e _ _ => e | _ => .boolean false
def fractionBody : List Surface.Stmt := match fractionStmt with | .branch _ body _ => body | _ => []
def exponentStmt : Surface.Stmt := (decimal[3]?).getD .breakLoop
def exponentTest : Surface.Expr := match exponentStmt with | .branch e _ _ => e | _ => .boolean false
def exponentBody : List Surface.Stmt := match exponentStmt with | .branch _ body _ => body | _ => []
def signStmt : Surface.Stmt := (exponentBody[1]?).getD .breakLoop
def signTest : Surface.Expr := match signStmt with | .branch e _ _ => e | _ => .boolean false
def exponentDigitsStmt : Surface.Stmt := (exponentBody[2]?).getD .breakLoop
def exponentDigitsTest : Surface.Expr := match exponentDigitsStmt with | .branch e _ _ => e | _ => .boolean false
def numberOverflowStmt : Surface.Stmt := (decimal[4]?).getD .breakLoop

theorem fraction_shape : fractionStmt = .branch fractionTest
    [.addAssign (.local "i") (.num .size 1),digitLoop] [] := rfl
theorem fraction_test_shape : fractionTest = .binary .andThen
    (.binary .andThen (.binary .lt (.binary .add (.var "i") (.num .size 1)) (.var "end"))
      (.binary .eq (.index "b" (.var "i")) (.num .u8 46)))
    (.call "digit" [.index "b" (.binary .add (.var "i") (.num .size 1))]) := rfl

theorem exponent_shape : exponentStmt = .branch exponentTest exponentBody [] := rfl
theorem exponent_test_shape : exponentTest = .binary .andThen condition
    (.group (.binary .orElse (.binary .eq (.index "b" (.var "i")) (.num .u8 101))
      (.binary .eq (.index "b" (.var "i")) (.num .u8 69)))) := rfl
theorem exponent_body_shape : exponentBody = [
    .letMut "j" (.binary .add (.var "i") (.num .size 1)),signStmt,exponentDigitsStmt] := rfl
theorem sign_shape : signStmt = .branch signTest [.addAssign (.local "j") (.num .size 1)] [] := rfl
theorem sign_test_shape : signTest = .binary .andThen (.binary .lt (.var "j") (.var "end"))
    (.group (.binary .orElse (.binary .eq (.index "b" (.var "j")) (.num .u8 43))
      (.binary .eq (.index "b" (.var "j")) (.num .u8 45)))) := rfl
theorem exponent_digits_shape : exponentDigitsStmt = .branch exponentDigitsTest
    [.set (.local "exponent") (.boolean true),
      .set (.local "i") (.binary .add (.var "j") (.num .size 1)),digitLoop] [] := rfl
theorem exponent_digits_test_shape : exponentDigitsTest = .binary .andThen
    (.binary .lt (.var "j") (.var "end")) (.call "digit" [.index "b" (.var "j")]) := rfl
theorem number_overflow_shape : numberOverflowStmt = .branch
    (.binary .andThen (.var "exponent") (.call "number_overflows" [.var "b",.var "begin",.var "i"]))
    [.earlyReturn (.num .u32 3)] [] := rfl
theorem decimal_shape : decimal = [digitLoop,fractionStmt,.letMut "exponent" (.boolean false),
    exponentStmt,numberOverflowStmt,.set (.local "kind") (.num .u32 2)] := rfl

end S6.ScanLine
