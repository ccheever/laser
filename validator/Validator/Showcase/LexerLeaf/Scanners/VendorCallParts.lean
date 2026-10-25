import Validator.Showcase.LexerLeaf.Scanners.VendorFacts
import Validator.Showcase.LexerLeaf.Scanners.VendorBeforeCommon

/-!
[inferred] Small equations around the identifier call keep the callee body opaque.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked argument and result copies.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def vendorCallPrepEnv (start limit prefixLen : Nat) : Env :=
  [("$callArgument218",u64 limit),("$callArgument217",u64 (start+prefixLen))] ++ vendorReadyEnv start limit prefixLen

theorem vendor_call_prep (a : EntryInput) (m : Mem) (start limit prefixLen : Nat) :
    vendorBeforeExec a m (vendorReadyEnv start limit prefixLen) vendorCallPrepCode =
      .ok (vendorCallPrepEnv start limit prefixLen,.normal) := by
  have hadd : BitVec.ofNat 64 start + BitVec.ofNat 64 prefixLen = BitVec.ofNat 64 (start+prefixLen) := (BitVec.ofNat_add start prefixLen).symm
  change execControl _ _ _ _ _ vendorCallPrepCode = _
  repeat' first
  | control_step
  | solve | simp [*,vendorCallPrepEnv,vendorReadyEnv,Symbolic.eval,Symbolic.read,List.find?,u64,unsigned_add,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl] <;> (first | rfl | constructor <;> rfl)

def vendorCallInput (start limit finish : Nat) : Env :=
  [("$callResult219",u64 finish),("start@3890",u64 start),("limit@3903",u64 limit)]

def vendorCallAfterEnv (start limit finish : Nat) : Env :=
  [("end@4661",u64 finish),("$initializer220",u64 finish)] ++ vendorCallInput start limit finish

theorem vendor_call_after (a : EntryInput) (m : Mem) (start limit finish : Nat) :
    vendorBeforeExec a m (vendorCallInput start limit finish) vendorCallAfterCode =
      .ok (vendorCallAfterEnv start limit finish,.normal) := rfl

def vendorJInput (start limit finish : Nat) : Env :=
  [("end@4661",u64 finish),("start@3890",u64 start),("limit@3903",u64 limit)]

def vendorJEnv (start limit finish : Nat) : Env :=
  [("j@4713",u64 finish),("$initializer221",u64 finish)] ++ vendorJInput start limit finish

theorem vendor_j_init (a : EntryInput) (m : Mem) (start limit finish : Nat) :
    vendorBeforeExec a m (vendorJInput start limit finish) vendorJInitCode = .ok (vendorJEnv start limit finish,.normal) := rfl

end Validator.Showcase.FragmentV1.Lexer.Scanners
