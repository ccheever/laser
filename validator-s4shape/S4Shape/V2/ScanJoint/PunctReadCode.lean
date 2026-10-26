import S4Shape.V2.ScanJoint.PunctEntry
import S4Shape.V2.ScanJoint.AllocRead

-- @ref LLP 0002.003#118-s4-the-route — execute punctuation's conditional initialized lookahead before its unchanged helper call.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScanSplit.IdentPunct (pickFirst pickSecond)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def punctFirst (variant : Bool) := pickFirst (punctBody variant)
def punctLast (variant : Bool) := pickSecond (punctBody variant)
def punctArgs (variant : Bool) := pickFirst (punctFirst variant)
def punctCallCheck (variant : Bool) := pickSecond (punctFirst variant)
def punctInput (byte : BitVec 8) (cursor finish : Nat) : Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("end@1289",u64 finish)]
def punctArguments (variant : Bool) (byte right : BitVec 8) : Symbolic.Env :=
  if variant then [("c@1484",.bits .w8 byte),("$ifResult367",.bits .w8 right)]
  else [("$callArgument366",.bits .w8 byte),("$callArgument376",.bits .w8 right)]
noncomputable def punctReadExec (variant : Bool) (a : EntryInput) (m : Mem)
    (env : Symbolic.Env) (stmt : Stmt) :=
  execControl (controlReadAtom (locals variant) routeKeep (sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)) (locals variant) routeKeep (sourceLengths a) env stmt

@[simp] theorem punct_load_decl (variant : Bool) : (locals variant).find? (·.name == "$loadField375") =
    some ⟨"$loadField375",.int .w8 .unsigned .machine,"$loadField375"⟩ := by cases variant <;> rfl

theorem punct_load_certificate (variant : Bool) (env : Symbolic.Env) (a : EntryInput) (m : Mem)
    (index : Expr) (i : Nat) (ib : i < a.n+64) (i64 : i < 2^64)
    (read : Symbolic.eval env (sourceLengths a) index = .ok (u64 i)) :
    controlReadAtom (locals variant) routeKeep (sourceLengths a) (byteFetch "b" a.source (a.n+64) m)
      env (.load "$loadField375" "b" index "value" check) =
      .ok (("$loadField375",.bits .w8 (m (a.source+BitVec.ofNat 64 i)))::env,.normal) := by
  have asNat : (u64 i).asNat = .ok i := by
    change Except.ok (BitVec.ofNat 64 i).toNat = Except.ok i
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt i64]
  simp only [controlReadAtom,read,Bind.bind,Except.bind,asNat]
  simp [byteFetch,ib,routeKeep,Scan.scanKeep,Scan.scanReadonly,punct_load_decl,Ty.accepts,Option.toExcept,
    show (Width.w8 == Width.w8) = true from rfl,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem punct_arguments_certificate (variant : Bool) (a : EntryInput) (m : Mem)
    (cursor finish : Nat) (byte : BitVec 8) (inside : cursor < finish)
    (upper : finish ≤ a.n) (hn : a.n ≤ 16777214) :
    ∃ out, punctReadExec variant a m (punctInput byte cursor finish) (punctArgs variant) = .ok (out,.normal) ∧
      ∀ nv ∈ punctArguments variant byte (if cursor+1 < finish then m (a.source+BitVec.ofNat 64 (cursor+1)) else 0),
        Symbolic.read out nv.1 = .ok nv.2 := by
  have cur64 : cursor < 2^64 := by omega
  have next64 : cursor+1 < 2^64 := by omega
  have safe := safe_size_add cursor 1 (by omega : cursor+1 ≤ 9007199254740991)
  by_cases nextInside : cursor+1 < finish
  all_goals cases variant <;> refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | control_step
    | apply punct_load_certificate (i := cursor+1) <;>
        (first | omega | simp [punctInput,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
          u64,unsigned_add,Width.bits,←BitVec.ofNat_add,Bind.bind,Except.bind,Pure.pure,Except.pure])
    | solve | simp (disch := omega) [*,punctInput,routeKeep,Scan.scanKeep,Scan.scanReadonly,
        controlReadAtom,sourceLengths,byteFetch,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
        Value.asBool,Value.asNat,Ty.accepts,punct_load_decl,u64,u8,unsigned_lt,unsigned_add,Width.bits,
        BitVec.toNat_ofNat,←BitVec.ofNat_add,Nat.mod_eq_of_lt,
        Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq] <;>
        (first | rfl | omega | constructor <;> rfl)),?_⟩
  all_goals
    intro nv member
    simp only [punctArguments,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true,
      List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl <;>
      simp [Symbolic.read,List.find?,Option.toExcept,punctInput,u64,u8,Width.bits,nextInside]

#print axioms punct_arguments_certificate
end S4Shape.V2.ScanJoint.Identifier
