import Validator.Showcase.LexerCore.ScanWhitespace
import Validator.Showcase.LexerCore.ScanAtSites

/-!
[observed] These projections select the comment lookahead arm of the frozen
outer loop, including its guard, call, copied result and comparison.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact comment control-flow subtrees.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Comment

def branch : Stmt := match afterWhite with | .seq branch _ => branch | _ => .skip

def preparation : Stmt := match branch with | .ite prep _ _ _ => prep | _ => .skip

def lookahead : Stmt := match preparation with
  | .seq _ (.seq _ (.seq _ lookahead)) => lookahead
  | _ => .skip

def arm : Stmt := match lookahead with | .ite _ _ yes _ => yes | _ => .skip

def arguments : Stmt := match arm with | .seq args _ => args | _ => .skip

def callTail : Stmt := match arm with | .seq _ tail => tail | _ => .skip

def copyResult : Stmt := match callTail with | .seq (.seq _ copy) _ => copy | _ => .skip

def comparison : Stmt := match callTail with | .seq _ compare => compare | _ => .skip

 theorem arm_shape : arm = .seq arguments (.seq (.seq (lookaheadStatement .comment) copyResult) comparison) := rfl
 theorem arguments_shape : arguments =
    .seq (.seq (.assign "$lhs19" (.local "i@1393")) (.assign "$rhs20" (.lit (u64 1))))
      (.seq (.guard (.safe .add .unsigned (.local "$lhs19") (.local "$rhs20") 0 9007199254740991)
        ⟨"lexer.lsr",68,25,[]⟩ "E_OVERFLOW")
        (.assign "$callArgument21" (.binary .add .unsigned (.local "$lhs19") (.local "$rhs20")))) := rfl
 theorem copy_shape : copyResult = .assign "$equalityLeft23" (.local "$callResult22") := rfl
 theorem comparison_shape : comparison = .seq (.assign "$equalityRight24" (.lit (u8 47)))
    (.assign "$shortCircuitResult18" (.andThen (.lit (.bool true))
      (.binary .eq .unsigned (.local "$equalityLeft23") (.local "$equalityRight24")))) := rfl

#print axioms arm_shape
end Validator.Showcase.FragmentV1.Lexer.Scan.Comment
