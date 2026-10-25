import Validator.Showcase.LexerLeaf.Simple.TrimmedParts
import Validator.Showcase.FragmentV1Rules.Clauses

/-!+[inferred] The written invariants and rank checks at each trimmed-end header.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual annotation timing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

theorem trimmed_invariants_symbolic (a : EntryInput) (begin finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hbegin : begin ≤ cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    clauses (trimmedEnv begin finish cursor) (sourceLengths a) trimmedParts.ann.invariants = .ok none := by
  have hbound : finish ≤ a.n+64 := by omega
  simp (disch := omega) [trimmedParts,LaserFragment.fn_950,trimmedEnv,sourceLengths,clauses,
    Symbolic.eval,Symbolic.read,List.find?,unsigned_le,Value.asBool,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,BEq.beq,u64,Width.bits,Nat.mod_eq_of_lt,hbegin,hfinish,hbound]

theorem trimmed_rankchecks_symbolic (a : EntryInput) (begin finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hbegin : begin ≤ cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    clauses (trimmedEnv begin finish cursor) (sourceLengths a) trimmedParts.ann.rankChecks = .ok none := by
  simp (disch := omega) [trimmedParts,LaserFragment.fn_950,trimmedEnv,sourceLengths,clauses,
    Symbolic.eval,Symbolic.read,List.find?,safe_size_sub,Value.asBool,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,BEq.beq,u64,Width.bits]

theorem trimmed_rank_symbolic (a : EntryInput) (begin finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hbegin : begin ≤ cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    Symbolic.eval (trimmedEnv begin finish cursor) (sourceLengths a) trimmedParts.ann.rank =
      .ok (u64 (cursor-begin)) := by
  simp (disch := omega) [trimmedParts,LaserFragment.fn_950,trimmedEnv,Symbolic.eval,Symbolic.read,List.find?,
    unsigned_sub,ofNat64_sub,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,u64]

  exact ofNat64_sub cursor begin (by omega) hbegin

end Validator.Showcase.FragmentV1.Lexer.Simple
