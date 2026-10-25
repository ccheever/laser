import Validator.Showcase.LexerCore.ScanDecimal.Stable
import Validator.Showcase.LexerCore.ScanNumberSite

/-!
[observed] Projections of the one frozen overflow call and its short-circuit
continuation. Every shape equation is a kernel-checked constructor equality.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact number_overflows call path.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal

def overflowPrep : Stmt := setup overflow
def overflowFirst : Stmt := left overflowPrep
def overflowRest : Stmt := right overflowPrep
def overflowSecond : Stmt := left overflowRest
def overflowLook : Stmt := right overflowRest
def overflowCallArm : Stmt := yes overflowLook
def overflowArgs : Stmt := left overflowCallArm
def overflowTail : Stmt := right overflowCallArm
def overflowCopy : Stmt := right overflowTail

theorem overflow_shape : overflow = .ite overflowPrep (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip := rfl
theorem overflowPrep_shape : overflowPrep = .seq overflowFirst (.seq overflowSecond overflowLook) := rfl
theorem overflowLook_shape : overflowLook = .ite .skip (.local "$shortCircuitLeft202") overflowCallArm .skip := rfl
theorem overflowCallArm_shape : overflowCallArm = .seq overflowArgs (.seq Scan.numberStatement overflowCopy) := rfl

end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
