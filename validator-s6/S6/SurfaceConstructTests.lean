import S6.SurfaceProgram
import S6.SurfaceExecute
import S6.SurfaceCallPaths

/-!
[observed] Construct regressions independent of the lexer function names. These
cover ordered reservations, aliases, copy-out on traps, arithmetic endpoints and
captured range bounds, supplementing the frozen-IR differential cases.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — generic construct meaning.
-/
namespace S6.Tests.Construct
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option cbv.maxSteps 2000000

def empty : Surface.Context := {
  locals := [("x",Val.nat .size 3),("r",.record [("n",Val.nat .size 7)]),
    ("limit",Val.nat .size 3),("count",Val.nat .size 0),("j",Val.nat .size 99)],
  buffers := [],heap := {mem := fun _ => 170,initialized := fun _ => false} }

def bump : Surface.Function := {
  name := "bump",params := [⟨"a",.int .size,true⟩],result := some (.int .size),
  body := [.addAssign (.local "a") (.num .size 1),.result (.var "a")] }

def pair : Surface.Function := {
  name := "pair",params := [⟨"a",.int .size,true⟩,⟨"b",.int .size,true⟩],result := none,
  body := [.addAssign (.local "a") (.num .size 1),.addAssign (.local "b") (.num .size 2)] }

def readAfter : Surface.Function := {
  name := "readAfter",params := [⟨"a",.int .size,true⟩,⟨"b",.int .size,false⟩],result := none,body := [] }

def change : Surface.Function := {
  name := "change",params := [⟨"a",.int .size,true⟩,⟨"b",.named "R",true⟩],result := none,
  body := [.addAssign (.local "a") (.num .size 1),.addAssign (.field "b" "n") (.num .size 2)] }

def changeTrap : Surface.Function := {change with
  name := "changeTrap",
  body := change.body ++ [.assert_ (.boolean false)]}

def readonly : Surface.Function := {
  name := "readonly",params := [⟨"a",.int .size,false⟩],result := none,
  body := [.set (.local "a") (.num .size 0)] }

def snapshot : Surface.Function := {
  name := "snapshot",params := [⟨"before",.int .size,false⟩,⟨"a",.int .size,true⟩],result := some (.int .size),
  body := [.addAssign (.local "a") (.num .size 1),.result (.var "before")] }

def snapshotRecord : Surface.Function := {
  name := "snapshotRecord",params := [⟨"before",.named "R",false⟩,⟨"a",.named "R",true⟩],result := some (.int .size),
  body := [.addAssign (.field "a" "n") (.num .size 1),.result (.field "before" "n")] }

def program : Surface.Program := [bump,pair,readAfter,change,changeTrap,readonly,snapshot,snapshotRecord]

def natAt (c : Surface.Context) (name : String) : Option Nat :=
  match c.read name with | .ok v => v.asNat.toOption | _ => none

def fieldAt (c : Surface.Context) (root field : String) : Option Nat :=
  match c.read root >>= fun v => getField v field with
  | .ok v => v.asNat.toOption | _ => none

def succeeds (ss : List Surface.Stmt) (check : Surface.Context → Bool) : Bool :=
  match execute fullLayouts program 4000 ss empty with
  | .ok (_,c) => check c
  | _ => false

def traps (ss : List Surface.Stmt) (code : String) (check : Surface.Context → Bool := fun _ => true) : Bool :=
  match executeOutcome fullLayouts program 4000 ss empty with
  | .ok m => match m.control with
    | .failed (.trap actual) => m.stack.isEmpty && actual == code && check m.context
    | _ => false
  | _ => false

def tokenBuffer (name region : String) (base : Nat) (writable : Bool := true) : Buffer :=
  ⟨name,region,.tokens,BitVec.ofNat 64 base,1,"Token",writable⟩

def buffers : Surface.Context := {empty with buffers :=
  [tokenBuffer "xs" "shared" 4096,tokenBuffer "ys" "shared" 4096,tokenBuffer "zs" "other" 8192,
   tokenBuffer "ro" "readonly" 12288 false,tokenBuffer "localName" "x" 16384]}

def both : Surface.Function := {
  name := "both",params := [⟨"a",.tokens,true⟩,⟨"b",.tokens,true⟩],result := none,
  body := [.set (.element "a" (.num .size 0) "start") (.num .u32 1),
    .set (.element "b" (.num .size 0) "end") (.num .u32 2)] }

def bufferRead : Surface.Function := {
  name := "bufferRead",params := [⟨"a",.tokens,true⟩,⟨"v",.int .u32,false⟩],result := none,body := [] }

def bufferShared : Surface.Function := {
  name := "bufferShared",params := [⟨"a",.tokens,false⟩,⟨"b",.tokens,true⟩],result := none,body := [] }

def mix : Surface.Function := {
  name := "mix",params := [⟨"a",.int .size,true⟩,⟨"b",.tokens,true⟩],result := none,
  body := [.addAssign (.local "a") (.num .size 1)] }

def bufferResult (fn : String) (args : List Surface.Expr) (trap : Bool) : Bool :=
  let p := [both,bufferRead,bufferShared,mix]
  match executeOutcome fullLayouts p 200 [ .invoke fn args ] buffers with
  | .ok m => if trap then match m.control with
      | .failed (.trap "E_ACCESS_CONFLICT") => m.stack.isEmpty && m.context.reservations.isEmpty && m.localLoans.isEmpty
      | _ => false
    else match m.control with
      | .flow .normal => m.stack.isEmpty
      | _ => false
  | _ => false

def bump32 : Surface.Function := {bump with
  name := "bump32",result := some (.int .u32),
  body := [.addAssign (.local "a") (.num .size 1),.result (.num .u32 9)]}

def deep (n : Nat) (e : Surface.Expr) : Surface.Expr :=
  match n with | 0 => e | n+1 => .group (deep n e)

def indexedAssignments : Bool :=
  let c := buffers.set "x" (Val.nat .size 0)
  let c := {c with buffers := c.buffers.map (fun b => {b with length := 2})}
  let check := fun (ss : List Surface.Stmt) (x addr value : Nat) =>
    match execute fullLayouts (bump32 :: program) 4000 ss c with
    | .ok (_,t) => natAt t "x" == some x &&
        t.heap.mem.readLE (BitVec.ofNat 64 addr) 4 == BitVec.ofNat 32 value
    | _ => false
  check [.set (.element "xs" (.call "bump" [.var "x"]) "start") (.num .u32 7)] 1 4112 7 &&
  check [.set (.element "xs" (.var "x") "start") (.call "bump32" [.var "x"])] 1 4096 9 &&
  check [.set (.element "xs" (deep 1100 (.num .size 0)) "start") (.num .u32 8)] 0 4096 8

def tests : List (String × Bool) := [
  ("invariant checked before false condition",traps
    [.loop (.boolean false) (.boolean false) (.num .size 0) []] "E_INVARIANT_FAILED"),
  ("invariant after normal body",traps
    [.loop (.boolean true) (.binary .gt (.var "x") (.num .size 0)) (.var "x")
      [.set (.local "x") (.num .size 0)]] "E_INVARIANT_FAILED"),
  ("invariant after continue body",traps
    [.loop (.boolean true) (.binary .gt (.var "x") (.num .size 0)) (.var "x")
      [.set (.local "x") (.num .size 0),.continueLoop]] "E_INVARIANT_FAILED"),
  ("invariant after break body",traps
    [.loop (.boolean true) (.binary .gt (.var "x") (.num .size 0)) (.var "x")
      [.set (.local "x") (.num .size 0),.breakLoop]] "E_INVARIANT_FAILED"),
  ("return bypasses body-exit invariant",succeeds
    [.loop (.boolean true) (.binary .gt (.var "x") (.num .size 0)) (.var "x")
      [.set (.local "x") (.num .size 0),.earlyReturn (.num .size 7)]]
    (fun c => natAt c "x" == some 0)),
  ("decreases skipped on false condition",succeeds
    [.loop (.boolean false) (.boolean true) (.unwrap .noneSize) []] (fun _ => true)),
  ("negative decreases",traps
    [.loop (.boolean true) (.boolean true) (.unary .neg (.num .i53 1)) []] "E_DECREASES_FAILED"),
  ("nondecreasing measure",traps
    [.loop (.boolean true) (.boolean true) (.num .size 0) []] "E_DECREASES_FAILED"),
  ("growing measure",traps
    [.loop (.boolean true) (.boolean true) (.var "x") [.addAssign (.local "x") (.num .size 1)]]
    "E_DECREASES_FAILED"),
  ("invariant expression trap preserved",traps
    [.loop (.boolean false) (.binary .eq (.binary .add (.num .size 9007199254740991)
      (.num .size 1)) (.num .size 0)) (.num .size 0) []] "E_OVERFLOW"),
  ("decreases expression trap preserved",traps
    [.loop (.boolean true) (.boolean true) (.unwrap .noneSize) []] "E_UNWRAP_NONE"),
  ("nonexhaustive match code",traps [.letMut "z" (.matchNat (.num .size 0) [])]
    "E_NONEXHAUSTIVE_MATCH"),
  ("read-only buffer store code",match executeOutcome fullLayouts program 100
      [.set (.element "ro" (.num .size 0) "start") (.num .u32 0)] buffers with
    | .ok {control := .failed (.trap "E_ACCESS_CONFLICT"),stack := [],..} => true | _ => false),
  ("out-of-range store code",match executeOutcome fullLayouts program 100
      [.set (.element "xs" (.num .size 1) "start") (.num .u32 0)] buffers with
    | .ok {control := .failed (.trap "E_INDEX_OUT_OF_RANGE"),stack := [],..} => true | _ => false),
  ("scalar inout and call value",succeeds
    [.binding false "y" none (.call "bump" [.var "x"])]
    (fun c => natAt c "x" == some 4 && natAt c "y" == some 4 && natAt c "a" == none)),
  ("copy before later mutable borrow",succeeds
    [.binding false "y" none (.call "snapshot" [.var "x",.var "x"])]
    (fun c => natAt c "x" == some 4 && natAt c "y" == some 3)),
  ("record copy before later mutable borrow",succeeds
    [.binding false "y" none (.call "snapshotRecord" [.var "r",.var "r"])]
    (fun c => fieldAt c "r" "n" == some 8 && natAt c "y" == some 7)),
  ("nested effectful argument",succeeds
    [.binding false "y" none (.call "snapshot" [.call "bump" [.var "x"],.var "x"])]
    (fun c => natAt c "x" == some 5 && natAt c "y" == some 4)),
  ("parenthesized scalar root",succeeds [.invoke "change" [.group (.var "x"),.var "r"]]
    (fun c => natAt c "x" == some 4 && fieldAt c "r" "n" == some 9)),
  ("distinct buffer roots",bufferResult "both" [.var "xs",.var "zs"] false),
  ("aliased mutable buffer roots",bufferResult "both" [.var "xs",.var "ys"] true),
  ("read after mutable buffer",bufferResult "bufferRead" [.var "xs",.element "ys" (.num .size 0) "start"] true),
  ("mutable after read buffer",bufferResult "bufferShared" [.var "xs",.var "ys"] true),
  ("readonly mutable buffer",bufferResult "both" [.var "xs",.var "ro"] true),
  ("region and local root namespaces",bufferResult "mix" [.var "x",.var "localName"] false),
  ("index evaluation and prepared target order",indexedAssignments),
  ("two mutable roots",succeeds [.invoke "change" [.var "x",.var "r"]]
    (fun c => natAt c "x" == some 4 && fieldAt c "r" "n" == some 9)),
  ("copy-out on trap",traps [.invoke "changeTrap" [.var "x",.var "r"]] "E_ASSERT_FAILED"
    (fun c => natAt c "x" == some 4 && fieldAt c "r" "n" == some 9 && natAt c "a" == none)),
  ("duplicate scalar mutable root",traps [.invoke "pair" [.var "x",.var "x"]] "E_ACCESS_CONFLICT"),
  ("read after mutable root",traps [.invoke "readAfter" [.var "x",.var "x"]] "E_ACCESS_CONFLICT"),
  ("record read after mutable root",traps [.invoke "change" [.var "r",.field "r" "n"]] "E_ACCESS_CONFLICT"),
  ("skipped later root read",succeeds [.invoke "readAfter" [.var "x",
    .conditional (.boolean false) (.var "x") (.num .size 1)]] (fun c => natAt c "x" == some 3)),
  ("readonly scalar argument",traps [.invoke "readonly" [.var "x"]] "E_ACCESS_CONFLICT"),
  ("captured range bounds",succeeds [.forRange "j" (.num .size 0) (.var "limit")
    [.subAssign (.local "limit") (.num .size 1),.addAssign (.local "count") (.num .size 1)]]
    (fun c => natAt c "count" == some 3 && natAt c "limit" == some 0 && natAt c "j" == some 99)),
  ("range continue",succeeds [.forRange "j" (.num .size 0) (.num .size 3)
    [.addAssign (.local "count") (.num .size 1),.continueLoop,.assert_ (.boolean false)]]
    (fun c => natAt c "count" == some 3)),
  ("range break",succeeds [.forRange "j" (.num .size 0) (.num .size 3)
    [.addAssign (.local "count") (.num .size 1),.breakLoop,.assert_ (.boolean false)]]
    (fun c => natAt c "count" == some 1 && natAt c "j" == some 99)),
  ("record field pun reads its name",succeeds [.letMut "z" (.record "R" [("x",.var "absent",true)])]
    (fun c => fieldAt c "z" "x" == some 3)),
  ("Option<size> unwrap trap",traps [.letMut "z" (.unwrap .noneSize)] "E_UNWRAP_NONE"),
  ("conditional skips trap",succeeds [.letMut "z" (.conditional (.boolean true) (.num .size 7) (.unwrap .noneSize))]
    (fun c => natAt c "z" == some 7)),
  ("not and short circuit",succeeds [.assert_ (.binary .andThen (.unary .not (.boolean false))
    (.binary .orElse (.boolean true) (.unwrap .noneSize)))] (fun _ => true))]

/-- Independent expected codes cover each trap-producing operation family. A
mere agreement between two interpreters would not catch their shared typo. -/
def trapProducerTests : List (String × Bool) := [
  ("assertion code oracle",traps [.assert_ (.boolean false)] "E_ASSERT_FAILED"),
  ("index code oracle",match executeOutcome fullLayouts program 100
      [.set (.element "xs" (.num .size 1) "start") (.num .u32 0)] buffers with
    | .ok {control := .failed (.trap "E_INDEX_OUT_OF_RANGE"),stack := [],..} => true | _ => false),
  ("decreases code oracle",traps [.loop (.boolean true) (.boolean true) (.num .size 0) []] "E_DECREASES_FAILED"),
  ("match code oracle",traps [.letMut "z" (.matchNat (.num .size 0) [])] "E_NONEXHAUSTIVE_MATCH"),
  ("pure evaluator match code",match Surface.eval fullLayouts program 2 empty (.matchNat (.num .size 0) []) with
    | .error (.trap "E_NONEXHAUSTIVE_MATCH") => true | _ => false),
  ("pure evaluator literal code",match Surface.eval fullLayouts program 2 empty (.num .u8 256) with
    | .error (.trap "E_OVERFLOW") => true | _ => false),
  ("pure evaluator negative literal code",match Surface.eval fullLayouts program 2 empty
      (.unary .neg (.num .i64 9223372036854775809)) with
    | .error (.trap "E_OVERFLOW") => true | _ => false),
  ("literal overflow code",traps [.letMut "z" (.num .u8 256)] "E_OVERFLOW"),
  ("unsigned multiply overflow code",traps [.letMut "z" (.binary .mul (.num .u8 255) (.num .u8 2))] "E_OVERFLOW"),
  ("unsigned add overflow code",traps [.letMut "z" (.binary .add (.num .u8 255) (.num .u8 1))] "E_OVERFLOW"),
  ("unsigned subtraction overflow code",traps [.letMut "z" (.binary .sub (.num .size 0) (.num .size 1))] "E_OVERFLOW"),
  ("right shift overflow code",traps [.letMut "z" (.binary .shr (.num .u8 0) (.num .i53 8))] "E_OVERFLOW"),
  ("left shift count overflow code",traps [.letMut "z" (.binary .shl (.num .u8 0) (.num .i53 8))] "E_OVERFLOW"),
  ("left shift result overflow code",traps [.letMut "z" (.binary .shl (.num .u8 128) (.num .i53 1))] "E_OVERFLOW"),
  ("signed shift count overflow code",traps [.letMut "z" (.binary .shr (.num .i64 0) (.unary .neg (.num .i53 1)))] "E_OVERFLOW"),
  ("signed add overflow code",traps [.letMut "z" (.binary .add (.num .i64 9223372036854775807) (.num .i64 1))] "E_OVERFLOW"),
  ("signed sub overflow code",traps [.letMut "z" (.binary .sub (.unary .neg (.num .i64 9223372036854775808)) (.num .i64 1))] "E_OVERFLOW"),
  ("signed mul overflow code",traps [.letMut "z" (.binary .mul (.num .i64 9223372036854775807) (.num .i64 2))] "E_OVERFLOW"),
  ("signed neg overflow code",traps [.letMut "z" (.unary .neg (.unary .neg (.num .i64 9223372036854775808)))] "E_OVERFLOW"),
  ("cast overflow code",traps [.letMut "z" (.cast (.num .size 256) .u8)] "E_OVERFLOW"),
  ("u32 Option unwrap code",traps [.letMut "z" (.unwrap (.tryU32 (.num .size 4294967296)))] "E_UNWRAP_NONE"),
  ("readonly record write code",traps [.binding false "r" none (.var "r"),.set (.field "r" "n") (.num .size 0)] "E_ACCESS_CONFLICT"),
  ("readonly scalar inout code",traps [.binding false "x" none (.var "x"),.binding true "z" none (.call "bump" [.var "x"])] "E_ACCESS_CONFLICT"),
  ("all invariant clauses checked",traps [.annotatedLoop (.boolean false) [.boolean true,.boolean false]
      (.num .size 0) []] "E_INVARIANT_FAILED"),
  ("post-body invariant precedes false condition",traps
      [.loop (.binary .gt (.var "x") (.num .size 0)) (.binary .gt (.var "x") (.num .size 0))
        (.var "x") [.set (.local "x") (.num .size 0)]] "E_INVARIANT_FAILED"),
  ("raw bit-or source range code",match checkedBinary .bitOr (Val.nat .size 9007199254740992) (Val.nat .size 0) with
      | .error (.trap "E_OVERFLOW") => true | _ => false),
  ("oversized descriptor length code",match executeOutcome fullLayouts program 100 [.letMut "z" (.len "xs")]
      {buffers with buffers := buffers.buffers.map (fun b => {b with length := 9007199254740992})} with
      | .ok {control := .failed (.trap "E_OVERFLOW"),stack := [],..} => true | _ => false),
  ("borrowed local assignment code",match runMachine fullLayouts program 100
      {control := .statements [.set (.local "x") (.num .size 0)],context := empty,localLoans := ["x"]} with
      | .ok {control := .failed (.trap "E_ACCESS_CONFLICT"),stack := [],..} => true | _ => false),
  ("source descriptor write code",match executeOutcome fullLayouts program 100
      [.set (.element "xs" (.num .size 0) "start") (.num .u32 0)]
      {buffers with buffers := buffers.buffers.map (fun b => {b with role := .source,writable := true})} with
      | .ok {control := .failed (.trap "E_ACCESS_CONFLICT"),stack := [],..} => true | _ => false),
  ("constant descriptor write code",match executeOutcome fullLayouts program 100
      [.set (.element "xs" (.num .size 0) "start") (.num .u32 0)]
      {buffers with buffers := buffers.buffers.map (fun b => {b with role := .constant,writable := true})} with
      | .ok {control := .failed (.trap "E_ACCESS_CONFLICT"),stack := [],..} => true | _ => false)]

-- The independent code oracles are also kernel-evaluated, not only #eval evidence.
example : trapProducerTests.all Prod.snd = true := by cbv

#eval do
  for (name,result) in tests ++ trapProducerTests do
    if !result then throw (IO.userError ("surface construct regression: " ++ name))
  IO.println s!"surface constructs: {tests.length+trapProducerTests.length}/{tests.length+trapProducerTests.length} passed"

-- Compose actual argument reservations with a separately proved body, including
-- callee permissions, scalar copy-out and the caller's immutable result binding.
example : ∃ final, Exec fullLayouts program
    {control := .statements [.binding false "y" none (.call "bump" [.var "x"])],context := empty}
    {control := .flow .normal,context := final,readonly := ["y"]} ∧
    natAt final "x" = some 4 ∧ natAt final "y" = some 4 := by
  let caller : Scope := ⟨empty,[],[]⟩
  let entered := calleeScope bump empty [("a",Val.nat .size 3)]
  let middle : Scope := {entered with context := entered.context.set "a" (Val.nat .size 4)}
  have prep : ArgumentsPath fullLayouts program bump bump.params [.var "x"] [] [] [] [] caller
      entered empty [("a","x")] := by
    apply ArgumentsPath.cons (ExprPath.var (by rfl)) rfl (by rfl)
    exact ArgumentsPath.nil
  have body : BodyPath fullLayouts program bump.body entered (.returned (Val.nat .size 4)) middle := by
    apply BodyPath.addLocal (n := "a") (x := Val.nat .size 3) (y := Val.nat .size 1) (v := Val.nat .size 4)
      (by rfl) (by rfl) (ExprPath.num (by decide)) (by rfl)
    exact BodyPath.result (ExprPath.var (by rfl))
  have copy : copyOut empty middle.context [("a","x")] = .ok (empty.set "x" (Val.nat .size 4)) := by rfl
  have call := ExprPath.call (fn := bump) (by rfl) prep body copy
  have path : BodyPath fullLayouts program [.binding false "y" none (.call "bump" [.var "x"])] caller .normal
      ⟨(empty.set "x" (Val.nat .size 4)).set "y" (Val.nat .size 4),[],["y"]⟩ :=
    BodyPath.binding call BodyPath.nil
  exact ⟨_,path.exec,rfl,rfl⟩

-- Kernel endpoints: no machine wrap is accepted as successful signed arithmetic.
example : unaryValue .neg (Val.nat .i64 1) =
    .ok (.scalar .i64 (.bits .w64 (BitVec.ofInt 64 (-1)))) := by cbv
example : signedBinary .add .i64 9223372036854775807 1 = .error (.trap "E_OVERFLOW") := by cbv
example : signedBinary .sub .i64 (-9223372036854775808) 1 = .error (.trap "E_OVERFLOW") := by cbv
example : signedBinary .mul .i64 9223372036854775807 2 = .error (.trap "E_OVERFLOW") := by cbv
example : checkedInt .size (-1) = .error (.trap "E_OVERFLOW") := by cbv
example : checkedBinary .shr (Val.nat .u32 256) (Val.nat .i53 8) = .ok (Val.nat .u32 1) := by cbv
example : checkedBinary .shr (Val.nat .u32 0) (Val.nat .i53 32) = .error (.trap "E_OVERFLOW") := by cbv
example : Surface.eval fullLayouts program 2 empty
    (.unary .neg (.num .i64 9223372036854775808)) =
    .ok (.scalar .i64 (.bits .w64 (BitVec.ofInt 64 (-9223372036854775808)))) := by cbv
example : fieldValue (.int .w64 .signed .i53) (.bits .w64 (BitVec.ofInt 64 (-1))) =
    .ok (.scalar .i53 (.bits .w64 (BitVec.ofInt 64 (-1)))) := rfl
example : applyUnary .isNone (.optionSize none) = .ok (.bool true) := rfl
example : applyUnary .unwrap (.optionSize (some 7)) = .ok (Val.nat .size 7) := rfl

-- Sol's normal-return attack is impossible in the trusted relation. This is a
-- kernel proof over arbitrary candidate endpoints, not a Bool-only regression.
def readonlyEntry : Machine := {control := .statements [.invoke "readonly" [.var "x"]],context := empty}
def readonlyFinal : Machine := {control := .failed (.trap "E_ACCESS_CONFLICT"),context := empty}
example : Exec fullLayouts program readonlyEntry readonlyFinal :=
  Exact.execute_sound (fuel := 100) (by cbv)
example (run : Exec fullLayouts program readonlyEntry final) :
    final.control = .failed (.trap "E_ACCESS_CONFLICT") := by
  have known : Exec fullLayouts program readonlyEntry readonlyFinal :=
    Exact.execute_sound (fuel := 100) (by cbv)
  exact congrArg Machine.control (exec_deterministic run known)
end S6.Tests.Construct
