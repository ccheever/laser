import S4Shape.V2.Scan.DecimalExecution
import Validator.Showcase.LexerCore.ScanDecimal.Model

/-!
[inferred] Literal V2 instance of S3's decimal composition; frozen numerical
models and actual interpreter execution remain the boundary.
-- @ref LLP 0002.003#118-s4-the-route — per-instance decimal replay over quoted statements.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanDecimal (Loop admit endpoint endpoint_spec endpoint_unique fractionEnd fractionOK numberEnd exponentOK exponentBegin signOK markerOK)
open S4Shape.V2.IdentProof
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def numberEnv (begin cursor finish : Nat) : Hoare.Symbolic.Env :=
  [("i@1393",u64 cursor),("begin@1610",u64 begin),("end@1289",u64 finish)]

open Lean Meta Elab Tactic in
elab "v2_scan_progress_number_loop_step" : tactic => withMainContext do
  let target ← instantiateMVars (← getMainTarget)
  unless target.isAppOfArity ``Eq 3 do throwError "expected execution equation"
  let lhs ← withTransparency .reducible <| whnf (target.getArg! 1)
  unless lhs.isAppOfArity ``execControl 6 do throwError "expected execControl head"
  let stmt ← whnf (lhs.getArg! 5)
  unless stmt.isAppOf ``Stmt.while do throwError "expected frozen digit loop"
  evalTactic (← `(tactic| first
    | apply number_loop_certificate Loop.whole
    | apply number_loop_certificate Loop.fraction
    | apply number_loop_certificate Loop.exponent))

macro "v2_scan_progress_number_cert" : tactic => `(tactic| (
  repeat' first
  | control_step
  | v2_scan_progress_number_loop_step
  | solve | simp (disch := omega) [*,numberEnv,env,numberKeep,keep,ScanDecimal.keep,Scan.scanReadonly,Scan.sourceLengths,
      numberAtom,controlReadAtom,Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,Value.asBool,Value.asNat,
      sizeRead,loopOutput,List.filter_cons,List.filter_nil,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,
      show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,u8,byteFetch,byteAt,bits_beq,
      unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,Nat.mod_eq_of_lt,
      BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq] <;>
      (first | rfl | omega | constructor <;> rfl)
  | solve | rfl))

 theorem fraction_certificate (a : EntryInput) (m : Mem) (begin point finish : Nat)
    (hn : a.n ≤ 16777214) (hp : point ≤ finish) (hf : finish ≤ a.n) :
    ∃ e, numberExec a m (numberEnv begin point finish) fraction = .ok (e,.normal) ∧
      Symbolic.read e "i@1393" = .ok (u64 (fractionEnd a m point finish)) ∧
      Symbolic.read e "end@1289" = .ok (u64 finish) ∧
      Symbolic.read e "begin@1610" = .ok (u64 begin) := by
  have hindex : point < a.n+64 := by omega
  have hnext : point+1 < a.n+64 := by omega
  have hsafe := safe_size_add point 1 (by omega)
  have hadd : BitVec.ofNat 64 point + BitVec.ofNat 64 1 = BitVec.ofNat 64 (point+1) :=
    (BitVec.ofNat_add point 1).symm
  by_cases inside : point+1 < finish
  · have scanned := endpoint_spec a m (point+1) finish (by omega)
    by_cases dot : (m (a.source+BitVec.ofNat 64 point)).toNat = 46 <;> (try omega) <;>
    by_cases low : 48 ≤ (m (a.source+BitVec.ofNat 64 (point+1))).toNat <;> (try omega) <;>
    by_cases high : (m (a.source+BitVec.ofNat 64 (point+1))).toNat ≤ 57 <;> (try omega)
    all_goals
      refine ⟨_,(by change execControl _ _ _ _ _ _ = _; v2_scan_progress_number_cert),?_,?_,?_⟩
      all_goals simp [*,fractionEnd,fractionOK,digitByte,byteAt,numberEnv,loopOutput,
        numberKeep,keep,ScanDecimal.keep,Scan.scanReadonly,Symbolic.read,List.find?,Option.toExcept,u64]
  · refine ⟨_,(by change execControl _ _ _ _ _ _ = _; v2_scan_progress_number_cert),?_,?_,?_⟩
    all_goals simp [*,fractionEnd,fractionOK,numberEnv,Symbolic.read,List.find?,Option.toExcept,u64]

#print axioms fraction_certificate
end S4Shape.V2.ScanProgress.Decimal
