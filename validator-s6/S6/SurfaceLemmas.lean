import S6.SurfaceTerms
import Validator.Showcase.FragmentV1Rules.Arithmetic

/-!
[inferred] Construct rules for the pilot. Hypotheses mention expression
correspondence, not termination of a source function.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 elaboration lemmas.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option linter.unusedSimpArgs false

/-- Pure calls evaluate the actual argument once, then enter a source binding. -/
theorem predicate_expansion (lookup : p.find? (·.name == name) = some fn)
    (params : fn.params = [⟨arg,ty,false⟩]) (body : fn.body = [.result rhs])
    (value : eval layouts p fuel c actual = .ok v) :
    eval layouts p (fuel+1) c (.call name [actual]) =
      eval layouts p fuel { c with locals := [(arg,v)] } rhs := by
  simp [Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,eval,lookup,params,body,value,lift,Option.toExcept]

theorem pure_call_branch (lookup : p.find? (·.name == name) = some fn)
    (arguments : args.mapM (eval layouts p fuel c) = .ok vs)
    (arity : vs.length = fn.params.length) (modes : fn.params.any (·.inout_) = false)
    (body : fn.body = [.branch test [.result yes] [.result no]]) :
    eval layouts p (fuel+1) c (.call name args) =
      (do
        let v ← eval layouts p fuel {c with locals := (fn.params.map (·.name)).zip vs} test
        if ← lift v.asBool then
          eval layouts p fuel {c with locals := (fn.params.map (·.name)).zip vs} yes
        else eval layouts p fuel {c with locals := (fn.params.map (·.name)).zip vs} no) := by
  simp [eval,lookup,arguments,arity,modes,body,lift,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError]

/-- The prepared test may be used instead of entering the right operand. -/
theorem short_circuit_and (left : eval layouts p fuel c lhs = .ok (.bool b)) :
    eval layouts p (fuel+1) c (.binary .andThen lhs rhs) =
      (if b then do pure (.bool (← lift (← eval layouts p fuel c rhs).asBool))
       else pure (.bool false)) := by
  simp [Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,eval,left,lift,Val.asBool]

theorem short_circuit_or (left : eval layouts p fuel c lhs = .ok (.bool b)) :
    eval layouts p (fuel+1) c (.binary .orElse lhs rhs) =
      (if b then pure (.bool true)
       else do pure (.bool (← lift (← eval layouts p fuel c rhs).asBool))) := by
  simp [Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,eval,left,lift,Val.asBool]

/-- A range-test tag and conditional payload implement `try_from`; unwrap
checks the tag before exposing that payload. This includes failure. -/
theorem scalar_option (value : eval layouts p fuel c arg = .ok v)
    (integer : v.asNat = .ok n) :
    eval layouts p (fuel+2) c (.unwrap (.tryU32 arg)) =
      if n ≤ IntTy.u32.max then .ok (.scalar .u32 (.bits .w32 (BitVec.ofNat 32 n)))
      else .error (.trap "E_UNWRAP_NONE") := by
  by_cases h : n ≤ IntTy.u32.max <;> simp [Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,eval,value,integer,lift,h] <;> rfl

/-- Integer arithmetic in the surface traps exactly when the explicit range
proposition is false; bit-vector wrap cannot hide that failure. -/
theorem size_add_range (x y : Nat) (hx : x < 2^64) (hy : y < 2^64) :
    checkedBinary .add (Val.nat .size x) (Val.nat .size y) =
      if x+y ≤ IntTy.size.max then .ok (Val.nat .size (x+y))
      else .error (.trap "E_OVERFLOW") := by
  simp [Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,checkedBinary,IntTy.signed,Val.nat,IntTy.width,Value.asNat,lift,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy,Width.bits,
    show (IntTy.size != .size) = false from rfl]
  split <;> rfl

/-- The IR guard tests the same mathematical sum as the source operation. -/
theorem size_add_guard (x y : Nat) (hx : x < 2^64) (hy : y < 2^64) :
    safeResult .add .unsigned (.bits .w64 (BitVec.ofNat 64 x))
      (.bits .w64 (BitVec.ofNat 64 y)) 0 9007199254740991 =
      .ok (decide (x+y ≤ IntTy.size.max)) := by
  simp [Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,safeResult,Value.asInt,integer,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy,IntTy.max,
    show (Signedness.unsigned == .signed) = false from rfl]
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.and_eq_true,decide_eq_true_eq]
  change ((0 : Int) ≤ (x : Int) + y ∧ (x : Int) + y ≤ 9007199254740991) ↔
    decide (x+y ≤ 9007199254740991) = true
  rw [decide_eq_true_eq]
  omega

/-- Source record selection observes one field, independently of the other
seven scalarized State fields. -/
theorem record_field (read : c.read record = .ok (.record fields))
    (lookup : fields.find? (·.1 == field) = some (field,v)) :
    eval layouts p (fuel+1) c (.field record field) = .ok v := by
  simp [Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,eval,read,getField,lookup,lift,Option.toExcept]

/-- The byte/init observation is the same function on either side. It does
not require equality of temporary cells, access traces, or instruction budgets. -/
theorem observation_shared (a : EntryInput) (s t : State) (mem : s.mem = t.mem)
    (initialized : s.initialized = t.initialized) (ntok nref consumed : Nat) :
    observeChecked a s.mem s.initialized ntok nref consumed =
      observeChecked a t.mem t.initialized ntok nref consumed := by rw [mem,initialized]

#print axioms predicate_expansion
#print axioms scalar_option
#print axioms size_add_guard
end S6.Surface
