import S6.ScanLine.SelectCertificates
import S6.ScanLine.OtherArmAdapters

/-!
[inferred] The frozen nested dispatcher is assembled by one generic selector
rule and the seven previously checked arms. Source guards consume Callees at
actual scopes; IR preparation preserves the common route endpoint relation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — whole token-dispatch composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 16000000
variable {a : EntryInput} {origin c : Config} {s : Scope} {initial current : LexState}
  {start finish cursor available vendor : Nat} {byte : BitVec 8}

theorem selected_color_shape : colorIgnored = ScanSplit.Quoted.colorArm := rfl
theorem selected_template_shape : templateIgnored = ScanSplit.Quoted.templateArm := rfl
theorem selected_quote_shape : quotedIgnored = ScanSplit.Quoted.quoteArm := rfl
theorem selected_decimal_shape : decimalIgnored = ScanDecimal.arm := rfl

theorem color_dispatch (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ArmResult a origin c s initial current start finish cursor available afterTemplate [colorDispatch] := by
  obtain ⟨env,run,test⟩ := color_selector byte
  have run := protect_selector (by simp [Avoids,routeExtra,colorPrep_shape]) run
  have input : Inputs c [("c@1484",.bits .w8 byte)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact ready.input _ (by simp [routeInput])
  have sourceTest := route_byte_test (literal := 35) ready (by decide)
  change ArmResult a origin c s initial current start finish cursor available
    (.ite colorPrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272"))) colorIgnored punctuationBody) [colorDispatch]
  apply arm_select (yesSource := color) (noSource := punctuation) ready.live run test input
  · intro q path todo
    have after : RouteReady a origin {q with todo := c.todo} s initial current start finish cursor available vendor byte := ((ready.with_todo _).after_read path).with_todo _
    cases yes : (byte.toNat == 35)
    · simpa only [yes,Bool.false_eq_true,ite_false,ScanSplit.IdentPunct.punctSyntax] using punct_selected callees after
    · simpa only [yes,ite_true,selected_color_shape] using color_selected callees after
  · intro flow final body
    rw [color_dispatch_shape]
    apply Prefix.branch sourceTest
    simpa only [List.append_nil,ScalarPredicate.meaning] using body

theorem template_dispatch (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ArmResult a origin c s initial current start finish cursor available afterQuote [templateDispatch] := by
  obtain ⟨env,run,test⟩ := template_selector byte
  have run := protect_selector (by simp [Avoids,routeExtra,templatePrep_shape]) run
  have input : Inputs c [("c@1484",.bits .w8 byte)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact ready.input _ (by simp [routeInput])
  have sourceTest := route_byte_test (literal := 96) ready (by decide)
  change ArmResult a origin c s initial current start finish cursor available
    (.ite templatePrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256"))) templateIgnored afterTemplate) [templateDispatch]
  apply arm_select (yesSource := template) (noSource := [colorDispatch]) ready.live run test input
  · intro q path todo
    have after : RouteReady a origin {q with todo := c.todo} s initial current start finish cursor available vendor byte := ((ready.with_todo _).after_read path).with_todo _
    cases yes : (byte.toNat == 96)
    · simpa only [yes,Bool.false_eq_true,ite_false] using color_dispatch callees after
    · simpa only [yes,ite_true,selected_template_shape] using template_selected callees after
  · intro flow final body
    rw [template_dispatch_shape]
    apply Prefix.elseIf sourceTest
    simpa only [List.append_nil,ScalarPredicate.meaning] using body

theorem quote_dispatch (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ArmResult a origin c s initial current start finish cursor available afterDigit [quoteDispatch] := by
  obtain ⟨env,run,test⟩ := quote_selector byte
  have run := protect_selector (by simp [Avoids,routeExtra,quotePrep_shape]) run
  have input : Inputs c [("c@1484",.bits .w8 byte)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact ready.input _ (by simp [routeInput])
  have sourceTest := route_byte_test (literal := 34) ready (by decide)
  change ArmResult a origin c s initial current start finish cursor available
    (.ite quotePrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209"))) quotedIgnored afterQuote) [quoteDispatch]
  apply arm_select (yesSource := quoted) (noSource := [templateDispatch]) ready.live run test input
  · intro q path todo
    have after : RouteReady a origin {q with todo := c.todo} s initial current start finish cursor available vendor byte := ((ready.with_todo _).after_read path).with_todo _
    cases yes : (byte.toNat == 34)
    · simpa only [yes,Bool.false_eq_true,ite_false] using template_dispatch callees after
    · simpa only [yes,ite_true,selected_quote_shape] using quote_selected callees after
  · intro flow final body
    rw [quote_dispatch_shape]
    apply Prefix.elseIf sourceTest
    simpa only [List.append_nil,ScalarPredicate.meaning] using body

theorem decimal_dispatch (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ArmResult a origin c s initial current start finish cursor available nonIdentifier [decimalDispatch] := by
  obtain ⟨env,run,test⟩ := digit_selector byte
  have run := protect_selector (by simp [Avoids,routeExtra,digitPrep_shape]) run
  have input : Inputs c [("c@1484",.bits .w8 byte)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact ready.input _ (by simp [routeInput])
  have sourceTest := scalar_predicate_call callees a .digit byte s (ExprPath.var ready.byteRead)
  change ArmResult a origin c s initial current start finish cursor available
    (.ite digitPrep (.local "$shortCircuitResult78") decimalIgnored afterDigit) [decimalDispatch]
  apply arm_select (yesSource := decimal) (noSource := [quoteDispatch]) ready.live run test input
  · intro q path todo
    have after : RouteReady a origin {q with todo := c.todo} s initial current start finish cursor available vendor byte := ((ready.with_todo _).after_read path).with_todo _
    cases yes : digitByte byte.toNat
    · simpa only [yes,Bool.false_eq_true,ite_false] using quote_dispatch callees after
    · simpa only [yes,ite_true,selected_decimal_shape] using number_selected callees after yes
  · intro flow final body
    rw [decimal_dispatch_shape]
    apply Prefix.elseIf sourceTest
    simpa only [List.append_nil,ScalarPredicate.meaning] using body

theorem dispatch_joint (callees : Callees) (ready : RouteReady a origin c s initial current start finish cursor available vendor byte) :
    ArmResult a origin c s initial current start finish cursor available ScanSplit.route [dispatch] := by
  have hn : a.n ≤ 16777214 := ready.inv.1.1.1.1
  have bound : finish ≤ a.n := ready.inv.2.2.2.2.2.2.1
  obtain ⟨env,run,has⟩ := identifier_test_exec byte vendor cursor (by have := ready.vendorBound; omega) (by have := ready.inside; omega)
  have run := protect_selector (by simp [Avoids,routeExtra,identifierPrep_shape]) run
  have test : CoreRules.Symbolic.eval env CoreRules.Symbolic.noLengths (.local "$shortCircuitResult63") =
      .ok (.bool (identifierFlag byte vendor cursor)) := by
    change CoreRules.Symbolic.read env "$shortCircuitResult63" = .ok (.bool (identifierFlag byte vendor cursor))
    exact has ("$shortCircuitResult63",.bool (identifierFlag byte vendor cursor)) (by simp)
  have input : Inputs c [("c@1484",.bits .w8 byte),("vendor@1684",u64 vendor),("i@1393",u64 cursor)] := by
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact ready.input _ (by simp [routeInput])
  have sourceTest := route_identifier_test callees ready
  change ArmResult a origin c s initial current start finish cursor available
    (.ite identifierPrep (.local "$shortCircuitResult63") identifierBody nonIdentifier) [dispatch]
  apply arm_select (yesSource := identifier) (noSource := [decimalDispatch]) ready.live run test input
  · intro q path todo
    have after : RouteReady a origin {q with todo := c.todo} s initial current start finish cursor available vendor byte := ((ready.with_todo _).after_read path).with_todo _
    cases yes : identifierFlag byte vendor cursor
    · simpa only [yes,Bool.false_eq_true,ite_false] using decimal_dispatch callees after
    · have selected : vendor > cursor ∨ wordByte byte.toNat=true := by
        by_cases progress : vendor > cursor
        · exact Or.inl progress
        · right
          cases letters : letterByte byte.toNat <;> cases underscore : (byte.toNat == 95) <;>
            simp_all [identifierFlag,wordByte]
      simpa only [yes,ite_true] using identifier_selected callees after selected
  · intro flow final body
    rw [dispatch_shape]
    apply Prefix.elseIf sourceTest
    simpa only [List.append_nil,ScalarPredicate.meaning] using body

#print axioms dispatch_joint
end S6.ScanLine
