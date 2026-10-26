import S4Shape.V2.Scan.DecimalFrontCode
import S4Shape.V2.Scan.LiteralControl
import Validator.Showcase.FragmentV1Rules.ExprCertificates

/-!
[inferred] Small expression certificates discharge the literal diagnostic
column without normalizing nested arithmetic and casts as one proof term.
-- @ref LLP 0002.003#118-s4-the-route — atom-sized literal arithmetic replay at decimal entry.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def columnDifference : Expr := .binary .sub .unsigned (.local "begin@1610") (.local "s@1319.base")
def columnValue : Expr := .binary .add .unsigned columnDifference (.lit (u64 1))
def columnRange : Expr := .inRange .unsigned columnValue 0 4294967295

theorem column_difference_eval (e : Hoare.Symbolic.Env) (lens : Name → EvalM Value) (cursor base : Nat)
    (beginRead : Hoare.Symbolic.read e "begin@1610" = .ok (u64 cursor))
    (baseRead : Hoare.Symbolic.read e "s@1319.base" = .ok (u64 base))
    (ordered : base ≤ cursor) (bound : cursor ≤ 16777214) :
    Hoare.Symbolic.eval e lens columnDifference = .ok (u64 (cursor-base)) := by
  unfold columnDifference
  apply expr_binary (show Hoare.Symbolic.eval e lens (.local "begin@1610") = .ok (u64 cursor) from beginRead)
    (show Hoare.Symbolic.eval e lens (.local "s@1319.base") = .ok (u64 base) from baseRead)
  simp only [u64,unsigned_sub .w64,ofNat64_sub cursor base (by omega) ordered]

theorem column_value_eval (e : Hoare.Symbolic.Env) (lens : Name → EvalM Value) (cursor base : Nat)
    (beginRead : Hoare.Symbolic.read e "begin@1610" = .ok (u64 cursor))
    (baseRead : Hoare.Symbolic.read e "s@1319.base" = .ok (u64 base))
    (ordered : base ≤ cursor) (bound : cursor ≤ 16777214) :
    Hoare.Symbolic.eval e lens columnValue = .ok (u64 (cursor-base+1)) :=
  expr_binary (column_difference_eval e lens cursor base beginRead baseRead ordered bound) rfl
    (Scan.size_increment_value (cursor-base))

theorem column_range_eval (e : Hoare.Symbolic.Env) (lens : Name → EvalM Value) (cursor base : Nat)
    (beginRead : Hoare.Symbolic.read e "begin@1610" = .ok (u64 cursor))
    (baseRead : Hoare.Symbolic.read e "s@1319.base" = .ok (u64 base))
    (ordered : base ≤ cursor) (bound : cursor ≤ 16777214) :
    Hoare.Symbolic.eval e lens columnRange = .ok (.bool true) := by
  have asInt : Value.asInt .unsigned (u64 (cursor-base+1)) = .ok (Int.ofNat (cursor-base+1)) :=
    CoreRules.size_as_int (cursor-base+1) (by omega)
  have value := column_value_eval e lens cursor base beginRead baseRead ordered bound
  simp only [columnRange,Hoare.Symbolic.eval,value,Bind.bind,Except.bind,asInt]
  simp only [Pure.pure,Except.pure,Except.ok.injEq,Value.bool.injEq,Bool.and_eq_true,decide_eq_true_eq]
  change (0 : Int) ≤ ((cursor-base+1 : Nat) : Int) ∧ ((cursor-base+1 : Nat) : Int) ≤ 4294967295
  constructor <;> omega

theorem column_cast_eval (e : Hoare.Symbolic.Env) (lens : Name → EvalM Value) (cursor base : Nat)
    (beginRead : Hoare.Symbolic.read e "begin@1610" = .ok (u64 cursor))
    (baseRead : Hoare.Symbolic.read e "s@1319.base" = .ok (u64 base))
    (ordered : base ≤ cursor) (bound : cursor ≤ 16777214) :
    Hoare.Symbolic.eval e lens (.cast .w32 .unsigned columnValue) = .ok (u32 (cursor-base+1)) := by
  have asInt : Value.asInt .unsigned (u64 (cursor-base+1)) = .ok (Int.ofNat (cursor-base+1)) :=
    CoreRules.size_as_int (cursor-base+1) (by omega)
  have value := column_value_eval e lens cursor base beginRead baseRead ordered bound
  simp only [Hoare.Symbolic.eval,value,Bind.bind,Except.bind,asInt]
  rfl

def literalColumnArithmetic : Stmt := .seq
  (.seq (.guard (.safe .sub .unsigned (.local "begin@1610") (.local "s@1319.base") 0 9007199254740991)
    ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW") (.seq .skip .skip))
  (.seq (.guard (.safe .add .unsigned columnDifference (.lit (u64 1)) 0 9007199254740991)
    ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW")
    (.seq .skip (.assign "$optionPayload31" (.lit (u32 0)))))
def literalColumnConversion : Stmt := .seq
  (.ite .skip columnRange (.assign "$optionPayload31" (.cast .w32 .unsigned columnValue)) .skip)
  (.seq .skip .skip)
def literalColumnWrite : Stmt := .seq
  (.guard columnRange ⟨"lexer.lsr",72,15,[]⟩ "E_UNWRAP_NONE")
  (.seq .skip (.assign "bad_col@1360" (.local "$optionPayload31")))

theorem column_shape : leftTail = .seq literalColumnArithmetic
    (.seq literalColumnConversion literalColumnWrite) := rfl

def columnZero (cursor base : Nat) : Hoare.Symbolic.Env := ("$optionPayload31",u32 0)::columnInput true cursor base
def columnPayload (cursor base : Nat) : Hoare.Symbolic.Env := ("$optionPayload31",u32 (cursor-base+1))::columnZero cursor base
def columnOutput (cursor base : Nat) : Hoare.Symbolic.Env := ("bad_col@1360",u32 (cursor-base+1))::columnPayload cursor base

theorem column_arithmetic_exec (a : EntryInput) (m : Mem) (cursor base : Nat)
    (ordered : base ≤ cursor) (bound : cursor ≤ 16777214) :
    entryExec true a m (columnInput true cursor base) literalColumnArithmetic = .ok (columnZero cursor base,.normal) := by
  have sub : Hoare.Symbolic.eval (columnInput true cursor base) (Scan.sourceLengths a)
      (.safe .sub .unsigned (.local "begin@1610") (.local "s@1319.base") 0 9007199254740991) = .ok (.bool true) :=
    expr_safe rfl rfl (safe_size_sub cursor base ordered (by omega))
  have add : Hoare.Symbolic.eval (columnInput true cursor base) (Scan.sourceLengths a)
      (.safe .add .unsigned columnDifference (.lit (u64 1)) 0 9007199254740991) = .ok (.bool true) :=
    expr_safe (column_difference_eval _ _ cursor base rfl rfl ordered bound) rfl
      (safe_size_add (cursor-base) 1 (by omega))
  have decl : shapeScan.locals.find? (fun d => d.name == "$optionPayload31") =
      some ⟨"$optionPayload31",.int .w32 .unsigned .machine,"$optionPayload31"⟩ := rfl
  unfold entryExec
  rw [literalColumnArithmetic]
  apply LiteralControl.seq_normal
    (LiteralControl.seq_normal (LiteralControl.guard_true sub) (LiteralControl.seq_normal rfl rfl))
  exact LiteralControl.seq_normal (LiteralControl.guard_true add)
    (LiteralControl.seq_normal rfl (exec_assign rfl decl (by decide) rfl))

theorem column_conversion_exec (a : EntryInput) (m : Mem) (cursor base : Nat)
    (ordered : base ≤ cursor) (bound : cursor ≤ 16777214) :
    entryExec true a m (columnZero cursor base) literalColumnConversion = .ok (columnPayload cursor base,.normal) := by
  have beginRead : Hoare.Symbolic.read (columnZero cursor base) "begin@1610" = .ok (u64 cursor) := rfl
  have baseRead : Hoare.Symbolic.read (columnZero cursor base) "s@1319.base" = .ok (u64 base) := rfl
  have decl : shapeScan.locals.find? (fun d => d.name == "$optionPayload31") =
      some ⟨"$optionPayload31",.int .w32 .unsigned .machine,"$optionPayload31"⟩ := rfl
  unfold entryExec
  rw [literalColumnConversion]
  apply LiteralControl.seq_normal ?_ (LiteralControl.seq_normal rfl rfl)
  apply LiteralControl.ite_select true rfl
    (column_range_eval _ _ cursor base beginRead baseRead ordered bound)
  exact exec_assign (column_cast_eval _ _ cursor base beginRead baseRead ordered bound) decl (by decide) rfl

theorem column_write_exec (a : EntryInput) (m : Mem) (cursor base : Nat)
    (ordered : base ≤ cursor) (bound : cursor ≤ 16777214) :
    entryExec true a m (columnPayload cursor base) literalColumnWrite = .ok (columnOutput cursor base,.normal) := by
  have beginRead : Hoare.Symbolic.read (columnPayload cursor base) "begin@1610" = .ok (u64 cursor) := rfl
  have baseRead : Hoare.Symbolic.read (columnPayload cursor base) "s@1319.base" = .ok (u64 base) := rfl
  have decl : shapeScan.locals.find? (fun d => d.name == "bad_col@1360") =
      some ⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩ := rfl
  unfold entryExec
  rw [literalColumnWrite]
  exact LiteralControl.seq_normal (LiteralControl.guard_true
    (column_range_eval _ _ cursor base beginRead baseRead ordered bound))
    (LiteralControl.seq_normal rfl (exec_assign rfl decl (by decide) rfl))

theorem literal_column_certificate (a : EntryInput) (m : Mem) (cursor base : Nat)
    (ordered : base ≤ cursor) (bound : cursor ≤ 16777214) :
    entryExec true a m (columnInput true cursor base) leftTail = .ok (columnOutput cursor base,.normal) := by
  rw [column_shape]
  exact LiteralControl.seq_normal (column_arithmetic_exec a m cursor base ordered bound)
    (LiteralControl.seq_normal (column_conversion_exec a m cursor base ordered bound)
      (column_write_exec a m cursor base ordered bound))

#print axioms literal_column_certificate
end S4Shape.V2.ScanProgress.Decimal
