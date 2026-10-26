import S4Shape.V2.RootMemory.CopyCode

-- @ref LLP 0002.003#118-s4-the-route — replay the frozen copy statements while preserving every scalar in the root stage relation.
namespace S4Shape.V2.RootMemory.CopySourceCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit RootSplit.Recovery
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
theorem indent_exec (a : EntryInput) (st : State) (i : Nat) (env : Symbolic.Env)
    (index : i < 5793) (jRead : Symbolic.read env "j@8094" = .ok (u64 i))
    (initialized : initializedRange st (address a .saved i 0) 8 = true) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals RootSplit.Structural.keep lengths)
      LaserFragment.fn_935.locals RootSplit.Structural.keep lengths (env,st) copyIndent =
      .ok ((indentEnv a st i env,copyWriteIndent a st i),none) := by
  have bound : i < 2^64 := by omega
  simp only [address,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout,Nat.add_zero] at initialized
  rw [indent_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_index275,decl_index276,decl_loadField277,decl_assignmentRhs278,RootSplit.Structural.keep]
  simp [read_cons,jRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,Ty.read,Ty.bytes,
    Value.asNat,Value.asBool,u64,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,copyWriteIndent,copyReadIndent,address,indentField,
    indentEnv,indentValue,Check.site,initialized]

theorem attribute_exec (a : EntryInput) (st : State) (i : Nat) (env : Symbolic.Env)
    (index : i < 5793) (jRead : Symbolic.read env "j@8094" = .ok (u64 i))
    (cursorRead : Symbolic.read env "$rangeCursor274" = .ok (u64 i))
    (initialized : initializedRange (copyWriteIndent a st i) (address a .saved i 8) 1 = true) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals RootSplit.Structural.keep lengths)
      LaserFragment.fn_935.locals RootSplit.Structural.keep lengths (env,copyWriteIndent a st i) copyTail =
      .ok ((attributeEnv a st i env,copyModel a st i),none) := by
  have bound : i < 2^64 := by omega
  have guard := safe_size_add i 1 (by omega)
  have addition : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
  simp only [u64] at addition
  simp only [u64] at jRead cursorRead
  simp only [address,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout] at initialized
  rw [attribute_shape]
  simp only [execTracked,memoryAtom,storeAtom,Symbolic.eval]
  simp only [decl_index279,decl_index280,decl_loadField281,decl_assignmentRhs282,decl_rangeCursor274,RootSplit.Structural.keep]
  simp [read_cons,jRead,cursorRead,lookup,recordLookup,areaBuffer,areaLayout,RootSplit.Recovery.levelLayout,lengths,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,Ty.read,Ty.bytes,
    Value.asNat,Value.asBool,u64,BEq.beq,instBEqWidth.beq,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt bound,index,unsigned_lt,guard,addition,copyModel,copyReadAttribute,
    attributeEnv,attributeValue,attributeField,address,Check.site,initialized]


theorem body_exec (a : EntryInput) (st : State) (i : Nat) (env : Symbolic.Env)
    (index : i < 5793) (hj : Symbolic.read env "j@8094" = .ok (u64 i))
    (hi : Symbolic.read env "$rangeCursor274" = .ok (u64 i))
    (initializedIndent : initializedRange st (address a .saved i 0) 8 = true)
    (initializedAttribute : initializedRange (copyWriteIndent a st i) (address a .saved i 8) 1 = true) :
    execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals Structural.keep lengths)
      LaserFragment.fn_935.locals Structural.keep lengths (env,st) copyBody =
      .ok ((attributeEnv a st i (indentEnv a st i env),copyModel a st i),none) := by
  have first := indent_exec a st i env index hj initializedIndent
  have second := attribute_exec a st i (indentEnv a st i env) index
    (by simp [indentEnv,read_cons,hj]) (by simp [indentEnv,read_cons,hi]) initializedAttribute
  rw [copy_shape,execTracked,first]
  simpa only [Bind.bind,Except.bind] using second

#print axioms body_exec
end S4Shape.V2.RootMemory.CopySourceCode
