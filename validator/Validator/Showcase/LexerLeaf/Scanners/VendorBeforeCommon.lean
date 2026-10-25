import Validator.Showcase.LexerLeaf.Scanners.VendorLocals

/-!
[inferred] Checked prefixLen paths retain only the caller facts needed by the identifier call.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — vendor prefixLen and lookahead bounds.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 30000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def vendorReadyEnv (start limit prefixLen : Nat) : Env :=
  [("$lhs215",u64 start),("$rhs216",u64 prefixLen),("prefix@3936",u64 prefixLen),
    ("start@3890",u64 start),("limit@3903",u64 limit)]

def HasEnv (env known : Env) : Prop := ∀ pair ∈ known, Symbolic.read env pair.1 = .ok pair.2

def VendorBeforeResult (a : EntryInput) (m : Mem) (start limit : Nat) (env : Env) (flow : Flow) : Prop :=
  flow = .returned [u64 start] ∨ ∃ prefixLen, (prefixLen = 7 ∨ prefixLen = 8) ∧ start+prefixLen < limit ∧
    letterByte (byteAt a m (start+prefixLen)) = true ∧ flow = .normal ∧ HasEnv env (vendorReadyEnv start limit prefixLen)

macro "vendor_before_eq" : tactic => `(tactic| (
  simp only [Nat.add_zero] at *
  change execControl _ _ _ _ _ vendorBeforeCode = _
  repeat' first
  | control_step
  | control_call_step
  | solve | simp (disch := omega) [*,vendorAtom,atReadAtom,controlReadAtom,Symbolic.eval,
      Symbolic.evalList,Symbolic.read,List.find?,sourceLengths,Value.asBool,Value.asNat,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,
      show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,u8,byteFetch,byteAt,bits_beq,
      unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,Nat.mod_eq_of_lt,
      BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq] <;>
      (first | rfl | omega | constructor <;> rfl)))

macro "vendor_before_fail" s:ident : tactic => `(tactic| (
  first | omega | (
  refine ⟨_,.returned [u64 $s],(by vendor_before_eq),Or.inl rfl⟩)))

macro "vendor_before_ok" p:num : tactic => `(tactic| (
  first | omega | (
  refine ⟨_,.normal,(by vendor_before_eq),Or.inr ⟨$p,(by decide),(by omega),?_,rfl,?_⟩⟩
  · simp [*,letterByte,byteAt]
  · intro pair hp
    simp only [vendorReadyEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with hp | hp | hp | hp | hp <;> subst pair <;>
      simp [Symbolic.read,List.find?,Option.toExcept,u64])))

end Validator.Showcase.FragmentV1.Lexer.Scanners
