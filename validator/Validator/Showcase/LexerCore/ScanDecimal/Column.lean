import Validator.Showcase.LexerCore.ScanDecimal.Prelude
import Validator.Showcase.LexerCore.ColumnCode

/-!
[inferred] Keep begin and the loaded byte explicitly protected while executing
the existing column subtree. Small certificates avoid a deep combined prefix.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — diagnostic-column bounds and unwrap.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def columnKeep : List Name := Scan.Column.keep ++ ["begin@1610","c@1484","end@1289"]

 theorem column_certificate (a : EntryInput) (m : Mem) (cursor base : Nat)
    (hb : base ≤ cursor) (hc : cursor ≤ 16777214) :
    ∃ e, execControl (controlReadAtom LaserFragment.fn_934.locals columnKeep (Scan.sourceLengths a)
        (byteFetch "b" a.source (a.n+64) m)) LaserFragment.fn_934.locals columnKeep (Scan.sourceLengths a)
        [("$lhs26",u64 cursor),("$rhs27",u64 base)] Scan.bodyLeftTail = .ok (e,.normal) ∧
      Symbolic.read e "bad_col@1360" = .ok (u32 (cursor-base+1)) := by
  have subSafe := safe_size_sub cursor base hb (by omega)
  have addSafe := safe_size_add (cursor-base) 1 (by omega)
  have subBits := ofNat64_sub cursor base (by omega) hb
  have addBits : BitVec.ofNat 64 (cursor-base) + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor-base+1) :=
    (BitVec.ofNat_add (cursor-base) 1).symm
  have col64 : cursor-base+1 < 2^64 := by omega
  have col32 : cursor-base+1 < 2^32 := by omega
  have colLower : (0 : Int) ≤ (cursor-base+1 : Nat) := by omega
  have colUpper : ((cursor-base+1 : Nat) : Int) ≤ 4294967295 := by omega
  have rangeLow : (0 : Int) ≤ (cursor-base : Nat)+1 := by omega
  have rangeHigh : ((cursor-base : Nat) : Int)+1 ≤ 4294967295 := by omega
  have castBits : BitVec.ofInt 32 (((cursor-base : Nat) : Int)+1) = BitVec.ofNat 32 (cursor-base+1) := by
    rw [show (((cursor-base : Nat) : Int)+1) = ((cursor-base+1 : Nat) : Int) from by omega]
    exact BitVec.ofInt_natCast 32 (cursor-base+1)
  refine ⟨_,(by
    repeat' first
    | control_step
    | solve | simp (disch := omega) [*,columnKeep,Scan.Column.keep,Scan.scanKeep,Scan.scanReadonly,
        Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w32 == Width.w32) = true from rfl,Width.bits,u64,u32,
        unsigned_add,unsigned_sub,unsigned_int,Nat.mod_eq_of_lt,BitVec.toNat_ofNat,
        BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.ofInt_natCast] <;>
        (first | rfl | omega | constructor <;> rfl)
    | solve | rfl),?_⟩
  simp [Symbolic.read,List.find?,Option.toExcept,u32,castBits]

#print axioms column_certificate
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
