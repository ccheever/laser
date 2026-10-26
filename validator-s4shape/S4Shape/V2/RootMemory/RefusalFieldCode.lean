import S4Shape.V2.RootMemory.CopyLoop

-- @ref LLP 0002.003#118-s4-the-route — finite certificates for the three quoted refusal stores; no transformation theorem or record execution oracle.
namespace S4Shape.V2.RootMemory.RefusalFieldCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def idPart : Stmt := right (right (left CopyCode.refused))
def other : Stmt := right CopyCode.refused
def linePart : Stmt := left other
def colPart : Stmt := left (right other)
theorem idPart_shape : idPart = (.seq (.seq (.guard (.binary .lt .unsigned (.local "s@5117.nref") (.len "refs")) ⟨"lexer.lsr", 300, 7, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.checkAccess "refs" (.local "s@5117.nref") ["id"] true (.guard ⟨"lexer.lsr", 300, 7, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq .skip
 (.store "refs" (.local "s@5117.nref") "id" (.local "refusal@6753") (.guard ⟨"lexer.lsr", 300, 7, []⟩ "E_INDEX_OUT_OF_RANGE")))) := rfl

theorem linePart_shape : linePart = (.seq (.seq .skip
 (.seq (.guard (.binary .lt .unsigned (.local "s@5117.nref") (.len "refs")) ⟨"lexer.lsr", 301, 7, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.checkAccess "refs" (.local "s@5117.nref") ["line"] true (.guard ⟨"lexer.lsr", 301, 7, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.seq .skip
 (.store "refs" (.local "s@5117.nref") "line" (.local "s@5117.line") (.guard ⟨"lexer.lsr", 301, 7, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq .skip
 (.guard (.binary .lt .unsigned (.local "s@5117.nref") (.len "refs")) ⟨"lexer.lsr", 302, 7, []⟩ "E_INDEX_OUT_OF_RANGE")))) := rfl

theorem colPart_shape : colPart = (.seq (.seq (.checkAccess "refs" (.local "s@5117.nref") ["col"] true (.guard ⟨"lexer.lsr", 302, 7, []⟩ "E_INDEX_OUT_OF_RANGE"))
 .skip)
 (.seq (.store "refs" (.local "s@5117.nref") "col" (.local "bad_col@6782") (.guard ⟨"lexer.lsr", 302, 7, []⟩ "E_INDEX_OUT_OF_RANGE"))
 .skip)) := rfl

theorem id_exec (a : EntryInput) (st : State) (i refusal : Nat) (env : Symbolic.Env) (index : i < 20)
    (indexRead : Symbolic.read env "s@5117.nref" = .ok (u64 i))
    (refusalRead : Symbolic.read env "refusal@6753" = .ok (u32 refusal)) :
    execTracked (memoryAtom (lookup a) shapeRoot.locals keep lengths)
      shapeRoot.locals keep lengths (env,st) idPart =
        .ok ((env,idModel a st i refusal),none) := by
  have bound : i < 2^64 := by omega
  rw [idPart_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp [keep,read_cons,indexRead,refusalRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.refusalLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
    Value.asNat,Value.asBool,u64,u32,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,idModel,address,refField,Check.site]

theorem line_exec (a : EntryInput) (st : State) (i line : Nat) (env : Symbolic.Env) (index : i < 20)
    (indexRead : Symbolic.read env "s@5117.nref" = .ok (u64 i))
    (lineRead : Symbolic.read env "s@5117.line" = .ok (u32 line)) :
    execTracked (memoryAtom (lookup a) shapeRoot.locals keep lengths)
      shapeRoot.locals keep lengths (env,st) linePart =
        .ok ((env,lineModel a st i line),none) := by
  have bound : i < 2^64 := by omega
  rw [linePart_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp [keep,read_cons,indexRead,lineRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.refusalLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
    Value.asNat,Value.asBool,u64,u32,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,lineModel,lineEnv,address,refField,Check.site]

theorem col_exec (a : EntryInput) (st : State) (i col : Nat) (env : Symbolic.Env) (index : i < 20)
    (indexRead : Symbolic.read env "s@5117.nref" = .ok (u64 i))
    (refRead : Symbolic.read env "s@5117.nref" = .ok (u64 i))
    (colRead : Symbolic.read env "bad_col@6782" = .ok (u32 col)) :
    execTracked (memoryAtom (lookup a) shapeRoot.locals keep lengths)
      shapeRoot.locals keep lengths (env,st) colPart =
        .ok ((env,colModel a st i col),none) := by
  have bound : i < 2^64 := by omega
  rw [colPart_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp [keep,read_cons,indexRead,refRead,colRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.refusalLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
    Value.asNat,Value.asBool,u64,u32,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,colModel,colEnv,address,refField,Check.site]

#print axioms id_exec
#print axioms line_exec
#print axioms col_exec
end S4Shape.V2.RootMemory.RefusalFieldCode
