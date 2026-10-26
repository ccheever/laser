import S4Shape.V2.RootMemory.CopyLoop

-- @ref LLP 0002.003#118-s4-the-route — finite certificates for the three quoted refusal stores; no transformation theorem or record execution oracle.
namespace S4Shape.V2.RootMemory.RefusalFieldSource
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem id_exec (a : EntryInput) (st : State) (i refusal : Nat) (env : Symbolic.Env) (index : i < 20)
    (indexRead : Symbolic.read env "$index287" = .ok (u64 i))
    (refusalRead : Symbolic.read env "refusal@6753" = .ok (u32 refusal)) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals keep lengths)
      LaserFragment.fn_935.locals keep lengths (env,st) idPart =
        .ok ((("$assignmentRhs288",u32 refusal)::env,idModel a st i refusal),none) := by
  have bound : i < 2^64 := by omega
  rw [idPart_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_assignmentRhs288,keep]
  simp [read_cons,indexRead,refusalRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.refusalLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
    Value.asNat,Value.asBool,u64,u32,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,idModel,address,refField,Check.site]

def lineEnv (i line : Nat) (env : Symbolic.Env) : Symbolic.Env :=
  [("$index291",u64 i),("$assignmentRhs290",u32 line),("$index289",u64 i)] ++ env

theorem line_exec (a : EntryInput) (st : State) (i line : Nat) (env : Symbolic.Env) (index : i < 20)
    (indexRead : Symbolic.read env "s@5117.nref" = .ok (u64 i))
    (lineRead : Symbolic.read env "s@5117.line" = .ok (u32 line)) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals keep lengths)
      LaserFragment.fn_935.locals keep lengths (env,st) linePart =
        .ok ((lineEnv i line env,lineModel a st i line),none) := by
  have bound : i < 2^64 := by omega
  rw [linePart_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_index289,decl_assignmentRhs290,decl_index291,keep]
  simp [read_cons,indexRead,lineRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.refusalLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
    Value.asNat,Value.asBool,u64,u32,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,lineModel,lineEnv,address,refField,Check.site]

def colEnv (i col : Nat) (env : Symbolic.Env) : Symbolic.Env :=
  [("$compoundPlace293",u64 i),("$assignmentRhs292",u32 col)] ++ env

theorem col_exec (a : EntryInput) (st : State) (i col : Nat) (env : Symbolic.Env) (index : i < 20)
    (indexRead : Symbolic.read env "$index291" = .ok (u64 i))
    (refRead : Symbolic.read env "s@5117.nref" = .ok (u64 i))
    (colRead : Symbolic.read env "bad_col@6782" = .ok (u32 col)) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals keep lengths)
      LaserFragment.fn_935.locals keep lengths (env,st) colPart =
        .ok ((colEnv i col env,colModel a st i col),none) := by
  have bound : i < 2^64 := by omega
  rw [colPart_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_assignmentRhs292,decl_compoundPlace293,keep]
  simp [read_cons,indexRead,refRead,colRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.refusalLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
    Value.asNat,Value.asBool,u64,u32,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,colModel,colEnv,address,refField,Check.site]

#print axioms id_exec
#print axioms line_exec
#print axioms col_exec
end S4Shape.V2.RootMemory.RefusalFieldSource
