import Validator.Showcase.LexerCore.ScanDecimal.Fraction
import Validator.Showcase.FragmentV1Rules.Conversions

/-!
[inferred] Execute the shared body prefix on a digit byte. Its whitespace and
comment arms are bypassed by their checked tests, and the column guards follow
from the admitted source and base bounds.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — enter decimal routing from BodyReady.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def preKeep : List Name := Scan.scanReadonly.filter (· != "bad_col@1360")
def preCode : Stmt := Scan.front

theorem preCode_shape : left Scan.body = .seq preCode Scan.bodyLeftTail := rfl

 theorem front_certificate (a : EntryInput) (m : Mem) (cursor base finish : Nat)
    (hn : a.n ≤ 16777214) (hb : base ≤ cursor) (hc : cursor < finish) (hf : finish ≤ a.n)
    (digit : digitByte (byteAt a m cursor) = true) :
    ∃ e, execControl (controlReadAtom LaserFragment.fn_934.locals preKeep (Scan.sourceLengths a)
        (byteFetch "b" a.source (a.n+64) m)) LaserFragment.fn_934.locals preKeep (Scan.sourceLengths a)
        [("i@1393",u64 cursor),("end@1289",u64 finish),("s@1319.base",u64 base)] preCode = .ok (e,.normal) ∧
      Symbolic.read e "i@1393" = .ok (u64 cursor) ∧
      Symbolic.read e "end@1289" = .ok (u64 finish) ∧
      Symbolic.read e "begin@1610" = .ok (u64 cursor) ∧
      Symbolic.read e "$lhs26" = .ok (u64 cursor) ∧
      Symbolic.read e "$rhs27" = .ok (u64 base) ∧
      Symbolic.read e "c@1484" = .ok (u8 (byteAt a m cursor)) := by
  have digits : 48 ≤ byteAt a m cursor ∧ byteAt a m cursor ≤ 57 := by simpa [digitByte] using digit
  simp only [byteAt] at digits
  have notSpace : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≠ 32 := by omega
  have notTab : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≠ 9 := by omega
  have notSlash : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≠ 47 := by omega
  have col64 : cursor-base+1 < 2^64 := by omega
  have col32 : cursor-base+1 < 2^32 := by omega
  have idx : cursor < a.n+64 := by omega
  have subSafe := safe_size_sub cursor base hb (by omega)
  have addSafe := safe_size_add (cursor-base) 1 (by omega)
  have subBits := ofNat64_sub cursor base (by omega) hb
  have addBits : BitVec.ofNat 64 (cursor-base) + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor-base+1) :=
    (BitVec.ofNat_add (cursor-base) 1).symm
  refine ⟨_,(by
    repeat' first
    | control_step
    | solve | simp (disch := omega) [*,preKeep,Scan.scanReadonly,Scan.sourceLengths,
        controlReadAtom,Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w32 == Width.w32) = true from rfl,
        show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,u32,u8,byteFetch,byteAt,bits_beq,
        unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,unsigned_sub,unsigned_int,
        Nat.mod_eq_of_lt,BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.ofInt_natCast] <;>
        (first | rfl | omega | constructor <;> rfl)
    | solve | rfl),?_,?_,?_,?_,?_,?_⟩
  all_goals simp [Symbolic.read,List.find?,Option.toExcept,u64,u32,u8,byteAt]

#print axioms front_certificate
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
