import Validator.Showcase.LexerCore.ScanInitialization
import Validator.Showcase.LexerCore.Rules.Arithmetic
import Validator.Showcase.LexerCore.Rules.Clauses
import Validator.Showcase.LexerCore.Rules.LoopSteps

/-!
[inferred] All outer header annotations are evaluated at their real machine
states. In particular, the rank is checked only after the condition is true.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked annotations and independent decreases.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
set_option maxRecDepth 4096
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {c : Config}

 theorem source_length (src : Source a c) :
    eval c.frame c.state (.len "b") = .ok (u64 (a.n+64)) := by
  have hn : a.n ≤ 16777214 := src.1.1.1
  have bound : a.n+64 < 2^64 := by omega
  simp [eval, src.2, bound, Bind.bind, Except.bind, Pure.pure, Except.pure, u64]

 theorem invariant_checks (src : Source a c) (cursor finish : Nat)
    (ordered : cursor ≤ finish) (finishBound : finish ≤ a.n)
    (inputs : Inputs c [("i@1393", u64 cursor), ("end@1289", u64 finish)]) :
    checkClauses c.frame c.state annotation.invariants = .ok none := by
  have hi := inputs ("i@1393", u64 cursor) (by simp)
  have he := inputs ("end@1289", u64 finish) (by simp)
  have hn : a.n ≤ 16777214 := src.1.1.1
  have cur64 : cursor < 2^64 := by omega
  have end64 : finish < 2^64 := by omega
  have len64 : a.n+64 < 2^64 := by omega
  simp [annotation, outer, LaserFragment.fn_934, checkClauses, evalBool, eval, hi, he,
    src.2, len64, u64, unsigned_le .w64, Value.asBool, Width.bits, BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt cur64, Nat.mod_eq_of_lt end64, Nat.mod_eq_of_lt len64,
    ordered, show finish ≤ a.n+64 from by omega,
    Bind.bind, Except.bind, Pure.pure, Except.pure]

 theorem rank_checks (src : Source a c) (cursor finish : Nat)
    (ordered : cursor ≤ finish) (finishBound : finish ≤ a.n)
    (inputs : Inputs c [("i@1393", u64 cursor), ("end@1289", u64 finish)]) :
    checkClauses c.frame c.state annotation.rankChecks = .ok none := by
  have hi := inputs ("i@1393", u64 cursor) (by simp)
  have he := inputs ("end@1289", u64 finish) (by simp)
  have hn : a.n ≤ 16777214 := src.1.1.1
  have safe := safe_size_sub finish cursor ordered (by omega)
  simp [annotation, outer, LaserFragment.fn_934, checkClauses, evalBool, eval, hi, he,
    u64, safe, Value.asBool, Bind.bind, Except.bind, Pure.pure, Except.pure]

 theorem rank_value (src : Source a c) (cursor finish : Nat)
    (ordered : cursor ≤ finish) (finishBound : finish ≤ a.n)
    (inputs : Inputs c [("i@1393", u64 cursor), ("end@1289", u64 finish)]) :
    eval c.frame c.state annotation.rank = .ok (u64 (finish-cursor)) := by
  have hi := inputs ("i@1393", u64 cursor) (by simp)
  have he := inputs ("end@1289", u64 finish) (by simp)
  have hn : a.n ≤ 16777214 := src.1.1.1
  simp [annotation, outer, LaserFragment.fn_934, eval, hi, he, u64, unsigned_sub .w64,
    ofNat64_sub finish cursor (by omega) ordered,
    Bind.bind, Except.bind, Pure.pure, Except.pure]

 theorem rank_sign (c : Config) :
    rankSign c.frame annotation.rank = .ok .unsigned := rfl

#print axioms invariant_checks
#print axioms rank_checks
#print axioms rank_value
#print axioms rank_sign
end Validator.Showcase.FragmentV1.Lexer.Scan
