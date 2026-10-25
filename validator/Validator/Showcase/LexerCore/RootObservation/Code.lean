import Validator.Showcase.LexerCore.RootSplit.Contracts
import Validator.Showcase.LexerCore.Rules.Pure
import Validator.Showcase.LexerCore.Rules.Arithmetic
import Validator.Showcase.LexerCore.LiveFrame

/-!
[observed] The frozen final subtree only copies scalars and selects the visible
token count. The checked executor stops immediately before the actual return.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized visible output and actual root return.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Observation
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192
set_option linter.unusedSimpArgs false

def keep : List Name :=
  ["n@4773", "tok_cap@4807", "s@5117.ntok", "s@5117.nref", "s@5117.depth",
   "s@5117.line", "s@5117.base", "s@5117.seen", "s@5117.first", "s@5117.second",
   "count@5214", "consumed@5293"]

def env (s : LexState) (consumed : Nat) : Symbolic.Env :=
  [("s@5117.ntok",u64 s.ntok),("s@5117.nref",u64 s.nref),("consumed@5293",u64 consumed)]

def visibleCount (s : LexState) : Nat := if s.nref = 0 then s.ntok else 0

def finalEnv (s : LexState) (consumed : Nat) : Symbolic.Env :=
  [("$recordField340",u64 consumed),("$recordField339",u64 s.nref),
   ("$recordField338",u64 (visibleCount s)),("$ifResult335",u64 (visibleCount s)),
   ("$equalityRight337",u64 0),("$equalityLeft336",u64 s.nref)] ++ env s consumed

theorem return_shape : returnSetup =
  .seq (.seq (.ite (.seq (.assign "$equalityLeft336" (.local "s@5117.nref"))
    (.assign "$equalityRight337" (.lit (u64 0))))
    (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft336") (.local "$equalityRight337")))
    (.assign "$ifResult335" (.local "s@5117.ntok")) (.assign "$ifResult335" (.lit (u64 0))))
    (.assign "$recordField338" (.local "$ifResult335")))
    (.seq (.assign "$recordField339" (.local "s@5117.nref"))
      (.seq (.assign "$recordField340" (.local "consumed@5293"))
        (.ret [.local "$recordField338",.local "$recordField339",.local "$recordField340"]))) := rfl

private theorem decl336 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft336")) =
  some ⟨"$equalityLeft336",.int .w64 .unsigned .size,"$equalityLeft336"⟩ := rfl
private theorem decl337 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight337")) =
  some ⟨"$equalityRight337",.int .w64 .unsigned .size,"$equalityRight337"⟩ := rfl
private theorem decl335 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$ifResult335")) =
  some ⟨"$ifResult335",.int .w64 .unsigned .size,"$ifResult335"⟩ := rfl
private theorem decl338 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$recordField338")) =
  some ⟨"$recordField338",.int .w64 .unsigned .size,"$recordField338"⟩ := rfl
private theorem decl339 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$recordField339")) =
  some ⟨"$recordField339",.int .w64 .unsigned .size,"$recordField339"⟩ := rfl
private theorem decl340 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$recordField340")) =
  some ⟨"$recordField340",.int .w64 .unsigned .size,"$recordField340"⟩ := rfl

theorem setup_exec (s : LexState) (consumed : Nat) (nref : s.nref < 2^64) :
  Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (env s consumed) returnSetup =
    .ok (finalEnv s consumed,some [u64 (visibleCount s),u64 s.nref,u64 consumed]) := by
  have bits : (BitVec.ofNat 64 s.nref = 0#64) ↔ s.nref = 0 := by
    constructor
    · intro h
      have hn := congrArg BitVec.toNat h
      simpa [BitVec.toNat_ofNat,Nat.mod_eq_of_lt nref] using hn
    · intro h; simp [h]
  rw [return_shape]
  simp only [Symbolic.exec,Symbolic.eval,env,Symbolic.read,List.find?,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,decl335,decl336,decl337,decl338,decl339,decl340,
    keep,List.mem_cons,List.not_mem_nil,or_false,Ty.accepts,u64,BEq.beq,instBEqWidth.beq,
    ↓reduceIte,unsigned_eq,bits_beq,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt nref,
    Nat.zero_mod,Value.asBool,Bool.true_and]
  by_cases zero : s.nref = 0 <;>
    simp [zero,bits,finalEnv,visibleCount,env,Symbolic.evalList,Symbolic.eval,Symbolic.read,
      List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64,
      unsigned_eq,bits_beq,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt nref,
      Ty.accepts,Value.asBool,BEq.beq,instBEqWidth.beq,evalBinary,instBEqBinOp.beq,BinOp.ctorIdx,
      instBEqSignedness.beq,Signedness.ctorIdx]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Observation
