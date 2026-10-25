import Validator.Showcase.LexerCore.RootSnapshot.CopyModel
import Validator.Showcase.LexerCore.RootSnapshot.Equation

/-! [observed] Finite execution certificate for both fields of one copy iteration.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized live reads precede checked saved writes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def copyEnvAfter (a : EntryInput) (model : State) (i : Nat) (env : Env) : Env :=
  let indent := indentField.ty.read model.mem (levelAddress a false i 0)
  let attr := attrField.ty.read (copyIndent a model i).mem (levelAddress a false i 8)
  [("$rangeCursor170",u64 (i+1)),("$assignmentRhs178",attr),("$loadField177",attr),
    ("$index176",u64 i),("$index175",u64 i),("$assignmentRhs174",indent),("$loadField173",indent),
    ("$index172",u64 i),("$index171",u64 i)] ++ env

theorem copy_body_exec (a : EntryInput) (model : State) (i : Nat) (env : Env)
    (inside : i < 5793) (hj : Symbolic.read env "j@6629" = .ok (u64 i))
    (hi : Symbolic.read env "$rangeCursor170" = .ok (u64 i))
    (initIndent : initializedRange model (levelAddress a false i 0) 8 = true)
    (initAttr : initializedRange (copyIndent a model i) (levelAddress a false i 8) 1 = true) :
    execTracked (readStoreAtom (copyLookup a) LaserFragment.fn_935.locals Structural.keep copyLengths)
      LaserFragment.fn_935.locals Structural.keep copyLengths (env,model) copyBodyCode =
      .ok ((copyEnvAfter a model i env,copyModel a model i),none) := by
  have safe := CoreRules.safe_size_add i 1 (by omega)
  have sum : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simp only [u64,CoreRules.unsigned_add]
    rw [← BitVec.ofNat_add]
  dsimp only [u64] at sum
  simp only [copyIndent,indentField,Ty.read,Width.bits,BitVec.setWidth_eq] at initAttr
  simp only [copyBodyCode]
  repeat' first
  | record_step
  | solve | simp [execTracked,readStoreAtom,storeAtom,copyLookup,levelLookup,levelName,copyLengths,
    LaserFragment.fn_935,copyEnvAfter,copyModel,copyIndent,indentField,attrField,levelLayout,Structural.keep,Structural.sym_read_cons,hj,hi,
    Symbolic.eval,Ty.accepts,Ty.read,Ty.bytes,u64,Value.asNat,Value.asBool,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits,Check.site,
    show (Width.w64 == Width.w64) = true from rfl,show (Width.w32 == Width.w32) = true from rfl,
    CoreRules.unsigned_lt,Nat.mod_eq_of_lt (show i < 2^64 by omega),inside,initIndent,initAttr,safe,sum] <;> (first | rfl | constructor <;> rfl)

#print axioms copy_body_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
