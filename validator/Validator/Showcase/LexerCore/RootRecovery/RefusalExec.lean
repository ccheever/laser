import Validator.Showcase.LexerCore.RootRecovery.RefusalCode

/-!
[inferred] Each record field has its own finite certificate; unknown environment
tails remain opaque. The depth selection is checked as scalar code first.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — real refusal writes and depth recovery.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def depthEnv (a : EntryInput) (s : LexState) (count depth next refusal badCol : Nat) : Env :=
  [("$index287",u64 s.nref),("s@5117.depth",u64 (restoredDepth s depth)),
   ("$assignmentRhs286",u64 (restoredDepth s depth)),("$ifResult283",u64 (restoredDepth s depth)),
   ("$rhs285",u64 0),("$lhs284",u64 s.seen)] ++ commonEnv a s count count depth next refusal badCol

theorem depth_exec (a : EntryInput) (s : LexState) (count depth next refusal badCol : Nat)
    (seen : s.seen < 2^64) :
    Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames Hoare.CoreRules.Symbolic.noLengths
      (commonEnv a s count count depth next refusal badCol) depthPart =
        .ok (depthEnv a s count depth next refusal badCol,none) := by
  rw [depthPart_shape]
  by_cases positive : 0 < s.seen <;>
    simp [Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
      commonEnv,LexState.values,depthEnv,restoredDepth,protected_names,
      decl_lhs284,decl_rhs285,decl_ifResult283,decl_assignmentRhs286,decl_s_5117_depth,decl_index287,
      Hoare.unsigned_gt,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt seen,positive,
      List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Ty.accepts,u64,BEq.beq,instBEqWidth.beq,Value.asBool]

theorem id_exec (a : EntryInput) (st : State) (i refusal : Nat) (env : Env) (index : i < 20)
    (indexRead : Symbolic.read env "$index287" = .ok (u64 i))
    (refusalRead : Symbolic.read env "refusal@6753" = .ok (u32 refusal)) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals protectedNames lengths)
      LaserFragment.fn_935.locals protectedNames lengths (env,st) idPart =
        .ok ((("$assignmentRhs288",u32 refusal)::env,idModel a st i refusal),none) := by
  have bound : i < 2^64 := by omega
  rw [idPart_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_assignmentRhs288,protected_names]
  simp [read_cons,indexRead,refusalRead,lookup,recordLookup,areaBuffer,areaLayout,refusalLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
    Value.asNat,Value.asBool,u64,u32,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,idModel,address,refField,Check.site]

def lineEnv (i line : Nat) (env : Env) : Env :=
  [("$index291",u64 i),("$assignmentRhs290",u32 line),("$index289",u64 i)] ++ env

theorem line_exec (a : EntryInput) (st : State) (i line : Nat) (env : Env) (index : i < 20)
    (indexRead : Symbolic.read env "s@5117.nref" = .ok (u64 i))
    (lineRead : Symbolic.read env "s@5117.line" = .ok (u32 line)) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals protectedNames lengths)
      LaserFragment.fn_935.locals protectedNames lengths (env,st) linePart =
        .ok ((lineEnv i line env,lineModel a st i line),none) := by
  have bound : i < 2^64 := by omega
  rw [linePart_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_index289,decl_assignmentRhs290,decl_index291,protected_names]
  simp [read_cons,indexRead,lineRead,lookup,recordLookup,areaBuffer,areaLayout,refusalLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
    Value.asNat,Value.asBool,u64,u32,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,lineModel,lineEnv,address,refField,Check.site]

def colEnv (i col : Nat) (env : Env) : Env :=
  [("$compoundPlace293",u64 i),("$assignmentRhs292",u32 col)] ++ env

theorem col_exec (a : EntryInput) (st : State) (i col : Nat) (env : Env) (index : i < 20)
    (indexRead : Symbolic.read env "$index291" = .ok (u64 i))
    (refRead : Symbolic.read env "s@5117.nref" = .ok (u64 i))
    (colRead : Symbolic.read env "bad_col@6782" = .ok (u32 col)) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals protectedNames lengths)
      LaserFragment.fn_935.locals protectedNames lengths (env,st) colPart =
        .ok ((colEnv i col env,colModel a st i col),none) := by
  have bound : i < 2^64 := by omega
  rw [colPart_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_assignmentRhs292,decl_compoundPlace293,protected_names]
  simp [read_cons,indexRead,refRead,colRead,lookup,recordLookup,areaBuffer,areaLayout,refusalLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
    Value.asNat,Value.asBool,u64,u32,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,colModel,colEnv,address,refField,Check.site]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
