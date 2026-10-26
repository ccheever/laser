import S4Shape.V2.RootMemory.CopyModelLockstep

-- @ref LLP 0002.003#118-s4-the-route — evaluate the quoted saved-to-live copy body, with explicit field initialization rather than whole-function normalization.
namespace S4Shape.V2.RootMemory.CopyCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit RootSplit.Recovery
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def refused : Stmt := match Stages.recovery with | .ite _ _ s _ => s | _ => .skip
def setup : Stmt := left (left refused)
def loop : Stmt := right (right (right setup))
def body : Stmt := match loop with | .while _ _ _ s => s | _ => .skip
def indent : Stmt := left body
def tail : Stmt := right body
theorem body_shape : body = .seq indent tail := rfl
theorem indent_shape : indent = (.seq (.seq (.seq .skip
 (.guard (.binary .lt .unsigned (.local "j@8094") (.len "levels")) ⟨"lexer.lsr", 292, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.checkAccess "levels" (.local "j@8094") ["indent"] true (.guard ⟨"lexer.lsr", 292, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 .skip))
 (.seq (.seq (.guard (.binary .lt .unsigned (.local "j@8094") (.len "saved")) ⟨"lexer.lsr", 292, 28, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField277" "saved" (.local "j@8094") "indent" (.guard ⟨"lexer.lsr", 292, 28, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq .skip
 (.store "levels" (.local "j@8094") "indent" (.local "$loadField277") (.guard ⟨"lexer.lsr", 292, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))))) := rfl

theorem tail_shape : tail =  (.seq (.seq (.seq .skip
 (.guard (.binary .lt .unsigned (.local "j@8094") (.len "levels")) ⟨"lexer.lsr", 293, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.checkAccess "levels" (.local "j@8094") ["attributes"] true (.guard ⟨"lexer.lsr", 293, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 .skip))
 (.seq (.seq (.guard (.binary .lt .unsigned (.local "j@8094") (.len "saved")) ⟨"lexer.lsr", 293, 32, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField281" "saved" (.local "j@8094") "attributes" (.guard ⟨"lexer.lsr", 293, 32, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq .skip
 (.seq (.store "levels" (.local "j@8094") "attributes" (.local "$loadField281") (.guard ⟨"lexer.lsr", 293, 9, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.guard (.safe .add .unsigned (.local "$rangeCursor274") (.lit (.bits .w64 1)) (0) (9007199254740991)) ⟨"lexer.lsr", 291, 7, []⟩ "E_OVERFLOW")
 (.assign "$rangeCursor274" (.binary .add .unsigned (.local "$rangeCursor274") (.lit (.bits .w64 1))))))))) := rfl

@[simp] private theorem decl_loadField277 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField277")) =
    some ⟨"$loadField277",.int .w64 .unsigned .size,"$loadField277"⟩ := rfl
@[simp] private theorem decl_loadField281 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField281")) =
    some ⟨"$loadField281",.bool,"$loadField281"⟩ := rfl
@[simp] private theorem decl_rangeCursor274 : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeCursor274")) =
    some ⟨"$rangeCursor274",.int .w64 .unsigned .size,"$rangeCursor274"⟩ := rfl

def indentEnv (a : EntryInput) (st : State) (i : Nat) (env : Symbolic.Env) : Symbolic.Env :=
  ("$loadField277",indentValue a st i)::env
def tailEnv (a : EntryInput) (st : State) (i : Nat) (env : Symbolic.Env) : Symbolic.Env :=
  [("$rangeCursor274",u64 (i+1)),("$loadField281",attributeValue a st i)] ++ env
theorem indent_exec (a : EntryInput) (st : State) (i : Nat) (env : Symbolic.Env)
    (index : i < 5793) (jRead : Symbolic.read env "j@8094" = .ok (u64 i))
    (initialized : initializedRange st (address a .saved i 0) 8 = true) :
    execTracked (memoryAtom (lookup a) shapeRoot.locals RootSplit.Structural.keep lengths)
      shapeRoot.locals RootSplit.Structural.keep lengths (env,st) indent =
      .ok ((indentEnv a st i env,copyWriteIndent a st i),none) := by
  have bound : i < 2^64 := by omega
  simp only [address,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout,Nat.add_zero] at initialized
  rw [indent_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_loadField277,RootSplit.Structural.keep]
  simp [read_cons,jRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,Ty.read,Ty.bytes,
    Value.asNat,Value.asBool,u64,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,copyWriteIndent,copyReadIndent,address,indentField,
    indentEnv,indentValue,Check.site,initialized]

theorem tail_exec (a : EntryInput) (st : State) (i : Nat) (env : Symbolic.Env)
    (index : i < 5793) (jRead : Symbolic.read env "j@8094" = .ok (u64 i))
    (cursorRead : Symbolic.read env "$rangeCursor274" = .ok (u64 i))
    (initialized : initializedRange (copyWriteIndent a st i) (address a .saved i 8) 1 = true) :
    execTracked (memoryAtom (lookup a) shapeRoot.locals RootSplit.Structural.keep lengths)
      shapeRoot.locals RootSplit.Structural.keep lengths (env,copyWriteIndent a st i) tail =
      .ok ((tailEnv a st i env,copyModel a st i),none) := by
  have bound : i < 2^64 := by omega
  have guard := safe_size_add i 1 (by omega)
  have addition : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
  simp only [u64] at addition
  simp only [u64] at jRead cursorRead
  simp only [address,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout] at initialized
  rw [tail_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_loadField281,decl_rangeCursor274,RootSplit.Structural.keep]
  simp [read_cons,jRead,cursorRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,Ty.read,Ty.bytes,
    Value.asNat,Value.asBool,u64,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,guard,addition,copyModel,copyReadAttribute,
    tailEnv,attributeValue,attributeField,address,Check.site,initialized]


theorem body_exec (a : EntryInput) (st : State) (i : Nat) (env : Symbolic.Env)
    (index : i < 5793) (hj : Symbolic.read env "j@8094" = .ok (u64 i))
    (hi : Symbolic.read env "$rangeCursor274" = .ok (u64 i))
    (initializedIndent : initializedRange st (address a .saved i 0) 8 = true)
    (initializedAttribute : initializedRange (copyWriteIndent a st i) (address a .saved i 8) 1 = true) :
    execTracked (memoryAtom (lookup a) shapeRoot.locals RootSplit.Structural.keep lengths)
      shapeRoot.locals RootSplit.Structural.keep lengths (env,st) body =
      .ok ((tailEnv a st i (indentEnv a st i env),copyModel a st i),none) := by
  have first := indent_exec a st i env index hj initializedIndent
  have second := tail_exec a st i (indentEnv a st i env) index
    (by simp [indentEnv,read_cons,hj]) (by simp [indentEnv,read_cons,hi]) initializedAttribute
  rw [body_shape,execTracked,first]
  simpa only [Bind.bind,Except.bind] using second

#print axioms indent_exec
#print axioms tail_exec
#print axioms body_exec
end S4Shape.V2.RootMemory.CopyCode
