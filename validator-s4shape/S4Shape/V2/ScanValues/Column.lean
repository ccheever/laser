import S4Shape.V2.ScanValues.ReturnSites
import Validator.Showcase.LexerCore.ColumnConversion
import Validator.Showcase.LexerCore.Rules.PureIf

-- @ref LLP 0002.003#118-s4-the-route — replay the literal diagnostic-column arithmetic, conversion and unwrap against S3.
namespace S4Shape.V2.ScanValues.Column
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def code : Stmt := subtree shapeScan.body "RLBLR".toList
def arithmetic : Stmt := subtree shapeScan.body "RLBLRL".toList
def conversion : Stmt := subtree shapeScan.body "RLBLRRL".toList
def write : Stmt := subtree shapeScan.body "RLBLRRR".toList

def difference : Expr := .binary .sub .unsigned (.local "begin@1610") (.local "s@1319.base")
def value : Expr := .binary .add .unsigned difference (.lit (u64 1))
def inRange : Expr := .inRange .unsigned value 0 4294967295

theorem code_shape : code = .seq arithmetic (.seq conversion write) := rfl

theorem arithmetic_shape : arithmetic =
    .seq (.seq (.guard (.safe .sub .unsigned (.local "begin@1610") (.local "s@1319.base")
        0 9007199254740991) ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW") (.seq .skip .skip))
      (.seq (.guard (.safe .add .unsigned difference (.lit (u64 1)) 0 9007199254740991)
        ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW")
        (.seq .skip (.assign "$optionPayload31" (.lit (u32 0))))) := rfl

theorem conversion_shape : conversion =
    .seq (.ite .skip inRange (.assign "$optionPayload31" (.cast .w32 .unsigned value)) .skip)
      (.seq .skip .skip) := rfl

theorem write_shape : write = .seq (.guard inRange ⟨"lexer.lsr",72,15,[]⟩ "E_UNWRAP_NONE")
    (.seq .skip (.assign "bad_col@1360" (.local "$optionPayload31"))) := rfl

@[simp] theorem payload_decl : shapeScan.locals.find? (fun d => decide (d.name = "$optionPayload31")) =
    some ⟨"$optionPayload31",.int .w32 .unsigned .machine,"$optionPayload31"⟩ := rfl
@[simp] theorem bad_decl : shapeScan.locals.find? (fun d => decide (d.name = "bad_col@1360")) =
    some ⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩ := rfl

def inputEnv (begin base : Nat) : Symbolic.Env := [("begin@1610",u64 begin),("s@1319.base",u64 base)]
def arithmeticEnv (begin base : Nat) : Symbolic.Env := ("$optionPayload31",u32 0)::inputEnv begin base
def conversionEnv (begin base : Nat) : Symbolic.Env :=
  ("$optionPayload31",u32 (begin-base+1))::arithmeticEnv begin base
def outputEnv (begin base : Nat) : Symbolic.Env := ("bad_col@1360",u32 (begin-base+1))::conversionEnv begin base

abbrev keep := Scan.Column.keep

theorem arithmetic_exec (begin base : Nat) (ordered : base ≤ begin) (bound : begin ≤ 16777214) :
    Symbolic.exec shapeScan.locals keep noLengths (inputEnv begin base) arithmetic =
      .ok (arithmeticEnv begin base,none) := by
  have subSafe := safe_size_sub begin base ordered (by omega)
  have addSafe := safe_size_add (begin-base) 1 (by omega)
  have subBits := ofNat64_sub begin base (by omega) ordered
  have first : Symbolic.exec shapeScan.locals keep noLengths (inputEnv begin base)
      (.guard (.safe .sub .unsigned (.local "begin@1610") (.local "s@1319.base")
        0 9007199254740991) ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW") =
      .ok (inputEnv begin base,none) := by
    apply pure_guard
    simp [Symbolic.eval,Symbolic.read,inputEnv,u64,subSafe,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have second : Symbolic.exec shapeScan.locals keep noLengths (inputEnv begin base)
      (.guard (.safe .add .unsigned difference (.lit (u64 1)) 0 9007199254740991)
        ⟨"lexer.lsr",72,28,[]⟩ "E_OVERFLOW") = .ok (inputEnv begin base,none) := by
    apply pure_guard
    simp [Symbolic.eval,Symbolic.read,difference,inputEnv,u64,unsigned_sub,Width.bits,subBits,
      addSafe,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have payload : Symbolic.exec shapeScan.locals keep noLengths (inputEnv begin base)
      (.assign "$optionPayload31" (.lit (u32 0))) = .ok (arithmeticEnv begin base,none) :=
    pure_assign rfl payload_decl (by decide) rfl
  rw [arithmetic_shape]
  exact pure_seq (pure_seq first (pure_seq rfl rfl)) (pure_seq second (pure_seq rfl payload))

theorem value_eval (begin base : Nat) (ordered : base ≤ begin) (bound : begin ≤ 16777214)
    (env : Symbolic.Env) (beginRead : Symbolic.read env "begin@1610" = .ok (u64 begin))
    (baseRead : Symbolic.read env "s@1319.base" = .ok (u64 base)) :
    Symbolic.eval env noLengths value = .ok (u64 (begin-base+1)) := by
  simp [value,difference,Symbolic.eval,beginRead,baseRead,u64,unsigned_sub,unsigned_add,
    Width.bits,ofNat64_sub begin base (by omega) ordered,←BitVec.ofNat_add,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem range_eval (begin base : Nat) (ordered : base ≤ begin) (bound : begin ≤ 16777214)
    (env : Symbolic.Env) (beginRead : Symbolic.read env "begin@1610" = .ok (u64 begin))
    (baseRead : Symbolic.read env "s@1319.base" = .ok (u64 base)) :
    Symbolic.eval env noLengths inRange = .ok (.bool true) := by
  have small : begin-base+1 < 2^64 := by omega
  have asInt : Value.asInt .unsigned (u64 (begin-base+1)) = .ok (Int.ofNat (begin-base+1)) :=
    size_as_int (begin-base+1) small
  simp [inRange,Symbolic.eval,value_eval begin base ordered bound env beginRead baseRead,
    asInt,show (0 : Int) ≤ (begin-base+1 : Nat) from by omega,
    show ((begin-base+1 : Nat) : Int) ≤ 4294967295 from by omega,
    Bind.bind,Except.bind,Pure.pure,Except.pure] <;> omega

theorem conversion_exec (begin base : Nat) (ordered : base ≤ begin) (bound : begin ≤ 16777214) :
    Symbolic.exec shapeScan.locals keep noLengths (arithmeticEnv begin base) conversion =
      .ok (conversionEnv begin base,none) := by
  have readBegin : Symbolic.read (arithmeticEnv begin base) "begin@1610" = .ok (u64 begin) := rfl
  have readBase : Symbolic.read (arithmeticEnv begin base) "s@1319.base" = .ok (u64 base) := rfl
  have range := range_eval begin base ordered bound _ readBegin readBase
  have val := value_eval begin base ordered bound _ readBegin readBase
  have asInt : Value.asInt .unsigned (u64 (begin-base+1)) = .ok (Int.ofNat (begin-base+1)) :=
    size_as_int (begin-base+1) (by omega)
  have cast : Symbolic.exec shapeScan.locals keep noLengths (arithmeticEnv begin base)
      (.assign "$optionPayload31" (.cast .w32 .unsigned value)) = .ok (conversionEnv begin base,none) := by
    apply pure_assign (value := u32 (begin-base+1))
    · simp only [Symbolic.eval,val,Bind.bind,Except.bind,asInt]
      rfl
    · exact payload_decl
    · decide
    · rfl
  have selected := pure_if_true (no := Stmt.skip) range cast
  rw [conversion_shape]
  exact pure_seq selected rfl

theorem column_exec (begin base : Nat) (ordered : base ≤ begin) (bound : begin ≤ 16777214) :
    Symbolic.exec shapeScan.locals keep noLengths (inputEnv begin base) code =
      .ok (outputEnv begin base,none) := by
  have readBegin : Symbolic.read (conversionEnv begin base) "begin@1610" = .ok (u64 begin) := rfl
  have readBase : Symbolic.read (conversionEnv begin base) "s@1319.base" = .ok (u64 base) := rfl
  have range := range_eval begin base ordered bound _ readBegin readBase
  have tail : Symbolic.exec shapeScan.locals keep noLengths (conversionEnv begin base) write =
      .ok (outputEnv begin base,none) := by
    rw [write_shape]
    apply pure_seq (pure_guard range)
    exact pure_seq rfl (pure_assign rfl bad_decl (by decide) rfl)
  rw [code_shape]
  exact pure_seq (arithmetic_exec begin base ordered bound)
    (pure_seq (conversion_exec begin base ordered bound) tail)

/-- The real frozen and literal prefixes set the same diagnostic column,
including the actual u32 conversion and unwrap guard. -/
theorem column_pair (af av : EntryInput) (c d : Config) (begin base : Nat)
    (liveF : LiveFrame LaserFragment.fn_934 c) (liveV : LiveFrame shapeScan d)
    (inputsF : Inputs c (Scan.Column.inputEnv begin base))
    (inputsV : Inputs d (inputEnv begin base)) (ordered : base ≤ begin) (bound : begin ≤ 16777214) :
    ∃ t u, Checked lexerS3 af Scan.bodyLeftTail c .normal [] t ∧
      Checked shapeProgram av code d .normal [] u ∧
      Inputs t [("bad_col@1360",u32 (begin-base+1))] ∧
      Inputs u [("bad_col@1360",u32 (begin-base+1))] := by
  obtain ⟨t,checkedF,frameF,effectF,agreeF⟩ := Symbolic.exec_sound lexerS3 af Scan.bodyLeftTail c
    liveF.shape liveF.distinct (agrees_of_inputs inputsF) (noLengths_sound _ _)
    (Scan.Column.column_exec _ Scan.Column.declarations begin base ordered bound)
  obtain ⟨u,checkedV,frameV,effectV,agreeV⟩ := Symbolic.exec_sound shapeProgram av code d
    liveV.shape liveV.distinct (agrees_of_inputs inputsV) (noLengths_sound _ _) (column_exec begin base ordered bound)
  refine ⟨t,u,checkedF,checkedV,?_,?_⟩
  · apply inputs_of_agrees agreeF
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    rfl
  · apply inputs_of_agrees agreeV
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    rfl

#print axioms column_exec
#print axioms column_pair
end S4Shape.V2.ScanValues.Column
