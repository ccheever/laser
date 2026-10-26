import S4Shape.V2.Scan.Resources
import Validator.Showcase.LexerCore.ScanWhitespace

/-!
[inferred] Per-instance certificates for the literal scan's leading source load
and whitespace branch. No theorem about scanLocals is used.
-- @ref LLP 0002.003#118-s4-the-route — replay the literal statements at frozen scan checkpoints.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def front : Stmt := match body with
  | .seq (.seq first _) _ => first | _ => .skip

def readCode : Stmt := match front with
  | .seq first _ => first | _ => .skip

def whiteCode : Stmt := match front with
  | .seq _ (.seq (.seq first _) _) => first | _ => .skip

def afterWhite : Stmt := match front with
  | .seq _ (.seq (.seq _ rest) _) => rest | _ => .skip

def capture : Stmt := match front with
  | .seq _ (.seq _ rest) => rest | _ => .skip

def whitePrep : Stmt := match whiteCode with
  | .ite prep _ _ _ => prep | _ => .skip

def whiteCondition : Expr := .orElse
  (.binary .eq .unsigned (.local "c@1484") (.lit (u8 32)))
  (.binary .eq .unsigned (.local "c@1484") (.lit (u8 9)))

def whiteAdvance : Stmt := .seq (.seq .skip .skip)
  (.seq (.guard (.safe .add .unsigned (.local "i@1393") (.lit (u64 1)) 0 9007199254740991)
      ⟨"lexer.lsr",65,7,[]⟩ "E_OVERFLOW")
    (.seq (.assign "i@1393" (.binary .add .unsigned (.local "i@1393") (.lit (u64 1))))
      .continueLoop))

theorem front_shape : front = .seq readCode (.seq (.seq whiteCode afterWhite) capture) := rfl

theorem white_shape : whiteCode = .ite whitePrep whiteCondition whiteAdvance .skip := rfl

theorem read_shape : readCode =
    .seq (.seq .skip (.guard (.binary .lt .unsigned (.local "i@1393") (.len "b"))
      ⟨"lexer.lsr",63,13,[]⟩ "E_INDEX_OUT_OF_RANGE"))
      (.seq (.load "$loadField4" "b" (.local "i@1393") "value"
        (.guard ⟨"lexer.lsr",63,13,[]⟩ "E_INDEX_OUT_OF_RANGE"))
        (.seq .skip (.assign "c@1484" (.local "$loadField4")))) := rfl

theorem white_prep_exec (atom : Symbolic.Env → Stmt → EvalM (Symbolic.Env × Flow))
    (locals : List Local) (ro : List Name) (lens : Name → EvalM Value) (env : Symbolic.Env) :
    execControl atom locals ro lens env whitePrep = .ok (env,.normal) := by rfl

def literalReadEnv (cursor : Nat) (byte : BitVec 8) : Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("$loadField4",.bits .w8 byte),("i@1393",u64 cursor)]

def literalExec (a : EntryInput) (m : Mem) (env : Symbolic.Env) (stmt : Stmt) :=
  execControl (controlReadAtom shapeScan.locals (LaserFragment.fn_934.params.flatMap paramNames)
    (Scan.sourceLengths a) (byteFetch "b" a.source (a.n+64) m))
    shapeScan.locals (LaserFragment.fn_934.params.flatMap paramNames) (Scan.sourceLengths a) env stmt

theorem literal_read_exec (a : EntryInput) (m : Mem) (cursor : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < a.n+64) :
    literalExec a m [("i@1393",u64 cursor)] readCode =
      .ok (literalReadEnv cursor (m (a.source+BitVec.ofNat 64 cursor)),.normal) := by
  have cursor64 : cursor < 2^64 := by omega
  have length64 : a.n+64 < 2^64 := by omega
  have loadDecl : shapeScan.locals.find? (fun d => decide (d.name = "$loadField4")) =
      some ⟨"$loadField4",.int .w8 .unsigned .machine,"$loadField4"⟩ := rfl
  have byteDecl : shapeScan.locals.find? (fun d => decide (d.name = "c@1484")) =
      some ⟨"c@1484",.int .w8 .unsigned .machine,"c@1484"⟩ := rfl
  rw [read_shape]
  simp [literalExec,
    execControl,controlReadAtom,Symbolic.eval,Symbolic.read_cons,Scan.sourceLengths,
    byteFetch,literalReadEnv,Scan.scan_params,loadDecl,byteDecl,u64,Ty.accepts,
    Value.asNat,Value.asBool,unsigned_lt,Width.bits,Nat.mod_eq_of_lt,
    inside,cursor64,length64,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem white_condition_eval (a : EntryInput) (cursor : Nat) (byte : BitVec 8)
    (space : spaceByte byte.toNat = true) :
    Symbolic.eval (literalReadEnv cursor byte) (Scan.sourceLengths a) whiteCondition = .ok (.bool true) := by
  have cases : byte = 32 ∨ byte = 9 := by
    have values : byte.toNat = 32 ∨ byte.toNat = 9 := by
      simpa only [spaceByte,Bool.or_eq_true,beq_iff_eq] using space
    rcases values with h | h
    · exact Or.inl (BitVec.eq_of_toNat_eq h)
    · exact Or.inr (BitVec.eq_of_toNat_eq h)
  rcases cases with rfl | rfl <;>
    simp [literalReadEnv,whiteCondition,Symbolic.eval,Symbolic.read_cons,u8,
      unsigned_eq,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem white_guard_eval (a : EntryInput) (cursor : Nat) (byte : BitVec 8)
    (bound : cursor+1 ≤ 9007199254740991) :
    Symbolic.eval (literalReadEnv cursor byte) (Scan.sourceLengths a)
      (.safe .add .unsigned (.local "i@1393") (.lit (u64 1)) 0 9007199254740991) =
      .ok (.bool true) := by
  simpa [Symbolic.eval,literalReadEnv,Symbolic.read_cons,u64,Except.map,
    Bind.bind,Except.bind,Pure.pure,Except.pure] using
    congrArg (fun x => x.map Value.bool) (safe_size_add cursor 1 bound)

theorem white_sum_eval (a : EntryInput) (cursor : Nat) (byte : BitVec 8) :
    Symbolic.eval (literalReadEnv cursor byte) (Scan.sourceLengths a)
      (.binary .add .unsigned (.local "i@1393") (.lit (u64 1))) = .ok (u64 (cursor+1)) := by
  simpa [Symbolic.eval,literalReadEnv,Symbolic.read_cons,u64,
    Bind.bind,Except.bind,Pure.pure,Except.pure] using Scan.size_increment_value cursor

theorem literal_white_advance_exec (a : EntryInput) (m : Mem) (cursor : Nat) (byte : BitVec 8)
    (bound : cursor+1 ≤ 9007199254740991) :
    literalExec a m (literalReadEnv cursor byte) whiteAdvance =
      .ok (("i@1393",u64 (cursor+1))::literalReadEnv cursor byte,.continueLoop) := by
  have curDecl : shapeScan.locals.find? (fun d => decide (d.name = "i@1393")) =
      some ⟨"i@1393",.int .w64 .unsigned .size,"i@1393"⟩ := rfl
  unfold literalExec
  rw [whiteAdvance]
  apply cert_seq (cert_seq rfl rfl)
  apply cert_seq (cert_guard (site := ⟨"lexer.lsr",65,7,[]⟩) (code := "E_OVERFLOW")
    (white_guard_eval a cursor byte bound))
  exact cert_seq (cert_assign (white_sum_eval a cursor byte) curDecl (by decide) rfl) rfl

theorem literal_ite_true {atom : Symbolic.Env → Stmt → EvalM (Symbolic.Env × Flow)}
    {locals : List Local} {ro : List Name} {lens : Name → EvalM Value}
    {env env' env'' : Symbolic.Env} {prep yes no : Stmt} {condition : Expr} {out : Flow}
    (prepared : execControl atom locals ro lens env prep = .ok (env',.normal))
    (tested : Symbolic.eval env' lens condition = .ok (.bool true))
    (executed : execControl atom locals ro lens env' yes = .ok (env'',out)) :
    execControl atom locals ro lens env (.ite prep condition yes no) = .ok (env'',out) := by
  simp only [execControl,prepared,Bind.bind,Except.bind,tested,Value.asBool,Pure.pure,Except.pure,↓reduceIte]
  exact executed

theorem literal_white_exec (a : EntryInput) (m : Mem) (cursor : Nat) (byte : BitVec 8)
    (bound : cursor+1 ≤ 9007199254740991) (space : spaceByte byte.toNat = true) :
    literalExec a m (literalReadEnv cursor byte) whiteCode =
      .ok (("i@1393",u64 (cursor+1))::literalReadEnv cursor byte,.continueLoop) := by
  rw [white_shape]
  exact literal_ite_true (white_prep_exec _ _ _ _ _)
    (white_condition_eval a cursor byte space) (literal_white_advance_exec a m cursor byte bound)

#print axioms literal_read_exec
#print axioms literal_white_exec
end S4Shape.V2.ScanProgress
