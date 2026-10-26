import S4Shape.V2.ScanJoint.QuotedEntry
import S4Shape.V2.Scan.DecimalFacts
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorLoop

-- @ref LLP 0002.003#118-s4-the-route — literal color-loop certificates reuse the frozen byte predicate and rank obligations.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.V2.IdentProof
open ScanSplit.Quoted (left right)
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def keep := ScanSplit.Quoted.quoteKeep
def env (pos finish : Nat) : Hoare.Symbolic.Env := [("i@1393",u64 pos),("end@1289",u64 finish)]
def loop : Stmt := left (left (right (left (arm true .color))))
def prep : Stmt := match loop with | .while p _ _ _ => p | _ => .skip
def condition : Expr := match loop with | .while _ c _ _ => c | _ => .lit (.bool false)
def annotation : LoopAnn := match loop with | .while _ _ a _ => a | _ => ScanProgress.expectedAnnotation
def body : Stmt := match loop with | .while _ _ _ b => b | _ => .skip
def admit (a : EntryInput) (m : Mem) (pos finish : Nat) : Bool := decide (pos < finish) && hexByte (byteAt a m pos)
def exec (a : EntryInput) (m : Mem) (e : Hoare.Symbolic.Env) (s : Stmt) :=
  execControl (controlReadAtom shapeScan.locals keep (Scan.sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)) shapeScan.locals keep (Scan.sourceLengths a) e s

theorem loop_shape : loop = .while prep condition annotation body := rfl
theorem condition_shape : condition = .local "$shortCircuitResult278" := rfl
theorem invariants_shape : annotation.invariants.map Clause.proposition =
    (ScanProgress.Decimal.ann .whole).invariants.map Clause.proposition := rfl
theorem rankchecks_shape : annotation.rankChecks.map Clause.proposition =
    (ScanProgress.Decimal.ann .whole).rankChecks.map Clause.proposition := rfl
theorem rank_shape : annotation.rank = (ScanProgress.Decimal.ann .whole).rank := rfl
theorem extras_shape : annotation.extraRanks = [] := rfl
theorem iteration_shape : annotation.iterationInvariants = [] := rfl

macro "joint_color_certificate" : tactic => `(tactic| (
  repeat' first
  | control_step
  | solve | simp (disch := omega) [*,env,keep,ScanSplit.Quoted.quoteKeep,Scan.scanReadonly,Scan.sourceLengths,
      controlReadAtom,Hoare.Symbolic.eval,Hoare.Symbolic.evalList,Hoare.Symbolic.read,List.find?,Value.asBool,Value.asNat,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,
      show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,u8,byteFetch,byteAt,bits_beq,
      unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,Nat.mod_eq_of_lt,
      BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq] <;>
      (first | rfl | omega | constructor <;> rfl)
  | solve | rfl))

theorem prep_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ out, exec a m (env pos finish) prep = .ok (out,.normal) ∧
      Hoare.Symbolic.read out "$shortCircuitResult278" = .ok (.bool (admit a m pos finish)) ∧
      Hoare.Symbolic.read out "i@1393" = .ok (u64 pos) := by
  have index : pos < a.n+64 := by omega
  by_cases inside : pos < finish <;>
    by_cases l0 : 48 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat <;>
    by_cases h0 : (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 57 <;>
    by_cases l1 : 65 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat <;>
    by_cases h1 : (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 70 <;>
    by_cases l2 : 97 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat <;>
    by_cases h2 : (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 102
  all_goals try omega
  all_goals
    refine ⟨_,(by change execControl _ _ _ _ _ _ = _; joint_color_certificate),?_,?_⟩
    · simp [*,admit,hexByte,digitByte,byteAt,Hoare.Symbolic.read,List.find?,Option.toExcept,env,u64]
    · simp [Hoare.Symbolic.read,List.find?,Option.toExcept,env,u64]

theorem body_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (inside : pos < finish) (bound : finish ≤ a.n) :
    ∃ out, exec a m (env pos finish) body = .ok (out,.normal) ∧
      Hoare.Symbolic.read out "i@1393" = .ok (u64 (pos+1)) := by
  have safe := safe_size_add pos 1 (by omega)
  have sum : BitVec.ofNat 64 pos + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1) := (BitVec.ofNat_add pos 1).symm
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; joint_color_certificate),?_⟩
  simp [Hoare.Symbolic.read,List.find?,Option.toExcept,env,u64,sum]

#print axioms prep_certificate
#print axioms body_certificate
end S4Shape.V2.ScanJoint.Quoted.Color
