import S6.ScanLine.ControlCertificates
import Validator.Showcase.LexerCore.ScanIdentPunct.FrontPath
import Validator.Showcase.LexerCore.ScanDecimal.Fraction

/-!
[inferred] The common front certificate has one slash discriminator, sharing
all source-load and inlined-space operations. There are no branch histories.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exact common-front endpoint.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open CoreRules.Symbolic ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 20000000
attribute [local simp] Scan.scanKeep Scan.scanReadonly

def frontInput (cursor base : Nat) : CoreRules.Symbolic.Env := [("i@1393",u64 cursor),("s@1319.base",u64 base)]
def commentFlag (a : EntryInput) (memory : Mem) (cursor : Nat) : Bool :=
  byteAt a memory cursor == 47 && byteAt a memory (cursor+1) == 47

macro "front_cert" : tactic => `(tactic| (
  repeat' first
  | scan_control_step
  | solve | simp (disch := omega) [*,frontInput,Scan.scanKeep,Scan.scanReadonly,Scan.sourceLengths,readAtAtom,
      Scan.lookaheadStatement,Scan.lookaheadSite,controlReadAtom,CoreRules.Symbolic.eval,CoreRules.Symbolic.evalList,
      CoreRules.Symbolic.read,List.find?,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
      Width.bits,u64,u8,byteFetch,byteAt,bits_beq,unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,
      Nat.mod_eq_of_lt,BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq] <;>
      (first | rfl | omega | constructor <;> rfl)
  | solve | rfl))

theorem front_certificate (a : EntryInput) (memory : Mem) (cursor finish base : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < finish) (bound : finish ≤ a.n)
    (nonspace : spaceByte (byteAt a memory cursor) = false) :
    ∃ env, execControl (readAtAtom a memory Scan.scanKeep) scanLineFn.locals Scan.scanKeep (Scan.sourceLengths a)
      (frontInput cursor base) Scan.front = .ok (env,if commentFlag a memory cursor then .breakLoop else .normal) ∧
      CoreRules.Symbolic.read env "c@1484" = .ok (.bits .w8 (memory (a.source+BitVec.ofNat 64 cursor))) ∧
      (commentFlag a memory cursor = false →
        CoreRules.Symbolic.read env "begin@1610" = .ok (u64 cursor) ∧
        CoreRules.Symbolic.read env "$lhs26" = .ok (u64 cursor) ∧
        CoreRules.Symbolic.read env "$rhs27" = .ok (u64 base)) := by
  classical
  let byte := memory (a.source+BitVec.ofNat 64 cursor)
  have n32 : byte ≠ 32 := by intro equal; have bad := nonspace; simp only [byteAt,show memory (a.source+BitVec.ofNat 64 cursor) = 32 from equal] at bad; simp [spaceByte] at bad
  have n9 : byte ≠ 9 := by intro equal; have bad := nonspace; simp only [byteAt,show memory (a.source+BitVec.ofNat 64 cursor) = 9 from equal] at bad; simp [spaceByte] at bad
  have n32Nat : (memory (a.source+BitVec.ofNat 64 cursor)).toNat ≠ 32 := by
    intro equal; apply n32; exact BitVec.eq_of_toNat_eq equal
  have n9Nat : (memory (a.source+BitVec.ofNat 64 cursor)).toNat ≠ 9 := by
    intro equal; apply n9; exact BitVec.eq_of_toNat_eq equal
  have small : cursor < 2^64 := by omega
  have nextSmall : cursor+1 < 2^64 := by omega
  have loadBound : cursor < a.n+64 := by omega
  have nextBound : cursor+1 < a.n+64 := by omega
  have nextEq : BitVec.ofNat 64 cursor + 1 = BitVec.ofNat 64 (cursor+1) := (BitVec.ofNat_add cursor 1).symm
  have safe := CoreRules.safe_size_add cursor 1 (by omega : cursor+1 ≤ 9007199254740991)
  by_cases slash : byte = 47
  · have slashNat : (memory (a.source+BitVec.ofNat 64 cursor)).toNat = 47 := congrArg BitVec.toNat slash
    by_cases nextSlash : memory (a.source+BitVec.ofNat 64 (cursor+1)) = 47
    · have nextNat : (memory (a.source+BitVec.ofNat 64 (cursor+1))).toNat = 47 := congrArg BitVec.toNat nextSlash
      have flag : commentFlag a memory cursor = true := by
        change (byte.toNat == 47 && (memory (a.source+BitVec.ofNat 64 (cursor+1))).toNat == 47) = true
        simp [slash,nextSlash]
      refine ⟨_,(by simp only [flag,ite_true]; front_cert),?_,?_⟩
      · simp [*,CoreRules.Symbolic.read,List.find?,Option.toExcept,u64]
      · simp [flag]
    · have nextNat : (memory (a.source+BitVec.ofNat 64 (cursor+1))).toNat ≠ 47 := by
        intro equal; apply nextSlash; exact BitVec.eq_of_toNat_eq equal
      have flag : commentFlag a memory cursor = false := by
        change (byte.toNat == 47 && (memory (a.source+BitVec.ofNat 64 (cursor+1))).toNat == 47) = false
        simp [slash,show (memory (a.source+BitVec.ofNat 64 (cursor+1))).toNat ≠ 47 from by
          intro equal; apply nextSlash; exact BitVec.eq_of_toNat_eq equal]
      refine ⟨_,(by simp only [flag,Bool.false_eq_true,ite_false]; front_cert),?_,?_⟩
      · simp [*,CoreRules.Symbolic.read,List.find?,Option.toExcept,u64]
      · intro _
        simp [CoreRules.Symbolic.read,List.find?,Option.toExcept,u64]
  · have slashNat : (memory (a.source+BitVec.ofNat 64 cursor)).toNat ≠ 47 := by
      intro equal; apply slash; exact BitVec.eq_of_toNat_eq equal
    have flag : commentFlag a memory cursor = false := by
      change (byte.toNat == 47 && (memory (a.source+BitVec.ofNat 64 (cursor+1))).toNat == 47) = false
      simp [show byte.toNat ≠ 47 from by intro equal; apply slash; exact BitVec.eq_of_toNat_eq equal]
    refine ⟨_,(by simp only [flag,Bool.false_eq_true,ite_false]; front_cert),?_,?_⟩
    · simp [*,CoreRules.Symbolic.read,List.find?,Option.toExcept,u64]
    · intro _
      simp [CoreRules.Symbolic.read,List.find?,Option.toExcept,u64]

#print axioms front_certificate
end S6.ScanLine
