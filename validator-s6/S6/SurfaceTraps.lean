import S6.SurfaceEmitFacts

/-!
[inferred] Historical erased replay auxiliaries below are not source trap
certificates; use SurfaceObservation.TrapPath for exact permissions and annotations.
Source traps retain the state reached before the failing operation.
Exhausted expression fuel and malformed terms are not runtime traps.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 guard failure correspondence.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Hoare
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option linter.unusedSimpArgs false

inductive ErasedStmtTrap (layouts : List Layout) (p : Program) (fuel : Nat) (c : Context) : Stmt → String → Prop where
  | letMut (bad : eval layouts p fuel c e = .error (.trap code)) : ErasedStmtTrap layouts p fuel c (.letMut n e) code
  | place (bad : place layouts p fuel c target = .error (.trap code)) : ErasedStmtTrap layouts p fuel c (.set target rhs) code
  | rhs (targetOk : place layouts p fuel c target = .ok dst)
      (bad : eval layouts p fuel c e = .error (.trap code)) : ErasedStmtTrap layouts p fuel c (.set target e) code
  | addPlace (bad : place layouts p fuel c target = .error (.trap code)) : ErasedStmtTrap layouts p fuel c (.addAssign target rhs) code
  | addRhs (targetOk : place layouts p fuel c target = .ok dst)
      (left : dst.read c = .ok x) (bad : eval layouts p fuel c e = .error (.trap code)) :
      ErasedStmtTrap layouts p fuel c (.addAssign target e) code
  | addRange (targetOk : place layouts p fuel c target = .ok dst)
      (left : dst.read c = .ok x) (right : eval layouts p fuel c e = .ok y)
      (bad : checkedBinary .add x y = .error (.trap code)) : ErasedStmtTrap layouts p fuel c (.addAssign target e) code
  | branch (bad : eval layouts p fuel c e = .error (.trap code)) : ErasedStmtTrap layouts p fuel c (.branch e yes no) code
  | loop (bad : eval layouts p fuel c e = .error (.trap code)) : ErasedStmtTrap layouts p fuel c (.loop e inv rank body) code
  | result (bad : eval layouts p fuel c e = .error (.trap code)) : ErasedStmtTrap layouts p fuel c (.result e) code

inductive ErasedTraps (layouts : List Layout) (p : Program) : List Stmt → Context → String → Context → Prop where
  | machine (path : MachineTraps layouts p ss c code final) : ErasedTraps layouts p ss c code final
  | head (failure : ErasedStmtTrap layouts p fuel c stmt code) : ErasedTraps layouts p (stmt :: rest) c code c
  | after (done : ErasedExec layouts p [stmt] c .normal middle) (bad : ErasedTraps layouts p rest middle code final) :
      ErasedTraps layouts p (stmt :: rest) c code final
  | branch (test : eval layouts p fuel c e = .ok (.bool b))
      (bad : ErasedTraps layouts p ((if b then yes else no) ++ rest) c code final) :
      ErasedTraps layouts p (.branch e yes no :: rest) c code final
  | loopBody (test : eval layouts p fuel c e = .ok (.bool true))
      (bad : ErasedTraps layouts p body c code final) : ErasedTraps layouts p (.loop e inv rank body :: rest) c code final
  | loopNext (test : eval layouts p fuel c e = .ok (.bool true))
      (bodyOk : ErasedExec layouts p body c .normal middle)
      (bad : ErasedTraps layouts p (.loop e inv rank body :: rest) middle code final) :
      ErasedTraps layouts p (.loop e inv rank body :: rest) c code final

/-- An IR range guard failure is a source arithmetic trap, for every pair of
machine values in the representation domain, not just the pilot's increments. -/
theorem size_add_guard_trap (x y : Nat) (hx : x < 2^64) (hy : y < 2^64)
    (failure : safeResult .add .unsigned (.bits .w64 (BitVec.ofNat 64 x))
      (.bits .w64 (BitVec.ofNat 64 y)) 0 9007199254740991 = .ok false) :
    checkedBinary .add (Val.nat .size x) (Val.nat .size y) = .error (.trap "E_OVERFLOW") := by
  rw [size_add_guard x y hx hy] at failure
  have bad : ¬x+y ≤ IntTy.size.max := by
    intro h
    simp only [h,decide_true] at failure
    cases failure
  rw [size_add_range x y hx hy]
  simp [bad]

theorem u32_shift8_guard (n : Nat) (hn : n < 2^32) :
    safeResult .shl .unsigned (.bits .w32 (BitVec.ofNat 32 n)) (.bits .w64 8) 0 4294967295 =
      .ok (decide (n*256 ≤ 4294967295)) := by
  simp [safeResult,Value.asInt,integer,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx,
    instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Value.asNat,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hn]
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.and_eq_true,decide_eq_true_eq]
  omega

theorem u32_shift8_guard_trap (n : Nat) (hn : n < 2^32)
    (failure : safeResult .shl .unsigned (.bits .w32 (BitVec.ofNat 32 n)) (.bits .w64 8) 0 4294967295 = .ok false) :
    checkedBinary .shl (Val.nat .u32 n) (Val.nat .i53 8) = .error (.trap "E_OVERFLOW") := by
  rw [u32_shift8_guard n hn] at failure
  have bad : ¬n*256 ≤ 4294967295 := by
    intro h
    simp only [h,decide_true] at failure
    cases failure
  exact (S6.Pilot.u32_shift8_range n hn).trans (by simp [bad])

/-- The IR scalar Option tag is the conversion's source range test. -/
theorem option_tag (f : Frame) (s : State) (n : Nat) (hn : n < 2^64) :
    evalBool f s (.inRange .unsigned (.lit (.bits .w64 (BitVec.ofNat 64 n))) 0 4294967295) =
      .ok (decide (n ≤ 4294967295)) := by
  simp [evalBool,Validator.Showcase.FragmentV1.eval,Value.asInt,integer,Value.asBool,
    Bind.bind,Except.bind,Pure.pure,Except.pure,show (Signedness.unsigned == .signed) = false from rfl,
    BitVec.toNat_ofNat,Width.bits,Nat.mod_eq_of_lt hn]
  omega

/-- A failed generated unwrap guard transfers to source evaluation; source
completion is not assumed. The source argument may be any expression. -/
theorem scalar_option_guard_trap (f : Frame) (s : State) (n : Nat) (hn : n < 2^64)
    (argument : eval layouts p fuel c actual = .ok (Val.nat .size n))
    (failure : evalBool f s (.inRange .unsigned (.lit (.bits .w64 (BitVec.ofNat 64 n))) 0 4294967295) = .ok false) :
    eval layouts p (fuel+2) c (.unwrap (.tryU32 actual)) = .error (.trap "E_UNWRAP_NONE") := by
  rw [option_tag f s n hn] at failure
  have bad : ¬n ≤ 4294967295 := by
    intro h
    simp only [h,decide_true] at failure
    cases failure
  have integer : (Val.nat .size n).asNat = .ok n := by
    simp [Val.nat,Val.asNat,Value.asNat,IntTy.width,Width.bits,Nat.mod_eq_of_lt hn]; rfl
  exact (scalar_option argument integer).trans (by simp [IntTy.max,bad])

/-- Permission, initialization, no-wrap and extent failures use the very same
calculator as FragmentV1, so a false access guard is an immediate source trap. -/
theorem memory_guard_trap (ctx : Context) (buffer field : String) (i : Nat) (write : Bool)
    (descriptor : ctx.buffer buffer = .ok b)
    (permission : (write && (!b.writable || b.role == .source || b.role == .constant)) = false)
    (failure : accessAddress (memoryProgram layouts)
      ⟨"",[],[{b with name := buffer}],[]⟩ ctx.heap buffer
      (.lit (.bits .w64 (BitVec.ofNat 64 i))) field write = .ok (view,fld,addr,false)) :
    address layouts ctx buffer i field write = .error (.trap "E_INDEX_OUT_OF_RANGE") := by
  simp only [address,descriptor,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,failure,permission]
  rfl

/-- Explicit producer bounds guards precede the shared access check. A failed
bounds guard is already enough to force the source access to trap. -/
theorem index_guard_trap (ctx : Context) (buffer field : String) (i : Nat)
    (descriptor : ctx.buffer buffer = .ok b)
    (layout : (memoryProgram layouts).layout b.layout = .ok recordLayout)
    (valid : recordLayout.valid = true)
    (lookup : recordLayout.fields.find? (·.name == field) = some fld)
    (hi : i < 2^64) (failed : ¬i < b.length) (write : Bool)
    (permission : (write && (!b.writable || b.role == .source || b.role == .constant)) = false) :
    address layouts ctx buffer i field write = .error (.trap "E_INDEX_OUT_OF_RANGE") := by
  simp [address,descriptor,accessAddress,Frame.buffer,Option.toExcept,List.find?,layout,valid,lookup,
    Validator.Showcase.FragmentV1.eval,Value.asNat,Width.bits,Nat.mod_eq_of_lt hi,failed,permission,
    lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rfl

/-- The u32 bit-or guard is redundant, independently of kind's lexer bound. -/
theorem u32_or_guard (f : Frame) (s : State) (x y : BitVec 32) :
    evalBool f s (.inRange .unsigned
      (.binary .or .unsigned (.lit (.bits .w32 x)) (.lit (.bits .w32 y))) 0 4294967295) = .ok true := by
  have bound : (x ||| y).toNat ≤ 4294967295 := by have h := (x ||| y).isLt; omega
  simp only [BitVec.toNat_or] at bound
  simp [evalBool,Validator.Showcase.FragmentV1.eval,unsigned_or32,Value.asInt,integer,
    Value.asBool,Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure,
    show (Signedness.unsigned == .signed) = false from rfl]
  omega

/-- Generic actual IR guard transition, used with the arithmetic and Option
lemmas above. The guard cannot be mistaken for an annotation failure. -/
theorem ir_guard_failure (p : Validator.Showcase.FragmentV1.Program) (c : Config) (guard : Validator.Showcase.FragmentV1.Expr)
    (site : Site) (code : String) (bad : evalBool c.frame c.state guard = .ok false) :
    step p {c with todo := .stmt (.guard guard site code) :: c.todo} = .halt (.guardFailure site code) c := by
  simp [step,perform,performStmt,bad,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms size_add_guard_trap
#print axioms scalar_option_guard_trap
#print axioms index_guard_trap
#print axioms u32_shift8_guard_trap
end S6.Surface
