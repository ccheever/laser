import S4Shape.V2.Scan.DecimalCode
import S4Shape.V2.IdentAt
import Validator.Showcase.FragmentV1Rules.ControlEval

/-!
[inferred] Each certificate evaluates one literal V2 preparation/increment.
Frozen decimal admission and endpoint definitions are reused without change.
-- @ref LLP 0002.003#118-s4-the-route — bounded literal decimal statements, not optimizer normalization.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanDecimal (Loop admit flag)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def keep : List Name := ScanDecimal.keep
def env (cursor finish : Nat) : Hoare.Symbolic.Env := [("i@1393",u64 cursor),("end@1289",u64 finish)]
def exec (a : EntryInput) (m : Mem) (e : Hoare.Symbolic.Env) (s : Stmt) :=
  execControl (controlReadAtom shapeScan.locals keep (Scan.sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)) shapeScan.locals keep (Scan.sourceLengths a) e s

macro "literal_decimal_cert" : tactic => `(tactic| (
  repeat' first
  | control_step
  | solve | simp (disch := omega) [*,env,keep,ScanDecimal.keep,Scan.scanReadonly,Scan.sourceLengths,
      controlReadAtom,Hoare.Symbolic.eval,Hoare.Symbolic.evalList,Hoare.Symbolic.read,List.find?,Value.asBool,Value.asNat,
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
      Hoare.Symbolic.read e (flag k) = .ok (.bool (admit a m cursor finish)) ∧
      Hoare.Symbolic.read e "i@1393" = .ok (u64 cursor) := by
  classical
  have hindex : cursor < a.n+64 := by omega
  cases k <;>
    by_cases inside : cursor < finish <;>
    by_cases low : 48 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;>
    by_cases high : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 57
  all_goals
    refine ⟨_,(by
      change execControl _ _ _ _ _ _ = _
      literal_decimal_cert),?_,?_⟩
    · simp [*,admit,digitByte,byteAt,Hoare.Symbolic.read,List.find?,Option.toExcept,flag,env,u64]
    · simp [Hoare.Symbolic.read,List.find?,Option.toExcept,env,u64]

theorem body_certificate (k : Loop) (a : EntryInput) (m : Mem) (cursor finish : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor < finish) (hf : finish ≤ a.n) :
    ∃ e, exec a m (env cursor finish) (body k) = .ok (e,.normal) ∧
      Hoare.Symbolic.read e "i@1393" = .ok (u64 (cursor+1)) := by
  have hsafe := safe_size_add cursor 1 (by omega)
  have hadd : BitVec.ofNat 64 cursor + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor+1) :=
    (BitVec.ofNat_add cursor 1).symm
  cases k <;> refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    literal_decimal_cert),?_⟩
  all_goals simp [Hoare.Symbolic.read,List.find?,Option.toExcept,env,u64,hadd]

#print axioms prep_certificate
#print axioms body_certificate
end S4Shape.V2.ScanProgress.Decimal
