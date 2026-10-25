import Validator.Showcase.LexerCore.ScanDecimal.Syntax
import Validator.Showcase.FragmentV1Rules.ControlEval
import Validator.Showcase.FragmentV1Rules.ControlRead
import Validator.Showcase.FragmentV1Rules.ByteRead
import Validator.Showcase.FragmentV1Rules.Arithmetic
import Validator.Showcase.LexerCore.SourceFacts

/-!
[inferred] Each certificate checks one concrete frozen preparation or increment.
The generic library supplies their actual safe execution, including byte loads.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — concrete decimal loop equations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def keep : List Name := Scan.scanReadonly ++ ["begin@1610","end@1289","exponent@2293"]
def env (cursor finish : Nat) : Env := [("i@1393",u64 cursor),("end@1289",u64 finish)]
def exec (a : EntryInput) (m : Mem) (e : Env) (s : Stmt) : EvalM (Env × Flow) :=
  execControl (controlReadAtom LaserFragment.fn_934.locals keep (Scan.sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)) LaserFragment.fn_934.locals keep (Scan.sourceLengths a) e s

def admit (a : EntryInput) (m : Mem) (cursor finish : Nat) : Bool :=
  decide (cursor < finish) && digitByte (byteAt a m cursor)

macro "decimal_cert" : tactic => `(tactic| (
  repeat' first
  | control_step
  | solve | simp (disch := omega) [*,env,keep,Scan.scanReadonly,Scan.sourceLengths,
      controlReadAtom,Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,Value.asBool,Value.asNat,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,
      show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,u8,byteFetch,byteAt,bits_beq,
      unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,Nat.mod_eq_of_lt,
      BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq] <;>
      (first | rfl | omega | constructor <;> rfl)
  | solve | rfl))

 theorem prep_certificate (k : Loop) (a : EntryInput) (m : Mem) (cursor finish : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ finish) (hf : finish ≤ a.n) :
    ∃ e, exec a m (env cursor finish) (prep k) = .ok (e,.normal) ∧
      Symbolic.read e (flag k) = .ok (.bool (admit a m cursor finish)) ∧
      Symbolic.read e "i@1393" = .ok (u64 cursor) := by
  classical
  have hindex : cursor < a.n+64 := by omega
  cases k <;>
    by_cases inside : cursor < finish <;>
    by_cases low : 48 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;>
    by_cases high : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 57
  all_goals
    refine ⟨_,(by
      change execControl _ _ _ _ _ _ = _
      decimal_cert),?_,?_⟩
    · simp [*,admit,digitByte,byteAt,Symbolic.read,List.find?,Option.toExcept,flag,env,u64]
    · simp [Symbolic.read,List.find?,Option.toExcept,env,u64]

 theorem body_certificate (k : Loop) (a : EntryInput) (m : Mem) (cursor finish : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor < finish) (hf : finish ≤ a.n) :
    ∃ e, exec a m (env cursor finish) (body k) = .ok (e,.normal) ∧
      Symbolic.read e "i@1393" = .ok (u64 (cursor+1)) := by
  have hsafe := safe_size_add cursor 1 (by omega)
  have hadd : BitVec.ofNat 64 cursor + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor+1) :=
    (BitVec.ofNat_add cursor 1).symm
  cases k <;> refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    decimal_cert),?_⟩
  all_goals simp [Symbolic.read,List.find?,Option.toExcept,env,u64,hadd]

#print axioms prep_certificate
#print axioms body_certificate
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
