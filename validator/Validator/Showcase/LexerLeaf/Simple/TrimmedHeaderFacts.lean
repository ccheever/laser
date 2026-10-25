import Validator.Showcase.LexerLeaf.Simple.TrimmedChecks
import Validator.Showcase.LexerLeaf.Simple.TrimmedHelpers

/-!+[inferred] Small header certificates and their transfer to arbitrary frames.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — written loop annotations and rank evaluation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def trimmedPrepEnv (begin finish cursor : Nat) : Env :=
  [("$rhs2",u64 begin),("$lhs1",u64 cursor)] ++ trimmedEnv begin finish cursor

theorem trimmed_prep_exec (a : EntryInput) (m : Mem) (begin finish cursor : Nat) :
    trimmedExec a m (trimmedEnv begin finish cursor) trimmedParts.prep =
      .ok (trimmedPrepEnv begin finish cursor,.normal) := rfl

theorem trimmed_prep_cursor (begin finish cursor : Nat) :
    Symbolic.read (trimmedPrepEnv begin finish cursor) "end@5014" = .ok (u64 cursor) := rfl

theorem trimmed_test_symbolic (a : EntryInput) (begin finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hbegin : begin ≤ cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    Symbolic.eval (trimmedPrepEnv begin finish cursor) (sourceLengths a) trimmedParts.cond =
      .ok (.bool (begin < cursor)) := by
  simp (disch := omega) [trimmed_cond_code,trimmedCondCode,trimmedPrepEnv,trimmedEnv,Symbolic.eval,
    Symbolic.read,List.find?,unsigned_gt,u64,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,Width.bits,Nat.mod_eq_of_lt]

theorem trimmed_invariants (facts : TrimmedFrame a begin finish c cursor)
    (hbegin : begin ≤ cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    checkClauses c.frame c.state trimmedParts.ann.invariants = .ok none :=
  clauses_sound (agrees_of_inputs facts.2.2.2) (source_lengths facts.1)
    _ none (trimmed_invariants_symbolic a begin finish cursor facts.1.1.1.1 hbegin hfinish hlimit)

theorem trimmed_rankchecks (facts : TrimmedFrame a begin finish c cursor)
    (hbegin : begin ≤ cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    checkClauses c.frame c.state trimmedParts.ann.rankChecks = .ok none :=
  clauses_sound (agrees_of_inputs facts.2.2.2) (source_lengths facts.1)
    _ none (trimmed_rankchecks_symbolic a begin finish cursor facts.1.1.1.1 hbegin hfinish hlimit)

theorem trimmed_rank_value (facts : TrimmedFrame a begin finish c cursor)
    (hbegin : begin ≤ cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    FragmentV1.eval c.frame c.state trimmedParts.ann.rank = .ok (u64 (cursor-begin)) :=
  eval_sound (agrees_of_inputs facts.2.2.2) (source_lengths facts.1) _ _
    (trimmed_rank_symbolic a begin finish cursor facts.1.1.1.1 hbegin hfinish hlimit)

theorem trimmed_rank_sign (f : Frame) : rankSign f trimmedParts.ann.rank = .ok .unsigned := rfl

def trimmedCurrent (c : Config) : Nat :=
  match c.frame.read c.state "end@5014" with
  | .ok (.bits .w64 value) => value.toNat
  | _ => 0

theorem trimmed_current (facts : TrimmedFrame a begin finish c cursor) (hfinish : cursor ≤ finish)
    (hlimit : finish ≤ a.n) : trimmedCurrent c = cursor := by
  have hn : a.n ≤ 16777214 := facts.1.1.1.1
  simp only [trimmedCurrent,trimmed_input_cursor facts.2.2.2,u64,BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (by omega)

end Validator.Showcase.FragmentV1.Lexer.Simple
