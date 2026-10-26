import S4Shape.V2.ScanValues.WhiteCode
import S4Shape.V2.IdentReadExec
import Validator.Showcase.FragmentV1Rules.CallEval

-- @ref LLP 0002.003#118-s4-the-route — evaluate the literal comment prefix through its direct at lookahead.
namespace S4Shape.V2.ScanValues.Comment
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def branch : Stmt := subtree shapeScan.body "RLBLLRLRL".toList
def prep : Stmt := subtree shapeScan.body "RLBLLRLRLP".toList
def arm : Stmt := subtree shapeScan.body "RLBLLRLRLPRRRT".toList
def arguments : Stmt := subtree shapeScan.body "RLBLLRLRLPRRRTL".toList

def atStatement : Stmt := .call ["$callResult22"] "at"
  [.buffer "b",.value (.binary .add .unsigned (.local "i@1393") (.lit (u64 1)))]
  ⟨"lexer.lsr",68,19,[]⟩

theorem after_white_shape : White.afterWhite = .seq branch .skip := rfl
theorem branch_shape : branch = .ite prep (.local "$shortCircuitResult18") .breakLoop .skip := rfl

theorem prep_shape : prep = .seq (.seq .skip .skip)
    (.seq .skip (.seq
      (.assign "$shortCircuitResult18" (.binary .eq .unsigned (.local "c@1484") (.lit (u8 47))))
      (.ite .skip (.binary .eq .unsigned (.local "c@1484") (.lit (u8 47))) arm .skip))) := rfl

theorem arm_shape : arm = .seq arguments
    (.seq (.seq atStatement .skip) (.seq .skip
      (.assign "$shortCircuitResult18" (.binary .eq .unsigned (.local "$callResult22") (.lit (u8 47)))))) := rfl

theorem arguments_shape : arguments = .seq (.seq .skip .skip)
    (.seq (.guard (.safe .add .unsigned (.local "i@1393") (.lit (u64 1))
      0 9007199254740991) ⟨"lexer.lsr",68,25,[]⟩ "E_OVERFLOW") .skip) := rfl

@[simp] theorem result_decl : shapeScan.locals.find? (fun d => decide (d.name = "$callResult22")) =
    some ⟨"$callResult22",.int .w8 .unsigned .machine,"$callResult22"⟩ := rfl
@[simp] theorem flag_decl : shapeScan.locals.find? (fun d => decide (d.name = "$shortCircuitResult18")) =
    some ⟨"$shortCircuitResult18",.bool,"$shortCircuitResult18"⟩ := rfl

noncomputable def commentExec (a : EntryInput) (m : Mem) (env : Symbolic.Env) (stmt : Stmt) :=
  execControl (IdentProof.rangeReadAtom shapeScan.locals Scan.scanReadonly a m
    "i@1393" "$callResult22" ⟨"lexer.lsr",68,19,[]⟩ (byteFetch "b" a.source (a.n+64) m))
    shapeScan.locals Scan.scanReadonly (sourceLengths a) env stmt

def outputEnv (s : LexState) (cursor finish bad : Nat) : Symbolic.Env :=
  [("$shortCircuitResult18",.bool true),("$callResult22",u8 47),
    ("$shortCircuitResult18",.bool true),("c@1484",u8 47),("$loadField4",u8 47)] ++
      Scan.scanEnv s cursor finish bad

private theorem space_prep_exec (atom : Symbolic.Env → Stmt → EvalM (Symbolic.Env × Flow))
    (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value) (env : Symbolic.Env) :
    execControl atom locals readonly lengths env White.prep = .ok (env,.normal) := rfl

/-- The source-byte equalities are supplied from the synchronized public memory,
not from a golden input or an assumed execution of the at call. -/
theorem front_exec (a : EntryInput) (m : Mem) (s : LexState) (cursor finish bad : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < finish) (bound : finish ≤ a.n)
    (slash : m (a.source+BitVec.ofNat 64 cursor) = 47)
    (nextSlash : m (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    commentExec a m (Scan.scanEnv s cursor finish bad) White.front =
      .ok (outputEnv s cursor finish bad,.breakLoop) := by
  classical
  have cur64 : cursor < 2^64 := by omega
  have next64 : cursor+1 < 2^64 := by omega
  have index : cursor < a.n+64 := by omega
  have look : cursor+1 < a.n+64 := by omega
  have nextIndex : IdentProof.nextIndex (BitVec.ofNat 64 cursor) = cursor+1 := by
    simp [IdentProof.nextIndex,BitVec.toNat_add,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt cur64,Nat.mod_eq_of_lt next64]
  have safe := safe_size_add cursor 1 (by omega : cursor+1 ≤ 9007199254740991)
  change execControl _ _ _ _ _ White.front = _
  rw [White.front_shape,White.read_prefix_shape,White.branch_shape,
    after_white_shape,branch_shape,prep_shape,arm_shape,arguments_shape]
  repeat' first
  | control_step
  | control_call_step
  | solve | simp (disch := omega) [*,White.condition,space_prep_exec,
      atStatement,IdentProof.rangeReadAtom,controlReadAtom,Scan.scanReadonly,
      outputEnv,Scan.scanEnv,LexState.values,Symbolic.eval,Symbolic.read,List.find?,
      sourceLengths,byteFetch,byteAt,Value.asBool,Value.asNat,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,BEq.beq,instBEqWidth.beq,
      u64,u32,u8,unsigned_lt,unsigned_eq,Width.bits,Nat.mod_eq_of_lt] <;>
      (first | rfl | omega | constructor <;> rfl)

#print axioms front_exec
end S4Shape.V2.ScanValues.Comment
