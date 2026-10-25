import Validator.Showcase.LexerCore.RootIndentScan.EqualSyntax
import Validator.Showcase.LexerCore.RootIndentScan.AttributeRead

/-!
[observed] The selected loop is the frozen `while@7182` (lexer.lsr:261).
[inferred] Its body changes only count, popped, the flag flag and temporaries.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact checked dedent iteration.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option Elab.async false
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

private def namedLoop (name : Name) : Stmt → Option Stmt
  | stmt@(.while _ _ ann body) => if ann.name = name then some stmt else namedLoop name body
  | .seq first second => (namedLoop name first).or (namedLoop name second)
  | .ite prep _ yes no => (namedLoop name prep).or ((namedLoop name yes).or (namedLoop name no))
  | _ => none

def popLoop : Stmt := (namedLoop "while@7182" indentationAndSeen).getD .skip
def popPrep : Stmt := match popLoop with | .while prep _ _ _ => prep | _ => .skip
def popCondition : Expr := match popLoop with | .while _ cond _ _ => cond | _ => .lit (.bool false)
def popAnnotation : LoopAnn := match popLoop with | .while _ _ ann _ => ann | _ => RootSplit.annotation
def popBody : Stmt := match popLoop with | .while _ _ _ body => body | _ => .skip

def popBodyCode : Stmt :=
  .seq
    (.seq
      (.seq (.seq (.assign "$lhs214" (.local "count@5214")) (.assign "$rhs215" (.lit (u64 1))))
        (.seq (.guard (.safe .sub .unsigned (.local "$lhs214") (.local "$rhs215") 0 9007199254740991)
          ⟨"lexer.lsr",262,36,[]⟩ "E_OVERFLOW")
          (.assign "$index216" (.binary .sub .unsigned (.local "$lhs214") (.local "$rhs215")))))
      (.seq
        (.seq (.guard (.binary .lt .unsigned (.local "$index216") (.len "levels"))
          ⟨"lexer.lsr",262,29,[]⟩ "E_INDEX_OUT_OF_RANGE")
          (.load "$loadField217" "levels" (.local "$index216") "attributes"
            (.guard ⟨"lexer.lsr",262,29,[]⟩ "E_INDEX_OUT_OF_RANGE")))
        (.seq (.assign "$assignmentRhs218" (.local "$loadField217"))
          (.assign "only_attributes@7150" (.local "$assignmentRhs218")))))
    (.seq
      (.seq (.seq (.assign "$compoundPlace219" (.local "count@5214")) (.assign "$assignmentRhs220" (.lit (u64 1))))
        (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace219") (.local "$assignmentRhs220") 0 9007199254740991)
          ⟨"lexer.lsr",263,11,[]⟩ "E_OVERFLOW")
          (.assign "count@5214" (.binary .sub .unsigned (.local "$compoundPlace219") (.local "$assignmentRhs220")))))
      (.seq (.seq (.assign "$compoundPlace221" (.local "popped@7117")) (.assign "$assignmentRhs222" (.lit (u64 1))))
        (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace221") (.local "$assignmentRhs222") 0 9007199254740991)
          ⟨"lexer.lsr",264,11,[]⟩ "E_OVERFLOW")
          (.assign "popped@7117" (.binary .add .unsigned (.local "$compoundPlace221") (.local "$assignmentRhs222"))))))

theorem pop_body_shape : popBody = popBodyCode := rfl

theorem pop_loop_shape : popLoop = .while popPrep popCondition popAnnotation popBody := rfl

def popProtected : List Name := tabProtected.erase "count@5214" ++
  ["indent@6095","refusal@6753","bad_col@6782","s@5117.seen","s@5117.first","s@5117.second"]
def popEnv (count popped : Nat) : Env := [("count@5214",u64 count),("popped@7117",u64 popped)]
def popAfterEnv (count popped : Nat) (flag : Bool) : Env :=
  [("popped@7117",u64 (popped+1)),("$assignmentRhs222",u64 1),("$compoundPlace221",u64 popped),
   ("count@5214",u64 (count-1)),("$assignmentRhs220",u64 1),("$compoundPlace219",u64 count),
   ("only_attributes@7150",.bool flag),("$assignmentRhs218",.bool flag),
   ("$loadField217",.bool flag),("$index216",u64 (count-1)),("$rhs215",u64 1),("$lhs214",u64 count)] ++
    popEnv count popped

def topAttributeFetch (count : Nat) (flag : Bool) : Symbolic.Fetch := fun name i field =>
  if name = "levels" ∧ i = count-1 ∧ field = "attributes" then .ok (.bool flag)
  else .error "not the current top flag"

 theorem top_attribute_fetch_sound (a : EntryInput) (c : Config) (count paid : Nat)
    (buffers : RootBuffers a c) (stack : IndentStack a c a.scratch count paid) :
    FetchSound lexerS3 a c.frame c.state.mem c.state.initialized
      (topAttributeFetch count (levelAttribute a c (count-1))) := by
  intro state name idx field i value check mem initialized evaluated fetched
  apply attribute_fetch_sound a c count paid buffers stack state name idx field i value check mem initialized evaluated
  unfold topAttributeFetch at fetched
  split at fetched
  next inside =>
    rcases inside with ⟨rfl,rfl,rfl⟩
    cases fetched
    simp only [attributeFetch,show count-1 < count from by have := stack.1; omega,and_self,↓reduceIte]
  next outside => contradiction

def popLoad : Stmt := left popBodyCode
def popDecrease : Stmt := left (right popBodyCode)
def popIncrement : Stmt := right (right popBodyCode)

def popLoadedEnv (count popped : Nat) (flag : Bool) : Env :=
  [("only_attributes@7150",.bool flag),("$assignmentRhs218",.bool flag),
   ("$loadField217",.bool flag),("$index216",u64 (count-1)),("$rhs215",u64 1),("$lhs214",u64 count)] ++ popEnv count popped

def popDecreasedEnv (count popped : Nat) (flag : Bool) : Env :=
  [("count@5214",u64 (count-1)),("$assignmentRhs220",u64 1),("$compoundPlace219",u64 count)] ++ popLoadedEnv count popped flag

 theorem pop_load_exec (count popped : Nat) (flag : Bool)
    (nonroot : 2 ≤ count) (countBound : count ≤ 5793) :
    execWith (readAtom LaserFragment.fn_935.locals popProtected levelLengths (topAttributeFetch count flag))
      LaserFragment.fn_935.locals popProtected levelLengths (popEnv count popped) popLoad =
      .ok (popLoadedEnv count popped flag,none) := by
  have count64 : count < 2^64 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub := ofNat64_sub count 1 count64 (show 1 ≤ count from by omega)
  have safeSub := safe_size_sub count 1 (by omega) (by omega)
  simp (maxSteps := 1000000) [popLoad,left,popBodyCode,LaserFragment.fn_935,execWith,readAtom,
    Symbolic.eval,Symbolic.read,popProtected,tabProtected,popEnv,popLoadedEnv,topAttributeFetch,levelLengths,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Value.asBool,Value.asNat,
    unsigned_sub,unsigned_lt,sub,safeSub,subBound,u64,Nat.mod_eq_of_lt sub64,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem pop_decrease_exec (count popped : Nat) (flag : Bool)
    (nonroot : 2 ≤ count) (countBound : count ≤ 5793) :
    execWith (readAtom LaserFragment.fn_935.locals popProtected levelLengths (topAttributeFetch count flag))
      LaserFragment.fn_935.locals popProtected levelLengths (popLoadedEnv count popped flag) popDecrease =
      .ok (popDecreasedEnv count popped flag,none) := by
  have count64 : count < 2^64 := by omega
  have sub := ofNat64_sub count 1 count64 (show 1 ≤ count from by omega)
  have safeSub := safe_size_sub count 1 (by omega) (by omega)
  simp (maxSteps := 1000000) [popDecrease,left,right,popBodyCode,LaserFragment.fn_935,execWith,readAtom,
    Symbolic.eval,Symbolic.read,popProtected,tabProtected,popEnv,popLoadedEnv,popDecreasedEnv,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Value.asBool,
    unsigned_sub,sub,safeSub,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem read_sequence {firstStmt secondStmt : Stmt}
    (first : execWith atom locals readonly lengths env firstStmt = .ok (middle,none))
    (second : execWith atom locals readonly lengths middle secondStmt = .ok (after,none)) :
    execWith atom locals readonly lengths env (.seq firstStmt secondStmt) = .ok (after,none) := by
  simpa only [execWith,first,Bind.bind,Except.bind] using second

private theorem with_assign
    (evaluated : Symbolic.eval env lengths expr = .ok value)
    (declared : locals.find? (·.name == dst) = some decl)
    (unprotected : dst ∉ readonly) (typed : decl.ty.accepts value = true) :
    execWith atom locals readonly lengths env (.assign dst expr) = .ok ((dst,value)::env,none) := by
  simp only [execWith,evaluated,declared,unprotected,typed,Option.toExcept,
    Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

private theorem with_guard (truth : Symbolic.eval env lengths expr = .ok (.bool true)) :
    execWith atom locals readonly lengths env (.guard expr site code) = .ok (env,none) := by
  simp only [execWith,truth,Value.asBool,Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

 theorem pop_increment_exec (count popped : Nat) (flag : Bool) (poppedBound : popped ≤ 5793) :
    execWith (readAtom LaserFragment.fn_935.locals popProtected levelLengths (topAttributeFetch count flag))
      LaserFragment.fn_935.locals popProtected levelLengths (popDecreasedEnv count popped flag) popIncrement =
      .ok (popAfterEnv count popped flag,none) := by
  have safeAdd := safe_size_add popped 1 (by omega)
  have add : evalBinary .add .unsigned (.bits .w64 (BitVec.ofNat 64 popped)) (.bits .w64 (BitVec.ofNat 64 1)) =
      .ok (.bits .w64 (BitVec.ofNat 64 (popped+1))) := by
    rw [unsigned_add]
    congr 2
    exact (BitVec.ofNat_add popped 1).symm
  simp only [popIncrement,right,popBodyCode]
  apply read_sequence
  · apply read_sequence
    · apply with_assign (value := u64 popped) (decl := ⟨"$compoundPlace221",.int .w64 .unsigned .size,"$compoundPlace221"⟩)
      · simp [Symbolic.eval,Symbolic.read,popDecreasedEnv,popLoadedEnv,popEnv,Option.toExcept]
      · rfl
      · decide
      · rfl
    · apply with_assign (value := u64 1) (decl := ⟨"$assignmentRhs222",.int .w64 .unsigned .size,"$assignmentRhs222"⟩)
      · rfl
      · rfl
      · decide
      · rfl
  · apply read_sequence
    · apply with_guard
      simp [Symbolic.eval,Symbolic.read,Option.toExcept,u64,safeAdd,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · apply with_assign (value := u64 (popped+1)) (decl := ⟨"popped@7117",.int .w64 .unsigned .size,"popped@7117"⟩)
      · simp [Symbolic.eval,Symbolic.read,Option.toExcept,u64,add,Bind.bind,Except.bind,Pure.pure,Except.pure]
      · rfl
      · decide
      · rfl

 theorem pop_body_exec (count popped : Nat) (flag : Bool)
    (nonroot : 2 ≤ count) (countBound : count ≤ 5793) (poppedBound : popped ≤ 5793) :
    execWith (readAtom LaserFragment.fn_935.locals popProtected levelLengths (topAttributeFetch count flag))
      LaserFragment.fn_935.locals popProtected levelLengths (popEnv count popped) popBody =
      .ok (popAfterEnv count popped flag,none) := by
  have cert := read_sequence (pop_load_exec count popped flag nonroot countBound)
    (read_sequence (pop_decrease_exec count popped flag nonroot countBound)
      (pop_increment_exec count popped flag poppedBound))
  simpa only [pop_body_shape,popLoad,popDecrease,popIncrement,left,right,popBodyCode] using cert

#print axioms pop_loop_shape
#print axioms pop_body_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
