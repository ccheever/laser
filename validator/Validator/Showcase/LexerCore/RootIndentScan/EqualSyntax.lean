import Validator.Showcase.LexerCore.RootIndentScan.LevelRead
import Validator.Showcase.LexerCore.RootIndentScan.NestedSyntax
import Validator.Showcase.LexerCore.Rules.Arithmetic

/-!
[inferred] The equal-indentation arm performs two checked loads and neither
pushes nor pops. The fetch model is separately tied to initialized memory.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — unchanged indentation arm on the frozen IR.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def levelLengths : Name → EvalM Value := fun name =>
  if name = "levels" then .ok (u64 5793) else .error "unknown scalar-prefix buffer"

def topFetch (count indent : Nat) : Symbolic.Fetch := fun name i field =>
  if name = "levels" ∧ i = count-1 ∧ field = "indent" then .ok (u64 indent)
  else .error "not the current top indent"

def equalEnv (s : LexState) (count indent finish pos : Nat) : Env :=
  [("tab@5805",.bool false),("indent@6095",u64 indent)] ++ nestedEnv s count finish pos

def equalIndentEnv (s : LexState) (count indent finish pos : Nat) : Env :=
  [("$assignmentRhs261",u32 0),("s@5117.seen",u64 0),("$assignmentRhs260",u64 0),
   ("$rhs205",u64 indent),("$loadField204",u64 indent),("$index203",u64 (count-1)),
   ("$rhs202",u64 1),("$lhs201",u64 count),("$lhs200",u64 indent),
   ("$rhs189",u64 indent),("$loadField188",u64 indent),("$index187",u64 (count-1)),
   ("$rhs186",u64 1),("$lhs185",u64 count),("$lhs184",u64 indent),
   ("$equalityRight182",u64 0),("$equalityLeft181",u64 s.depth),
   ("bad_col@6782",u32 1),("$initializer180",u32 1)] ++ equalEnv s count indent finish pos

 theorem top_fetch_sound (a : EntryInput) (c : Config) (count paid indent : Nat)
    (buffers : RootBuffers a c) (stack : IndentStack a c a.scratch count paid)
    (equal : levelIndent c a.scratch (count-1) = indent) :
    Symbolic.FetchSound lexerS3 a c.frame c.state.mem c.state.initialized (topFetch count indent) := by
  intro state name idx field i value check mem initialized evaluated fetched
  apply indent_fetch_sound a c count paid buffers stack state name idx field i value check mem initialized evaluated
  unfold topFetch at fetched
  split at fetched
  next inside =>
    rcases inside with ⟨rfl,rfl,rfl⟩
    cases fetched
    simp only [indentFetch,equal,show count-1 < count from by have := stack.1; omega,and_self,↓reduceIte]
  next outside => contradiction

 theorem level_lengths_sound (buffers : RootBuffers a c) :
    ∀ n, Sound (levelLengths n) (eval c.frame c.state (.len n)) := by
  intro name value result
  unfold levelLengths at result
  split at result
  next equal =>
    subst name
    cases result
    simp [eval,root_levels buffers,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next different => contradiction

 theorem equal_indent_exec (s : LexState) (count indent finish pos : Nat)
    (flat : s.depth = 0) (positive : 1 ≤ count) (countBound : count ≤ 5793)
    (indentBound : indent < 2^64) :
    execWith (readAtom LaserFragment.fn_935.locals tabProtected levelLengths (topFetch count indent))
      LaserFragment.fn_935.locals tabProtected levelLengths (equalEnv s count indent finish pos)
      indentationAndSeen = .ok (equalIndentEnv s count indent finish pos,none) := by
  have count64 : count < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have sub : BitVec.ofNat 64 count - BitVec.ofNat 64 1 = BitVec.ofNat 64 (count-1) :=
    ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  simp (maxSteps := 1000000) [indentationAndSeen,left,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,execWith,readAtom,Symbolic.eval,Symbolic.read,tabProtected,
    equalEnv,equalIndentEnv,nestedEnv,LexState.values,flat,topFetch,levelLengths,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Value.asBool,Value.asNat,
    unsigned_eq,unsigned_sub,unsigned_lt,unsigned_gt,sub,safe,subBound,u64,u32,
    Nat.mod_eq_of_lt indentBound,Nat.mod_eq_of_lt count64,Nat.mod_eq_of_lt sub64,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

def equalFlagsEnv (s : LexState) (count indent finish pos : Nat) : Env :=
  [("s@5117.second",u32 0),("$assignmentRhs262",u32 0),("s@5117.first",u32 0)] ++ equalIndentEnv s count indent finish pos

def equalPrepEnv (s : LexState) (count indent finish pos : Nat) : Env :=
  [("$equalityRight264",u32 0),("$equalityLeft263",u32 0)] ++ equalFlagsEnv s count indent finish pos

def equalArgsEnv (s : LexState) (count indent finish pos : Nat) : Env :=
  [("$callArgument266",u64 pos),("$callArgument265",u64 finish)] ++ equalPrepEnv s count indent finish pos

 theorem equal_flags_exec (s : LexState) (count indent finish pos : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (equalIndentEnv s count indent finish pos)
      classificationReset = .ok (equalFlagsEnv s count indent finish pos,none) := by
  simp (maxSteps := 1000000) [classificationReset,left,right,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,
    equalFlagsEnv,equalIndentEnv,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,u32,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem equal_prep_exec (s : LexState) (count indent finish pos : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (equalFlagsEnv s count indent finish pos)
      scanPreparation = .ok (equalPrepEnv s count indent finish pos,none) := by
  simp (maxSteps := 1000000) [scanPreparation,scanConditional,left,right,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,
    LaserFragment.stmt_935_0,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,
    equalPrepEnv,equalFlagsEnv,equalIndentEnv,equalEnv,nestedEnv,LexState.values,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,u32,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem equal_condition (s : LexState) (count indent finish pos : Nat) :
    Symbolic.eval (equalPrepEnv s count indent finish pos) Symbolic.noLengths scanCondition = .ok (.bool true) := by
  rfl

 theorem equal_arguments_exec (s : LexState) (count indent finish pos : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals tabProtected Symbolic.noLengths (equalPrepEnv s count indent finish pos)
      scanArguments = .ok (equalArgsEnv s count indent finish pos,none) := by
  simp [scanArguments,Symbolic.exec,Symbolic.eval,Symbolic.read,tabProtected,equalArgsEnv,
    equalPrepEnv,equalFlagsEnv,equalIndentEnv,equalEnv,nestedEnv,LaserFragment.fn_935,u64,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms top_fetch_sound
#print axioms equal_indent_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
