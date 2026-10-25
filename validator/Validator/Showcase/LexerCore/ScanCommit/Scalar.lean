import Validator.Showcase.LexerCore.ScanCommit.Code

/-!
[inferred] Scalar certificates are checked independently of real cell allocation;
exec_sound later supplies the actual finite safe path.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — classification and guarded size arithmetic.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Commit
open Hoare.CoreRules Scan
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

def classInput (seen kind : Nat) (env : Env) : Env :=
  [("s@1319.seen",u64 seen),("kind@1773",u32 kind)] ++ env

def firstEnv (seen kind : Nat) (env : Env) : Env :=
  let e := ("$equalityRight415",u64 0)::("$equalityLeft414",u64 seen)::classInput seen kind env
  if seen = 0 then ("s@1319.first",u32 kind)::("$assignmentRhs416",u32 kind)::e else e

def classEnv (seen kind : Nat) (env : Env) : Env :=
  let e := ("$equalityRight418",u64 1)::("$equalityLeft417",u64 seen)::firstEnv seen kind env
  if seen = 1 then ("s@1319.second",u32 kind)::("$assignmentRhs419",u32 kind)::e else e

theorem classification_exec (seen kind : Nat) (env : Env) (bound : seen < 2^64) :
    Symbolic.exec LaserFragment.fn_934.locals keep noLengths (classInput seen kind env) classification =
      .ok (classEnv seen kind env,none) := by
  have small0 : (BitVec.ofNat 64 0).toNat = 0 := by decide
  have small1 : (BitVec.ofNat 64 1).toNat = 1 := by decide
  have eq0 : (BitVec.ofNat 64 seen == BitVec.ofNat 64 0) = decide (seen = 0) := by
    rw [bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,small0]
  have eq1 : (BitVec.ofNat 64 seen == BitVec.ofNat 64 1) = decide (seen = 1) := by
    rw [bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,small1]
  have prop0 : (BitVec.ofNat 64 seen = 0#64) ↔ seen = 0 := by
    rw [←BitVec.toNat_inj]
    simp [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]
  have prop1 : (BitVec.ofNat 64 seen = 1#64) ↔ seen = 1 := by
    rw [←BitVec.toNat_inj]
    simp [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]
  rw [classification_shape]
  by_cases zero : seen = 0 <;> by_cases one : seen = 1 <;>
    simp [Symbolic.exec,Symbolic.eval,classInput,classEnv,firstEnv,read_cons,keep,scanKeep,scanReadonly,
      u64,u32,unsigned_eq,eq0,eq1,prop0,prop1,zero,one,Ty.accepts,BEq.beq,instBEqWidth.beq,Width.ctorIdx,Value.asBool,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

def incrementEnv (seen : Nat) (env : Env) : Env :=
  ("$assignmentRhs421",u64 1)::("$compoundPlace420",u64 seen)::env

theorem increment_exec (seen : Nat) (env : Env)
    (readSeen : Symbolic.read env "s@1319.seen" = .ok (u64 seen))
    (bound : seen+1 ≤ 9007199254740991) :
    Symbolic.exec LaserFragment.fn_934.locals keep noLengths env increment =
      .ok (incrementEnv seen env,none) := by
  have cp : Symbolic.exec LaserFragment.fn_934.locals keep noLengths env
      (.assign "$compoundPlace420" (.local "s@1319.seen")) =
      .ok (("$compoundPlace420",u64 seen)::env,none) :=
    pure_assign readSeen decl_8 (by decide) rfl
  have rhs : Symbolic.exec LaserFragment.fn_934.locals keep noLengths
      (("$compoundPlace420",u64 seen)::env) (.assign "$assignmentRhs421" (.lit (u64 1))) =
      .ok (incrementEnv seen env,none) :=
    pure_assign rfl decl_9 (by decide) rfl
  have guard : Symbolic.exec LaserFragment.fn_934.locals keep noLengths (incrementEnv seen env)
      (.guard (.safe .add .unsigned (.local "$compoundPlace420") (.local "$assignmentRhs421")
        0 9007199254740991) ⟨"lexer.lsr",184,5,[]⟩ "E_OVERFLOW") =
      .ok (incrementEnv seen env,none) := by
    apply pure_guard
    have safe := safe_size_add seen 1 bound
    simpa [Symbolic.eval,read_cons,incrementEnv,u64,Except.map,
      Bind.bind,Except.bind,Pure.pure,Except.pure] using congrArg (fun x => x.map Value.bool) safe
  rw [increment_shape]
  exact pure_seq cp (pure_seq rhs guard)

def setupInput (seen kind cursor next base : Nat) (env : Env) : Env :=
  [("$compoundPlace420",u64 seen),("$assignmentRhs421",u64 1),
   ("kind@1773",u32 kind),("begin@1610",u64 cursor),("i@1393",u64 next),
   ("s@1319.base",u64 base)] ++ env

def setupEnv (seen kind cursor next base : Nat) (env : Env) : Env :=
  ("$rhs426",u64 base)::("$lhs425",u64 cursor)::("$callArgument424",u64 next)::
  ("$callArgument423",u64 cursor)::("$callArgument422",u32 kind)::
  ("s@1319.seen",u64 (seen+1))::setupInput seen kind cursor next base env

theorem setup_exec (seen kind cursor next base : Nat) (env : Env) :
    Symbolic.exec LaserFragment.fn_934.locals keep noLengths (setupInput seen kind cursor next base env) emitSetup =
      .ok (setupEnv seen kind cursor next base env,none) := by
  rw [emitSetup_shape]
  simp [Symbolic.exec,Symbolic.eval,setupInput,setupEnv,read_cons,keep,scanKeep,scanReadonly,
    u64,u32,unsigned_add,Width.bits,←BitVec.ofNat_add,Ty.accepts,BEq.beq,instBEqWidth.beq,Width.ctorIdx,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

def columnInput (cursor base : Nat) (env : Env) : Env :=
  ("$rhs426",u64 base)::("$lhs425",u64 cursor)::env

def columnEnv (cursor base : Nat) (env : Env) : Env :=
  ("$callArgument429",u64 (cursor-base+1))::("$rhs428",u64 1)::
  ("$lhs427",u64 (cursor-base))::columnInput cursor base env

theorem column_exec (cursor base : Nat) (env : Env)
    (ordered : base ≤ cursor) (bound : cursor ≤ 16777214) :
    Symbolic.exec LaserFragment.fn_934.locals keep noLengths (columnInput cursor base env) columnArithmetic =
      .ok (columnEnv cursor base env,none) := by
  have subGuard : Symbolic.exec LaserFragment.fn_934.locals keep noLengths (columnInput cursor base env)
      (.guard (.safe .sub .unsigned (.local "$lhs425") (.local "$rhs426") 0 9007199254740991)
        ⟨"lexer.lsr",185,32,[]⟩ "E_OVERFLOW") = .ok (columnInput cursor base env,none) := by
    apply pure_guard
    have safe := safe_size_sub cursor base ordered (by omega)
    simpa [Symbolic.eval,read_cons,columnInput,u64,Except.map,
      Bind.bind,Except.bind,Pure.pure,Except.pure] using congrArg (fun x => x.map Value.bool) safe
  have sub : Symbolic.exec LaserFragment.fn_934.locals keep noLengths (columnInput cursor base env)
      (.assign "$lhs427" (.binary .sub .unsigned (.local "$lhs425") (.local "$rhs426"))) =
      .ok (("$lhs427",u64 (cursor-base))::columnInput cursor base env,none) := by
    apply pure_assign (value := u64 (cursor-base))
    · simp [Symbolic.eval,read_cons,columnInput,u64,unsigned_sub,Width.bits,
        ofNat64_sub cursor base (by omega) ordered,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · exact decl_16
    · decide
    · rfl
  have rhs : Symbolic.exec LaserFragment.fn_934.locals keep noLengths
      (("$lhs427",u64 (cursor-base))::columnInput cursor base env)
      (.assign "$rhs428" (.lit (u64 1))) =
      .ok (("$rhs428",u64 1)::("$lhs427",u64 (cursor-base))::columnInput cursor base env,none) :=
    pure_assign rfl decl_17 (by decide) rfl
  have addGuard : Symbolic.exec LaserFragment.fn_934.locals keep noLengths
      (("$rhs428",u64 1)::("$lhs427",u64 (cursor-base))::columnInput cursor base env)
      (.guard (.safe .add .unsigned (.local "$lhs427") (.local "$rhs428") 0 9007199254740991)
        ⟨"lexer.lsr",185,32,[]⟩ "E_OVERFLOW") =
      .ok (("$rhs428",u64 1)::("$lhs427",u64 (cursor-base))::columnInput cursor base env,none) := by
    apply pure_guard
    have safe := safe_size_add (cursor-base) 1 (by omega)
    simpa [Symbolic.eval,read_cons,u64,Except.map,
      Bind.bind,Except.bind,Pure.pure,Except.pure] using congrArg (fun x => x.map Value.bool) safe
  have add : Symbolic.exec LaserFragment.fn_934.locals keep noLengths
      (("$rhs428",u64 1)::("$lhs427",u64 (cursor-base))::columnInput cursor base env)
      (.assign "$callArgument429" (.binary .add .unsigned (.local "$lhs427") (.local "$rhs428"))) =
      .ok (columnEnv cursor base env,none) := by
    apply pure_assign (value := u64 (cursor-base+1))
    · simp [Symbolic.eval,read_cons,u64,unsigned_add,Width.bits,←BitVec.ofNat_add,
        Bind.bind,Except.bind,Pure.pure,Except.pure]
    · exact decl_18
    · decide
    · rfl
  rw [columnArithmetic_shape]
  exact pure_seq (pure_seq subGuard (pure_seq sub rhs)) (pure_seq addGuard add)

#print axioms classification_exec
#print axioms increment_exec
#print axioms setup_exec
#print axioms column_exec
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Commit
