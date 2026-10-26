import S4Shape.V2.Scan.DecimalEntryCode
import Validator.Showcase.LexerCore.Rules.SizeInt

/-!
[inferred] The front certificate is retained separately from the diagnostic
column; their kernel evaluations stay at independent statement boundaries.
-- @ref LLP 0002.003#118-s4-the-route — bounded literal token-entry replay.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def frontCode (variant : Bool) : Stmt := if variant then front else Scan.front
def columnCode (variant : Bool) : Stmt := if variant then leftTail else Scan.bodyLeftTail
def columnInput (variant : Bool) (cursor base : Nat) : Hoare.Symbolic.Env :=
  if variant then [("begin@1610",u64 cursor),("s@1319.base",u64 base)]
    else [("$lhs26",u64 cursor),("$rhs27",u64 base)]

macro "literal_entry_cert" : tactic => `(tactic| (
  repeat' first
  | control_step
  | solve | simp (disch := omega) [*,entryKeep,entryEnv,Scan.scanReadonly,Scan.sourceLengths,
      controlReadAtom,Hoare.Symbolic.eval,Hoare.Symbolic.evalList,Hoare.Symbolic.read,List.find?,Value.asBool,Value.asNat,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,
      show (Width.w32 == Width.w32) = true from rfl,
      show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,u32,u8,byteFetch,byteAt,bits_beq,
      unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,unsigned_sub,unsigned_int,
      Nat.mod_eq_of_lt,BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.ofInt_natCast] <;>
      (first | rfl | omega | constructor <;> rfl)
  | solve | rfl))

theorem front_certificate (variant : Bool) (a : EntryInput) (m : Mem) (cursor base finish : Nat)
    (hn : a.n ≤ 16777214) (_hb : base ≤ cursor) (hc : cursor < finish) (hf : finish ≤ a.n)
    (digit : digitByte (byteAt a m cursor) = true) :
    ∃ e, entryExec variant a m (entryEnv cursor base finish) (frontCode variant) = .ok (e,.normal) ∧
      Hoare.Symbolic.read e "i@1393" = .ok (u64 cursor) ∧
      Hoare.Symbolic.read e "end@1289" = .ok (u64 finish) ∧
      Hoare.Symbolic.read e "begin@1610" = .ok (u64 cursor) ∧
      Hoare.Symbolic.read e "c@1484" = .ok (u8 (byteAt a m cursor)) ∧
      (∀ nv ∈ columnInput variant cursor base, Hoare.Symbolic.read e nv.1 = .ok nv.2) := by
  have digits : 48 ≤ byteAt a m cursor ∧ byteAt a m cursor ≤ 57 := by simpa [digitByte] using digit
  simp only [byteAt] at digits
  have notSpace : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≠ 32 := by omega
  have notTab : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≠ 9 := by omega
  have notSlash : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≠ 47 := by omega
  have idx : cursor < a.n+64 := by omega
  cases variant <;> refine ⟨_,(by change execControl _ _ _ _ _ _ = _; literal_entry_cert),?_,?_,?_,?_,?_⟩
  all_goals simp [columnInput,Hoare.Symbolic.read,List.find?,Option.toExcept,u64,u32,u8,byteAt]

#print axioms front_certificate
end S4Shape.V2.ScanProgress.Decimal
