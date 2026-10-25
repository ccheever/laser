import Validator.Showcase.LexerLeaf.Simple.FrameFrozen
import Validator.Showcase.LexerLeaf.Simple.TokenModel
import Validator.Showcase.FragmentV1Rules.Arithmetic

/-!
[inferred] Symbolic locals and the four actual frame stores agree with their tracked model.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked frame execution.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

def frameModel (a : EntryInput) (s : State) (i : Nat) (depth : BitVec 32) : State :=
  storeToken a s i ⟨depth,0,0,0⟩ ⟨"scan.lsr",51,3,[]⟩ ⟨"scan.lsr",52,3,[]⟩
    ⟨"scan.lsr",53,3,[]⟩ ⟨"scan.lsr",54,3,[]⟩

theorem frame_exec (a : EntryInput) (s : State) (i : Nat) (depth : BitVec 32)
    (hcap : a.tokenCapacity < 2^53) (hi : i < a.tokenCapacity) :
    ∃ env, execTracked (storeAtom (tokenLookup a) (tokenLengths a)) LaserFragment.fn_946.locals
      ["at@1288","depth@1298"] (tokenLengths a)
      ([("at@1288",u64 i),("depth@1298",.bits .w32 depth)],s) frameCode =
      .ok ((env,frameModel a s i depth),some []) := by
  have hib : i < 2^64 := by omega
  have hcb : a.tokenCapacity < 2^64 := by omega
  refine ⟨_,(by
    simp [execTracked,storeAtom,frameCode,Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,
      tokenLookup,tokenLayout,tokenLengths,frameModel,storeToken,tokenBuffer,tokenField,tokenAddress,
      hi,hib,hcb,Nat.mod_eq_of_lt,Ty.accepts,show (Width.w32 == Width.w32) = true from rfl,
      show (Width.w64 == Width.w64) = true from rfl,Width.bits,u64,unsigned_lt,
      Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> constructor <;> rfl)⟩

end Validator.Showcase.FragmentV1.Lexer.Simple
