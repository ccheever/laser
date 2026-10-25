import Validator.Showcase.LexerCore.RootRecovery.Setup
import Validator.Showcase.LexerCore.RootRecovery.RefusalModel

/-!
[observed] Projections retain the exact refusal writes and conditional stop.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact refusal subtrees.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare
set_option maxRecDepth 16384

def depthPart : Stmt := left depthAndId
def idPart : Stmt := right depthAndId
def linePart : Stmt := left otherFields
def colPart : Stmt := left (right otherFields)
def incPart : Stmt := left (right (right otherFields))
def setRef : Stmt := left (right (right (right otherFields)))
def stopPart : Stmt := right (right (right (right otherFields)))
def stopPrep : Stmt := match stopPart with | .ite p _ _ _ => p | _ => .skip
def stopTest : Expr := match stopPart with | .ite _ e _ _ => e | _ => .lit (.bool false)
def stopBody : Stmt := match stopPart with | .ite _ _ y _ => y | _ => .skip

theorem depth_id_shape : depthAndId = .seq depthPart idPart := rfl
theorem other_shape : otherFields = .seq linePart (.seq colPart (.seq incPart (.seq setRef stopPart))) := rfl

def restoredDepth (s : LexState) (depth : Nat) : Nat := if s.seen > 0 then 0 else depth
def depthState (s : LexState) (depth : Nat) : LexState := {s with depth := restoredDepth s depth}
def refusalState (s : LexState) (depth : Nat) : LexState := {depthState s depth with nref := s.nref+1}

theorem depthPart_shape : depthPart = (.seq (.seq (.ite (.seq (.assign "$lhs284" (.local "s@5117.seen"))
 (.assign "$rhs285" (.lit (.bits .w64 0)))) (.binary .gt .unsigned (.local "$lhs284") (.local "$rhs285")) (.assign "$ifResult283" (.lit (.bits .w64 0))) (.assign "$ifResult283" (.local "saved_depth@6599")))
 (.assign "$assignmentRhs286" (.local "$ifResult283")))
 (.seq (.assign "s@5117.depth" (.local "$assignmentRhs286"))
 (.assign "$index287" (.local "s@5117.nref")))) := rfl

theorem idPart_shape : idPart = (.seq (.seq (.guard (.binary .lt .unsigned (.local "$index287") (.len "refs")) ⟨"lexer.lsr", 300, 7, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.checkAccess "refs" (.local "$index287") ["id"] true (.guard ⟨"lexer.lsr", 300, 7, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq (.assign "$assignmentRhs288" (.local "refusal@6753"))
 (.store "refs" (.local "$index287") "id" (.local "$assignmentRhs288") (.guard ⟨"lexer.lsr", 300, 7, []⟩ "E_INDEX_OUT_OF_RANGE")))) := rfl

theorem linePart_shape : linePart = (.seq (.seq (.assign "$index289" (.local "s@5117.nref"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index289") (.len "refs")) ⟨"lexer.lsr", 301, 7, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.checkAccess "refs" (.local "$index289") ["line"] true (.guard ⟨"lexer.lsr", 301, 7, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.seq (.assign "$assignmentRhs290" (.local "s@5117.line"))
 (.store "refs" (.local "$index289") "line" (.local "$assignmentRhs290") (.guard ⟨"lexer.lsr", 301, 7, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq (.assign "$index291" (.local "s@5117.nref"))
 (.guard (.binary .lt .unsigned (.local "$index291") (.len "refs")) ⟨"lexer.lsr", 302, 7, []⟩ "E_INDEX_OUT_OF_RANGE")))) := rfl

theorem colPart_shape : colPart = (.seq (.seq (.checkAccess "refs" (.local "$index291") ["col"] true (.guard ⟨"lexer.lsr", 302, 7, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$assignmentRhs292" (.local "bad_col@6782")))
 (.seq (.store "refs" (.local "$index291") "col" (.local "$assignmentRhs292") (.guard ⟨"lexer.lsr", 302, 7, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$compoundPlace293" (.local "s@5117.nref")))) := rfl

theorem incPart_shape : incPart = (.seq (.assign "$assignmentRhs294" (.lit (.bits .w64 1)))
 (.guard (.safe .add .unsigned (.local "$compoundPlace293") (.local "$assignmentRhs294") (0) (9007199254740991)) ⟨"lexer.lsr", 303, 7, []⟩ "E_OVERFLOW")) := rfl

theorem setRef_shape : setRef = (.assign "s@5117.nref" (.binary .add .unsigned (.local "$compoundPlace293") (.local "$assignmentRhs294"))) := rfl

theorem stopPrep_shape : stopPrep = (.seq (.assign "$equalityLeft295" (.local "s@5117.nref"))
 (.assign "$equalityRight296" (.lit (.bits .w64 20)))) := rfl

theorem stopBody_shape : stopBody = (.seq (.assign "$assignmentRhs297" (.local "next@5638"))
 (.seq (.assign "consumed@5293" (.local "$assignmentRhs297"))
 .breakLoop)) := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
