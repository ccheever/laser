import S6.Helpers.VendorModel

/-!
[inferred] The final equality/lookahead test chooses the original start or identifier end.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded total vendor lookahead.
-/
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def vendorAfterFlag (a : EntryInput) (m : Mem) (cursor limit : Nat) : Bool :=
  (cursor < limit) && byteAt a m cursor == 61 && byteAt a m (cursor+1) != 61

def vendorResult (a : EntryInput) (m : Mem) (start limit finish cursor : Nat) : Nat :=
  if vendorAfterFlag a m cursor limit then finish else start

macro "vendor_after_eq" : tactic => `(tactic| (
  change execControl _ _ _ _ _ vendorAfterCode = _
  repeat' first
  | control_step
  | control_call_step
  | solve | simp (disch := omega) [*,vendorEnv,vendorAtom,atReadAtom,controlReadAtom,Symbolic.eval,
      Symbolic.evalList,Symbolic.read,List.find?,sourceLengths,Value.asBool,Value.asNat,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,
      show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,u8,byteFetch,byteAt,bits_beq,
      unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,Nat.mod_eq_of_lt,
      BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq] <;>
      (first | rfl | omega | constructor <;> rfl)))

theorem vendor_after_exact (a : EntryInput) (m : Mem) (start limit finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ∃ env result, vendorAfterExec a m (vendorEnv start limit finish cursor) vendorAfterCode =
      .ok (env,.returned [u64 result]) ∧ result = vendorResult a m start limit finish cursor := by
  classical
  have hi : cursor < a.n+64 := by omega
  have hi' : cursor+1 < a.n+64 := by omega
  have ha : BitVec.ofNat 64 cursor + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor+1) := (BitVec.ofNat_add cursor 1).symm
  have hf := safe_size_add cursor 1 (by omega)
  by_cases hg : cursor < limit
  · by_cases hb : (m (a.source+BitVec.ofNat 64 cursor)).toNat = 61
    · by_cases hnext : (m (a.source+BitVec.ofNat 64 (cursor+1))).toNat = 61
      · exact ⟨_,start,(by vendor_after_eq),(by simp [vendorResult,vendorAfterFlag,byteAt, *])⟩
      · exact ⟨_,finish,(by vendor_after_eq),(by simp [vendorResult,vendorAfterFlag,byteAt, *])⟩
    · exact ⟨_,start,(by vendor_after_eq),(by simp [vendorResult,vendorAfterFlag,byteAt, *])⟩
  · exact ⟨_,start,(by vendor_after_eq),(by simp [vendorResult,vendorAfterFlag,byteAt, *])⟩

#print axioms vendor_after_exact
end S6.Pilot
