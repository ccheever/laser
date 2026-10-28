import S6.ScanLine.ArmResult
import S6.ScanLine.ScalarPredicateCall
import Validator.Showcase.LexerCore.ScanIdentPunct.Tests

/-!
[inferred] Inlined IR selectors expose exactly the booleans returned by the
supplied source scalar joints. All finite preparations retain the route locals.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic conditional routing certificates.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 10000000

def routeExtra : List Name := ["c@1484","begin@1610","vendor@1684","kind@1773"]

theorem protect_selector (avoid : Avoids routeExtra stmt)
    (run : CoreRules.Symbolic.exec scanLineFn.locals Scan.scanKeep CoreRules.Symbolic.noLengths env stmt = .ok (env',none)) :
    CoreRules.Symbolic.exec scanLineFn.locals routeKeep CoreRules.Symbolic.noLengths env stmt = .ok (env',none) :=
  (exec_protect routeExtra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths stmt avoid env).trans run

theorem digit_selector (byte : BitVec 8) :
    ∃ env, CoreRules.Symbolic.exec scanLineFn.locals Scan.scanKeep CoreRules.Symbolic.noLengths [("c@1484",.bits .w8 byte)] digitPrep = .ok (env,none) ∧
      CoreRules.Symbolic.eval env CoreRules.Symbolic.noLengths (.local "$shortCircuitResult78") = .ok (.bool (digitByte byte.toNat)) := by
  by_cases lower : 48 ≤ byte.toNat <;> by_cases upper : byte.toNat ≤ 57
  all_goals simp [digitPrep_shape,CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,
    Scan.scanKeep,Scan.scanReadonly,u8,Ty.accepts,Value.asBool,unsigned_ge,unsigned_le,Width.bits,BitVec.toNat_ofNat,
    lower,upper,digitByte,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem quote_selector (byte : BitVec 8) :
    ∃ env, CoreRules.Symbolic.exec scanLineFn.locals Scan.scanKeep CoreRules.Symbolic.noLengths [("c@1484",.bits .w8 byte)] quotePrep = .ok (env,none) ∧
      CoreRules.Symbolic.eval env CoreRules.Symbolic.noLengths
        (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209"))) = .ok (.bool (byte.toNat == 34)) := by
  refine ⟨_,(by rw [quotePrep_shape]; rfl),?_⟩
  simp [CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,u8,unsigned_eq,Value.asBool,byte_eq byte 34 (by decide),
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  apply Bool.eq_iff_iff.mpr
  simpa only [beq_iff_eq,Width.bits] using byte_eq byte 34 (by decide)

theorem template_selector (byte : BitVec 8) :
    ∃ env, CoreRules.Symbolic.exec scanLineFn.locals Scan.scanKeep CoreRules.Symbolic.noLengths [("c@1484",.bits .w8 byte)] templatePrep = .ok (env,none) ∧
      CoreRules.Symbolic.eval env CoreRules.Symbolic.noLengths
        (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256"))) = .ok (.bool (byte.toNat == 96)) := by
  refine ⟨_,(by rw [templatePrep_shape]; rfl),?_⟩
  simp [CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,u8,unsigned_eq,Value.asBool,byte_eq byte 96 (by decide),
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  apply Bool.eq_iff_iff.mpr
  simpa only [beq_iff_eq,Width.bits] using byte_eq byte 96 (by decide)

theorem color_selector (byte : BitVec 8) :
    ∃ env, CoreRules.Symbolic.exec scanLineFn.locals Scan.scanKeep CoreRules.Symbolic.noLengths [("c@1484",.bits .w8 byte)] colorPrep = .ok (env,none) ∧
      CoreRules.Symbolic.eval env CoreRules.Symbolic.noLengths
        (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272"))) = .ok (.bool (byte.toNat == 35)) := by
  refine ⟨_,(by rw [colorPrep_shape]; rfl),?_⟩
  simp [CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,u8,unsigned_eq,Value.asBool,byte_eq byte 35 (by decide),
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  apply Bool.eq_iff_iff.mpr
  simpa only [beq_iff_eq,Width.bits] using byte_eq byte 35 (by decide)

variable {a : EntryInput} {origin c : Config} {s : Scope} {initial current : LexState}
  {start finish cursor available vendor : Nat} {byte : BitVec 8}

theorem route_byte_test (ready : RouteReady a origin c s initial current start finish cursor available vendor byte)
    (bound : literal < 256) :
    ExprPath fullLayouts fullProgram (.binary .eq (.var "c") (.num .u8 literal)) s (.bool (byte.toNat == literal)) s :=
  nat_eq (ExprPath.var ready.byteRead) (ExprPath.num (by change literal ≤ 255; omega)) byte.isLt bound

theorem route_identifier_test (callees : Callees)
    (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ExprPath fullLayouts fullProgram
      (.binary .orElse (.binary .orElse (.call "letter" [.var "c"]) (.binary .eq (.var "c") (.num .u8 95)))
        (.binary .gt (.var "vendor") (.var "i"))) s (.bool (identifierFlag byte vendor cursor)) s := by
  have bound : finish ≤ a.n := ready.inv.2.2.2.2.2.2.1
  have hn : a.n ≤ 16777214 := ready.inv.1.1.1.1
  exact ExprPath.orElse (ExprPath.orElse (scalar_predicate_call callees a .letter byte s (ExprPath.var ready.byteRead))
    (route_byte_test ready (by decide)))
      (identifier_gt ready.header ready.vendorRead (by have := ready.inside; omega) (by have := ready.vendorBound; omega))

#print axioms digit_selector
#print axioms route_identifier_test
end S6.ScanLine
