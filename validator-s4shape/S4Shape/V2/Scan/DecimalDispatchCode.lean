import S4Shape.V2.Scan.DecimalEntryCode

/-!
[inferred] The actual identifier predicate is false on digits; the literal
route condition is checked directly, independently of removed predicate locals.
-- @ref LLP 0002.003#118-s4-the-route — concrete decimal dispatch without a helper oracle.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanDecimal (setup test)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem route_test (variant : Bool) : test (routeCode variant) =
    if variant then .orElse
      (.orElse (.orElse
        (.andThen (.binary .ge .unsigned (.local "c@1484") (.lit (u8 65)))
          (.binary .le .unsigned (.local "c@1484") (.lit (u8 90))))
        (.andThen (.binary .ge .unsigned (.local "c@1484") (.lit (u8 97)))
          (.binary .le .unsigned (.local "c@1484") (.lit (u8 122)))))
        (.binary .eq .unsigned (.local "c@1484") (.lit (u8 95))))
      (.binary .gt .unsigned (.local "vendor@1684") (.local "i@1393"))
    else .local "$shortCircuitResult63" := by cases variant <;> rfl

theorem dispatch_certificate (variant : Bool) (a : EntryInput) (m : Mem) (cursor byte : Nat)
    (hn : cursor < 2^64) (digit : digitByte byte = true) :
    ∃ e, entryExec variant a m (dispatchInput cursor byte) (setup (routeCode variant)) = .ok (e,.normal) ∧
      Hoare.Symbolic.eval e (Scan.sourceLengths a) (test (routeCode variant)) = .ok (.bool false) ∧
      Hoare.Symbolic.read e "c@1484" = .ok (u8 byte) ∧
      Hoare.Symbolic.read e "i@1393" = .ok (u64 cursor) := by
  have digits : 48 ≤ byte ∧ byte ≤ 57 := by simpa [digitByte] using digit
  have byte8 : byte < 256 := by omega
  have byte64 : byte < 2^64 := by omega
  have notUpper : ¬65 ≤ byte := by omega
  have notLower : ¬97 ≤ byte := by omega
  have notUnderscore : byte ≠ 95 := by omega
  cases variant <;> refine ⟨_,(by
    change execControl _ _ _ _ _ _ = _
    repeat' first
    | control_step
    | solve | simp (disch := omega) [*,dispatchInput,entryKeep,Scan.scanReadonly,Hoare.Symbolic.eval,
        Hoare.Symbolic.read,List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
        u64,u8,Ty.accepts,unsigned_eq,unsigned_lt,unsigned_gt,unsigned_ge,unsigned_le,Width.bits,bits_beq,
        Value.asBool,BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq,Nat.mod_eq_of_lt] <;> (first | rfl | omega | constructor <;> rfl)
    | solve | rfl),?_,?_,?_⟩
  all_goals simp (disch := omega) [*,route_test,Hoare.Symbolic.eval,Hoare.Symbolic.read,List.find?,
    dispatchInput,u64,u8,unsigned_eq,unsigned_lt,unsigned_gt,unsigned_ge,unsigned_le,Value.asBool,Width.bits,
    bits_beq,BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq,Nat.mod_eq_of_lt,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms dispatch_certificate
end S4Shape.V2.ScanProgress.Decimal
