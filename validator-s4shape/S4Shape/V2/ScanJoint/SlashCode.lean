import S4Shape.V2.ScanJoint.IdentifierEntry
import S4Shape.V2.ScanValues.CommentCode
import Validator.Showcase.LexerLeaf.Scanners.ReadExec

-- @ref LLP 0002.003#118-s4-the-route — replay noncomment slash lookahead with the existing checked source and direct-expression at engines.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def slashSite : Site := ⟨"lexer.lsr",68,19,[]⟩
noncomputable def slashExecF (a : EntryInput) (m : Mem) (env : Symbolic.Env) (stmt : Stmt) :=
  execControl (atReadAtom LaserFragment.fn_934.locals frontKeep a m
    "$callArgument21" "$callResult22" slashSite) LaserFragment.fn_934.locals frontKeep (sourceLengths a) env stmt
noncomputable def slashExecV (a : EntryInput) (m : Mem) (env : Symbolic.Env) (stmt : Stmt) :=
  execControl (IdentProof.rangeReadAtom shapeScan.locals frontKeep a m
    "i@1393" "$callResult22" slashSite (byteFetch "b" a.source (a.n+64) m))
    shapeScan.locals frontKeep (sourceLengths a) env stmt

theorem slash_front_frozen (a : EntryInput) (m : Mem) (cursor base : Nat)
    (bound : cursor+1 < a.n+64) (hn : a.n ≤ 16777214)
    (ne : m (a.source+BitVec.ofNat 64 (cursor+1)) ≠ 47) :
    ∃ out, slashExecF a m (frontInput 47 cursor base) (frontRest false) = .ok (out,.normal) ∧
      ∀ nv ∈ frontReads false 47 cursor base, Symbolic.read out nv.1 = .ok nv.2 := by
  classical
  have cur64 : cursor < 2^64 := by omega
  have next64 : cursor+1 < 2^64 := by omega
  have safe := safe_size_add cursor 1 (by omega : cursor+1 ≤ 9007199254740991)
  have neq : m (a.source+BitVec.ofNat 64 (cursor+1)) ≠ 47#8 := ne
  refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | control_step
    | control_call_step
    | solve | simp [*,frontInput,frontKeep,Scan.scanKeep,Scan.scanReadonly,
        atReadAtom,slashSite,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
        Value.asBool,Value.asNat,Ty.accepts,u64,u8,unsigned_eq,byte_eq_eval,unsigned_add,
        Width.bits,BitVec.toNat_ofNat,←BitVec.ofNat_add,Nat.mod_eq_of_lt,
        byteAt,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq] <;>
        (first | rfl | omega | constructor <;> rfl)),?_⟩
  intro nv member
  simp only [frontReads,Bool.false_eq_true,ite_false,frontInput,List.mem_append,
    List.mem_cons,List.mem_nil_iff,or_false,or_assoc] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [Symbolic.read,List.find?,Option.toExcept,u64,u8,Width.bits]

theorem slash_front_variant (a : EntryInput) (m : Mem) (cursor base : Nat)
    (bound : cursor+1 < a.n+64) (hn : a.n ≤ 16777214)
    (ne : m (a.source+BitVec.ofNat 64 (cursor+1)) ≠ 47) :
    ∃ out, slashExecV a m (frontInput 47 cursor base) (frontRest true) = .ok (out,.normal) ∧
      ∀ nv ∈ frontReads true 47 cursor base, Symbolic.read out nv.1 = .ok nv.2 := by
  classical
  have cur64 : cursor < 2^64 := by omega
  have next64 : cursor+1 < 2^64 := by omega
  have nextIndex : IdentProof.nextIndex (BitVec.ofNat 64 cursor) = cursor+1 := by
    simp [IdentProof.nextIndex,BitVec.toNat_add,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt cur64,Nat.mod_eq_of_lt next64]
  have safe := safe_size_add cursor 1 (by omega : cursor+1 ≤ 9007199254740991)
  have neq : m (a.source+BitVec.ofNat 64 (cursor+1)) ≠ 47#8 := ne
  refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | control_step
    | control_call_step
    | solve | simp [*,frontInput,frontKeep,Scan.scanKeep,Scan.scanReadonly,
        IdentProof.rangeReadAtom,slashSite,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
        Value.asBool,Value.asNat,Ty.accepts,u64,u8,unsigned_eq,byte_eq_eval,unsigned_add,
        Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt,byteAt,
        Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq] <;>
        (first | rfl | omega | constructor <;> rfl)),?_⟩
  intro nv member
  simp only [frontReads,Bool.true_eq,ite_true,frontInput,List.mem_append,
    List.mem_cons,List.mem_nil_iff,or_false,or_assoc] at member
  rcases member with rfl | rfl | rfl | rfl <;>
    simp [Symbolic.read,List.find?,Option.toExcept,u64,u8,Width.bits]

#print axioms slash_front_frozen
#print axioms slash_front_variant
end S4Shape.V2.ScanJoint.Identifier
