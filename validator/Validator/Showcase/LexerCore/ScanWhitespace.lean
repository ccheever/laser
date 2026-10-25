import Validator.Showcase.LexerCore.ScanHeader
import Validator.Showcase.LexerCore.ScanPrefixCode
import Validator.Showcase.LexerCore.SourceFacts
import Validator.Showcase.LexerCore.Rules.ControlRead
import Validator.Showcase.LexerCore.Rules.EnvFacts
import Validator.Showcase.LexerCore.Rules.Certificates

/-!
[inferred] The whitespace continue edge is a checked frozen-IR segment, with
an initialized source load and strict cursor/rank progress.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — independent continue-edge obligations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- This exact subtree contains the initial load, space/comment tests and
begin capture. Its whitespace branch exits before the comment lookahead. -/
def front : Stmt := match body with
  | .seq (.seq first _) _ => first
  | _ => .skip

def afterWhite : Stmt := match front with
  | .seq _ (.seq (.seq _ rest) _) => rest
  | _ => .skip

def captureBegin : Stmt := match front with
  | .seq _ (.seq _ rest) => rest
  | _ => .skip

theorem front_code : front =
    .seq readPrefixCode (.seq (.seq whitespaceBranchCode afterWhite) captureBegin) := rfl

def scanEnv (s : LexState) (cursor finish badCol : Nat) : Env :=
  s.values "s@1319" ++ [("i@1393",u64 cursor),("end@1289",u64 finish),
    ("bad_col@1360",u32 badCol)]

def scanExec (locals : List Local) (a : EntryInput) (m : Mem) (env : Env) (stmt : Stmt) : EvalM (Env × Flow) :=
  execControl (controlReadAtom locals scanReadonly (sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)) locals scanReadonly (sourceLengths a) env stmt

def readEnv (s : LexState) (cursor finish badCol : Nat) (byte : BitVec 8) : Env :=
  [("c@1484",.bits .w8 byte),("$initializer5",.bits .w8 byte),
    ("$loadField4",.bits .w8 byte),("$index3",u64 cursor)] ++ scanEnv s cursor finish badCol

theorem read_prefix_exec (locals : List Local) (decls : PrefixDeclarations locals) (a : EntryInput) (m : Mem) (s : LexState)
    (cursor finish badCol : Nat) (hn : a.n ≤ 16777214)
    (inside : cursor < finish) (finishBound : finish ≤ a.n) :
    scanExec locals a m (scanEnv s cursor finish badCol) readPrefixCode =
      .ok (readEnv s cursor finish badCol (m (a.source+BitVec.ofNat 64 cursor)),.normal) := by
  rcases decls with ⟨decl_0,decl_1,decl_2,decl_3,decl_4,decl_5,decl_6,decl_7,decl_8,decl_9,decl_10,decl_11,decl_12,decl_13⟩
  have loadBound : cursor < a.n+64 := by omega
  simp (disch := omega) [loadBound,scanExec,readPrefixCode,readEnv,scanEnv,LexState.values,
    scanReadonly,decl_0,decl_1,decl_2,decl_3,
    execControl,controlReadAtom,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
    byteFetch,u64,Ty.accepts,Value.asNat,Value.asBool,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,
    unsigned_lt,Width.bits,Nat.mod_eq_of_lt]

def spacePrepCode : Stmt := match whitespaceBranchCode with
  | .ite prep _ _ _ => prep
  | _ => .skip

def spaceAdvanceCode : Stmt := match whitespaceBranchCode with
  | .ite _ _ advance _ => advance
  | _ => .skip

theorem space_branch_code : whitespaceBranchCode =
    .ite spacePrepCode (.local "$shortCircuitResult10") spaceAdvanceCode .skip := rfl

def spacePrepEnv32 (s : LexState) (cursor finish badCol : Nat) : Env :=
  [("$shortCircuitResult10",.bool true),("$shortCircuitLeft9",.bool true),
    ("$equalityRight8",u8 32),("$equalityLeft7",u8 32),("$eagerPredicateArgument6",u8 32)] ++
    readEnv s cursor finish badCol 32

def spacePrepEnv9 (s : LexState) (cursor finish badCol : Nat) : Env :=
  [("$shortCircuitResult10",.bool true),("$equalityRight12",u8 9),("$equalityLeft11",u8 9),
    ("$shortCircuitResult10",.bool false),("$shortCircuitLeft9",.bool false),
    ("$equalityRight8",u8 32),("$equalityLeft7",u8 9),("$eagerPredicateArgument6",u8 9)] ++
    readEnv s cursor finish badCol 9

theorem space_prep32_exec (locals : List Local) (decls : PrefixDeclarations locals)
    (a : EntryInput) (m : Mem) (s : LexState) (cursor finish badCol : Nat) :
    scanExec locals a m (readEnv s cursor finish badCol 32) spacePrepCode =
      .ok (spacePrepEnv32 s cursor finish badCol,.normal) := by
  rcases decls with ⟨d0,d1,d2,d3,d4,d5,d6,d7,d8,d9,d10,d11,d12,d13⟩
  simp [spacePrepEnv32,scanExec,spacePrepCode,whitespaceBranchCode,
    scanReadonly,d4,d5,d6,d7,d8,d9,d10,execControl,controlReadAtom,
    readEnv,scanEnv,LexState.values,Symbolic.eval,Symbolic.read,List.find?,
    u64,u8,Ty.accepts,Value.asBool,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,
    unsigned_eq,bits_beq,Width.bits]

theorem space_prep9_exec (locals : List Local) (decls : PrefixDeclarations locals)
    (a : EntryInput) (m : Mem) (s : LexState) (cursor finish badCol : Nat) :
    scanExec locals a m (readEnv s cursor finish badCol 9) spacePrepCode =
      .ok (spacePrepEnv9 s cursor finish badCol,.normal) := by
  rcases decls with ⟨d0,d1,d2,d3,d4,d5,d6,d7,d8,d9,d10,d11,d12,d13⟩
  simp [spacePrepEnv9,scanExec,spacePrepCode,whitespaceBranchCode,
    scanReadonly,d4,d5,d6,d7,d8,d9,d10,execControl,controlReadAtom,
    readEnv,scanEnv,LexState.values,Symbolic.eval,Symbolic.read,List.find?,
    u64,u8,Ty.accepts,Value.asBool,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,
    unsigned_eq,bits_beq,Width.bits]

def advancedEnv (env : Env) (cursor : Nat) : Env :=
  [("i@1393",u64 (cursor+1)),("$assignmentRhs14",u64 1),("$compoundPlace13",u64 cursor)] ++ env

theorem size_increment_value (cursor : Nat) :
    evalBinary .add .unsigned (u64 cursor) (u64 1) = .ok (u64 (cursor+1)) := by
  dsimp only [u64]
  rw [unsigned_add]
  congr 1
  exact congrArg (Value.bits .w64) (BitVec.ofNat_add cursor 1 (n := 64)).symm

theorem space_advance_exec (locals : List Local) (decls : PrefixDeclarations locals)
    (a : EntryInput) (m : Mem) (env : Env) (cursor : Nat)
    (readCursor : Symbolic.read env "i@1393" = .ok (u64 cursor))
    (bound : cursor+1 ≤ 9007199254740991) :
    scanExec locals a m env spaceAdvanceCode = .ok (advancedEnv env cursor,.continueLoop) := by
  rcases decls with ⟨d0,d1,d2,d3,d4,d5,d6,d7,d8,d9,d10,d11,d12,d13⟩
  let atom := controlReadAtom locals scanReadonly (sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)
  let env1 := ("$compoundPlace13",u64 cursor)::env
  let env2 := ("$assignmentRhs14",u64 1)::env1
  let env3 := ("i@1393",u64 (cursor+1))::env2
  have dc : locals.find? (·.name == "$compoundPlace13") =
      some ⟨"$compoundPlace13",.int .w64 .unsigned .size,"$compoundPlace13"⟩ := by
    simpa only [BEq.beq] using d11
  have dr : locals.find? (·.name == "$assignmentRhs14") =
      some ⟨"$assignmentRhs14",.int .w64 .unsigned .size,"$assignmentRhs14"⟩ := by
    simpa only [BEq.beq] using d12
  have di : locals.find? (·.name == "i@1393") =
      some ⟨"i@1393",.int .w64 .unsigned .size,"i@1393"⟩ := by
    simpa only [BEq.beq] using d13
  have first : execControl atom locals scanReadonly (sourceLengths a) env
      (.assign "$compoundPlace13" (.local "i@1393")) = .ok (env1,.normal) :=
    cert_assign readCursor dc (by decide) (by rfl)
  have second : execControl atom locals scanReadonly (sourceLengths a) env1
      (.assign "$assignmentRhs14" (.lit (.bits .w64 1))) = .ok (env2,.normal) :=
    cert_assign rfl dr (by decide) (by rfl)
  have readComp : Symbolic.read env2 "$compoundPlace13" = .ok (u64 cursor) := by
    simp [env2,env1,Symbolic.read_cons]
  have readRhs : Symbolic.read env2 "$assignmentRhs14" = .ok (u64 1) := by
    simp [env2,Symbolic.read_cons]
  have guardEval : Symbolic.eval env2 (sourceLengths a)
      (.safe .add .unsigned (.local "$compoundPlace13") (.local "$assignmentRhs14")
        0 9007199254740991) = .ok (.bool true) := by
    simp only [Symbolic.eval,readComp,readRhs,Bind.bind,Except.bind]
    rw [show safeResult .add .unsigned (u64 cursor) (u64 1) 0 9007199254740991 = .ok true
      from safe_size_add cursor 1 bound]
    rfl
  have sumEval : Symbolic.eval env2 (sourceLengths a)
      (.binary .add .unsigned (.local "$compoundPlace13") (.local "$assignmentRhs14")) =
        .ok (u64 (cursor+1)) := by
    simp only [Symbolic.eval,readComp,readRhs,Bind.bind,Except.bind]
    exact size_increment_value cursor
  have guardExec := cert_guard (atom := atom) (locals := locals) (readonly := scanReadonly)
    (site := (⟨"lexer.lsr",65,7,[]⟩ : Site)) (code := "E_OVERFLOW") guardEval
  have increment : execControl atom locals scanReadonly (sourceLengths a) env2
      (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace13") (.local "$assignmentRhs14"))) =
        .ok (env3,.normal) := cert_assign sumEval di (by decide) (by rfl)
  have continueExec : execControl atom locals scanReadonly (sourceLengths a) env3 .continueLoop =
      .ok (env3,.continueLoop) := rfl
  change execControl atom locals scanReadonly (sourceLengths a) env spaceAdvanceCode = _
  have shape : spaceAdvanceCode =
      .seq (.seq (.assign "$compoundPlace13" (.local "i@1393"))
        (.assign "$assignmentRhs14" (.lit (.bits .w64 1))))
      (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace13") (.local "$assignmentRhs14")
          0 9007199254740991) ⟨"lexer.lsr",65,7,[]⟩ "E_OVERFLOW")
        (.seq (.assign "i@1393" (.binary .add .unsigned
          (.local "$compoundPlace13") (.local "$assignmentRhs14"))) .continueLoop)) := rfl
  rw [shape]
  exact cert_seq (cert_seq first second) (cert_seq guardExec (cert_seq increment continueExec))

 theorem whitespace_branch_exec (locals : List Local) (decls : PrefixDeclarations locals)
    (a : EntryInput) (m : Mem) (s : LexState) (cursor finish badCol : Nat)
    (byte : BitVec 8) (hn : a.n ≤ 16777214)
    (inside : cursor < finish) (finishBound : finish ≤ a.n)
    (space : byte = 32 ∨ byte = 9) :
    ∃ env', scanExec locals a m (readEnv s cursor finish badCol byte) whitespaceBranchCode =
      .ok (env',.continueLoop) ∧
      (∀ nv ∈ s.values "s@1319" ++ [("i@1393",u64 (cursor+1)),
        ("end@1289",u64 finish),("bad_col@1360",u32 badCol)],
        Symbolic.read env' nv.1 = .ok nv.2) := by
  have bound : cursor+1 ≤ 9007199254740991 := by omega
  rcases space with rfl | rfl
  · refine ⟨advancedEnv (spacePrepEnv32 s cursor finish badCol) cursor,?_,?_⟩
    · have prepExec := space_prep32_exec locals decls a m s cursor finish badCol
      have advanceExec := space_advance_exec locals decls a m
        (spacePrepEnv32 s cursor finish badCol) cursor
        (by simp [spacePrepEnv32,readEnv,scanEnv,LexState.values,Symbolic.read,Option.toExcept]) bound
      simp only [scanExec,space_branch_code,execControl] at prepExec advanceExec ⊢
      rw [prepExec]
      simp only [Bind.bind,Except.bind]
      simpa only [Symbolic.eval,
        show Symbolic.read (spacePrepEnv32 s cursor finish badCol) "$shortCircuitResult10" =
          .ok (.bool true) from rfl, Value.asBool, Bind.bind,Except.bind,Pure.pure,Except.pure,
        Bool.true_eq,↓reduceIte] using advanceExec
    · simp [advancedEnv,spacePrepEnv32,readEnv,scanEnv,LexState.values,Symbolic.read,Option.toExcept]
  · refine ⟨advancedEnv (spacePrepEnv9 s cursor finish badCol) cursor,?_,?_⟩
    · have prepExec := space_prep9_exec locals decls a m s cursor finish badCol
      have advanceExec := space_advance_exec locals decls a m
        (spacePrepEnv9 s cursor finish badCol) cursor
        (by simp [spacePrepEnv9,readEnv,scanEnv,LexState.values,Symbolic.read,Option.toExcept]) bound
      simp only [scanExec,space_branch_code,execControl] at prepExec advanceExec ⊢
      rw [prepExec]
      simp only [Bind.bind,Except.bind]
      simpa only [Symbolic.eval,
        show Symbolic.read (spacePrepEnv9 s cursor finish badCol) "$shortCircuitResult10" =
          .ok (.bool true) from rfl, Value.asBool, Bind.bind,Except.bind,Pure.pure,Except.pure,
        Bool.true_eq,↓reduceIte] using advanceExec
    · simp [advancedEnv,spacePrepEnv9,readEnv,scanEnv,LexState.values,Symbolic.read,Option.toExcept]

 theorem front_whitespace_exec (a : EntryInput) (m : Mem) (s : LexState)
    (cursor finish badCol : Nat) (hn : a.n ≤ 16777214)
    (inside : cursor < finish) (finishBound : finish ≤ a.n)
    (space : spaceByte (byteAt a m cursor) = true) :
    ∃ env', scanExec LaserFragment.fn_934.locals a m (scanEnv s cursor finish badCol) front = .ok (env',.continueLoop) ∧
      (∀ nv ∈ s.values "s@1319" ++ [("i@1393",u64 (cursor+1)),
        ("end@1289",u64 finish),("bad_col@1360",u32 badCol)],
        Symbolic.read env' nv.1 = .ok nv.2) := by
  have memSpace : m (a.source+BitVec.ofNat 64 cursor) = 32 ∨
      m (a.source+BitVec.ofNat 64 cursor) = 9 := by
    have value : byteAt a m cursor = 32 ∨ byteAt a m cursor = 9 := by
      simpa only [spaceByte,Bool.or_eq_true,beq_iff_eq] using space
    rcases value with h | h
    · left; apply BitVec.eq_of_toNat_eq; simpa [byteAt] using h
    · right; apply BitVec.eq_of_toNat_eq; simpa [byteAt] using h
  obtain ⟨env',exec,lookups⟩ := whitespace_branch_exec LaserFragment.fn_934.locals frozen_prefix_declarations a m s cursor finish badCol _ hn inside finishBound memSpace
  refine ⟨env',?_,lookups⟩
  change execControl _ _ _ _ _ front = _
  rw [front_code]
  simp only [execControl,show execControl _ _ _ _ _ readPrefixCode = _ from
    read_prefix_exec LaserFragment.fn_934.locals frozen_prefix_declarations a m s cursor finish badCol hn inside finishBound,
    Bind.bind,Except.bind]
  simp only [scanExec] at exec
  rw [exec]
  rfl

/-- Transfer the small certificates to the real machine and re-establish the
outer invariant at the pending continue, with a strictly smaller byte rank. -/
theorem front_whitespace_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_934.locals)
    (distinct : CellDistinct c.frame)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (space : spaceByte (byteAt a c.state.mem cursor) = true) :
    ∃ t, Checked lexerS3 a front c .continueLoop [] t ∧ t.frame = c.frame ∧
      ReadEffect scanReadonly c.frame c.state t.state ∧
      ScanInvariant a t initial current start finish (cursor+1) available ∧
      (∀ mode, loopExit mode t.todo = loopExit mode c.todo) ∧
      finish-(cursor+1) < finish-cursor := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,inputs,⟨badCol,badRead,badLower,badUpper⟩,
    tokPrefix,credit,room,tail⟩
  have envInputs : Inputs c (scanEnv current cursor finish badCol) := by
    intro nv member
    simp only [scanEnv,List.mem_append,List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
    rcases member with hs | rfl | rfl | rfl
    · exact inputs nv (List.mem_append_left _ hs)
    · exact inputs _ (by simp)
    · exact endRead _ (by simp)
    · exact badRead _ (by simp)
  obtain ⟨env',executed,lookups⟩ := front_whitespace_exec a c.state.mem current cursor finish badCol
    src.1.1.1 inside finishBound space
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a front c
    shape distinct (agrees_of_inputs envInputs) (source_lengths src) (source_fetch src) executed
  have reads : Inputs t (current.values "s@1319" ++ [("i@1393",u64 (cursor+1)),
      ("end@1289",u64 finish),("bad_col@1360",u32 badCol)]) := inputs_of_agrees agree lookups
  have newInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 (cursor+1))]) := by
    intro nv hm
    simp only [List.mem_append,List.mem_singleton] at hm
    rcases hm with hs | rfl
    · exact reads nv (List.mem_append_left _ hs)
    · exact reads _ (by simp)
  have newBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv hm
    simp only [List.mem_singleton] at hm
    subst nv
    exact reads _ (by simp)
  refine ⟨t,checked,frame,effect,?_,stack,by omega⟩
  refine ⟨source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1,
    tokens_of_same_bytes tokens frame effect.1.2.1 effect.1.2.2.1,
    pool_of_same_bytes pool frame effect.1.2.1 effect.1.2.2.1,
    bounded,by omega,by omega,finishBound,nref,line,base,by omega,by omega,ntok,
    newInputs,⟨badCol,newBad,badLower,badUpper⟩,
    tokenPrefix_of_same_bytes tokPrefix effect.1.2.1 effect.1.2.2.1,credit,by omega,?_⟩
  rcases tail with ⟨committed,slots,capacity⟩
  exact ⟨committed,by omega,capacity⟩

#print axioms front_whitespace_exec
#print axioms front_whitespace_checked
end Validator.Showcase.FragmentV1.Lexer.Scan
