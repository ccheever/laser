import S4Shape.V2.RootJoint.PopReadPair

-- @ref LLP 0002.003#118-s4-the-route — execute the literal initialized attribute load and both checked pop counters.
namespace S4Shape.V2.RootJoint.Indentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def afterV (count popped : Nat) (flag : Bool) : Hoare.CoreRules.Symbolic.Env :=
  [("popped@7117",u64 (popped+1)),("count@5214",u64 (count-1)),
   ("only_attributes@7150",.bool flag),("$loadField217",.bool flag)]++popEnv count popped

@[simp] private theorem declPopped : shapeRoot.locals.find? (fun d => decide (d.name = "popped@7117")) =
  some ⟨"popped@7117",.int .w64 .unsigned .size,"popped@7117"⟩ := rfl
@[simp] private theorem declCount : shapeRoot.locals.find? (fun d => decide (d.name = "count@5214")) =
  some ⟨"count@5214",.int .w64 .unsigned .size,"count@5214"⟩ := rfl
@[simp] private theorem declFlag : shapeRoot.locals.find? (fun d => decide (d.name = "only_attributes@7150")) =
  some ⟨"only_attributes@7150",.bool,"only_attributes@7150"⟩ := rfl
@[simp] private theorem declLoad : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField217")) =
  some ⟨"$loadField217",.bool,"$loadField217"⟩ := rfl

def loadBody : Stmt := left bodyCode
def downBody : Stmt := left (right bodyCode)
def upBody : Stmt := right (right bodyCode)
def loadedV (count popped : Nat) (flag : Bool) : Hoare.CoreRules.Symbolic.Env :=
  [("only_attributes@7150",.bool flag),("$loadField217",.bool flag)]++popEnv count popped
def downV (count popped : Nat) (flag : Bool) : Hoare.CoreRules.Symbolic.Env :=
  ("count@5214",u64 (count-1))::loadedV count popped flag

theorem load_execV (count popped : Nat) (flag : Bool) (positive : 2 ≤ count) (bound : count ≤ 5793) :
    execWith (readAtom shapeRoot.locals popProtected levelLengths (topAttributeFetch count flag))
      shapeRoot.locals popProtected levelLengths (popEnv count popped) loadBody = .ok (loadedV count popped flag,none) := by
  have count64 : count < 2^64 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have inside : count-1 < 5793 := by omega
  have sub := ofNat64_sub count 1 count64 (by omega)
  have safeSub := safe_size_sub count 1 (by omega) (by omega)
  simp (maxSteps := 1000000) [loadBody,left,bodyCode,execWith,readAtom,Symbolic.eval,Symbolic.read,popProtected,tabProtected,
    levelLengths,topAttributeFetch,popEnv,loadedV,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    Value.asNat,Value.asBool,Option.toExcept,unsigned_sub,unsigned_lt,sub,safeSub,u64,
    BitVec.toNat_ofNat,Nat.mod_eq_of_lt sub64,inside,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem down_execV (count popped : Nat) (flag : Bool) (positive : 2 ≤ count) (bound : count ≤ 5793) :
    execWith (readAtom shapeRoot.locals popProtected levelLengths (topAttributeFetch count flag))
      shapeRoot.locals popProtected levelLengths (loadedV count popped flag) downBody = .ok (downV count popped flag,none) := by
  have count64 : count < 2^64 := by omega
  have sub := ofNat64_sub count 1 count64 (by omega)
  have safeSub := safe_size_sub count 1 (by omega) (by omega)
  have shape : downBody = .seq (.seq .skip .skip) (.seq
    (.guard (.safe .sub .unsigned (.local "count@5214") (.lit (u64 1)) 0 9007199254740991)
      ⟨"lexer.lsr",263,11,[]⟩ "E_OVERFLOW")
    (.assign "count@5214" (.binary .sub .unsigned (.local "count@5214") (.lit (u64 1))))) := rfl
  rw [shape]
  simp [execWith,Symbolic.eval,Symbolic.read,popProtected,tabProtected,
    popEnv,loadedV,downV,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Value.asBool,Option.toExcept,unsigned_sub,sub,safeSub,u64,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem withSeq
    (first : execWith atom locals readonly lengths env firstStmt = .ok (middle,none))
    (second : execWith atom locals readonly lengths middle secondStmt = .ok (after,none)) :
    execWith atom locals readonly lengths env (.seq firstStmt secondStmt) = .ok (after,none) := by
  simpa only [execWith,first,Bind.bind,Except.bind] using second

private theorem withAssign
    (evaluated : Symbolic.eval env lengths expr = .ok value)
    (declared : locals.find? (·.name == dst) = some decl)
    (unprotected : dst ∉ readonly) (typed : decl.ty.accepts value = true) :
    execWith atom locals readonly lengths env (.assign dst expr) = .ok ((dst,value)::env,none) := by
  simp only [execWith,evaluated,declared,unprotected,typed,Option.toExcept,
    Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

private theorem withGuard (truth : Symbolic.eval env lengths expr = .ok (.bool true)) :
    execWith atom locals readonly lengths env (.guard expr site code) = .ok (env,none) := by
  simp only [execWith,truth,Value.asBool,Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

theorem up_execV (count popped : Nat) (flag : Bool) (bound : popped ≤ 5793) :
    execWith (readAtom shapeRoot.locals popProtected levelLengths (topAttributeFetch count flag))
      shapeRoot.locals popProtected levelLengths (downV count popped flag) upBody = .ok (afterV count popped flag,none) := by
  have shape : upBody = .seq (.seq .skip .skip) (.seq
    (.guard (.safe .add .unsigned (.local "popped@7117") (.lit (u64 1)) 0 9007199254740991)
      ⟨"lexer.lsr",264,11,[]⟩ "E_OVERFLOW")
    (.assign "popped@7117" (.binary .add .unsigned (.local "popped@7117") (.lit (u64 1))))) := rfl
  have safe : safeResult .add .unsigned (u64 popped) (u64 1) 0 9007199254740991 = .ok true :=
    safe_size_add popped 1 (by omega)
  have add : evalBinary .add .unsigned (u64 popped) (u64 1) = .ok (u64 (popped+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 popped) (BitVec.ofNat 64 1)
  have read : Symbolic.read (downV count popped flag) "popped@7117" = .ok (u64 popped) := rfl
  rw [shape]
  apply withSeq (middle := downV count popped flag)
  · rfl
  · apply withSeq (middle := downV count popped flag)
    · apply withGuard
      simp only [Symbolic.eval,read,Bind.bind,Except.bind,Pure.pure,Except.pure]
      rw [safe]
    · apply withAssign (value := u64 (popped+1)) (decl := ⟨"popped@7117",.int .w64 .unsigned .size,"popped@7117"⟩)
      · simpa only [Symbolic.eval,read,Bind.bind,Except.bind,Pure.pure,Except.pure] using add
      · exact declPopped
      · decide +kernel
      · rfl

theorem body_execV (count popped : Nat) (flag : Bool) (positive : 2 ≤ count)
    (bound : count ≤ 5793) (poppedBound : popped ≤ 5793) :
    execWith (readAtom shapeRoot.locals popProtected levelLengths (topAttributeFetch count flag))
      shapeRoot.locals popProtected levelLengths (popEnv count popped) body = .ok (afterV count popped flag,none) := by
  have shape : body = .seq loadBody (.seq downBody upBody) := rfl
  rw [shape,execWith,load_execV count popped flag positive bound]
  simp only [Bind.bind,Except.bind]
  rw [execWith,down_execV count popped flag positive bound]
  simpa only [Bind.bind,Except.bind] using up_execV count popped flag poppedBound

#print axioms body_execV
end S4Shape.V2.RootJoint.Indentation.Pop
