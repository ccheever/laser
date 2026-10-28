import S6.ScanLine.ResultShape.Control

/-!
[inferred] Expression continuations preserve a syntactically known result
constructor; nested calls remain unrestricted at an `any` continuation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic expression shape transport.
-/
namespace S6.ScanLine.ResultShape
open Validator.Showcase.FragmentV1 S6.Surface
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {layouts : List Layout} {p : Surface.Program} {m : Machine}

theorem expression_step (shape : ExprShape tag e) (stack : ExprStack root mode tag m.stack) :
    SafeMachine root (machineStep layouts p {m with control := .expression e}) := by
  cases shape with
  | any =>
    cases e with
    | var name | field name field | len name => exact accept_any stack
    | num kind n => exact accept_any stack
    | boolean b => exact .value (tag := .any) True.intro stack
    | noneSize => exact .value (tag := .any) True.intro stack
    | unary op value =>
      cases op
      · exact .expression .any (.unary .any stack)
      · cases value <;> first | exact accept_any stack | exact .expression .any (.unary .any stack)
    | cast value kind | isNone value | someSize value | tryU32 value | unwrap value | select value field =>
      exact .expression .any (.unary .any stack)
    | group value | newline value => exact .expression .any stack
    | binary op lhs rhs => exact .expression .any (.binaryLeft .any stack)
    | conditional test yes no => exact .expression .any (.conditional .any .any stack)
    | index buffer index | element buffer index field | recordIndex buffer index => exact .expression .any (.index stack)
    | matchNat value arms => exact .expression .any (.matchNat (fun _ _ => .any) stack)
    | record name fields =>
      cases fields
      · exact .value (tag := .any) True.intro stack
      · exact .expression .any (.recordField stack)
    | call name args =>
      simp only [machineStep,Id.run,pure]
      split
      · exact .failed
      · exact begin_arguments_safe stack
  | boolean => exact .value (tag := .boolean) True.intro stack
  | integer =>
    simp only [machineStep,Id.run,pure]
    apply accept_shape stack
    intro v run
    split at run
    · cases run; exact ⟨rfl,rfl⟩
    · cases run
  | binary operation => exact .expression .any (.binaryLeft (.boolean operation) stack)
  | noneSize => exact .value (tag := .optionSize) True.intro stack
  | someSize => exact .expression .any (.unary .someSize stack)
  | isNone => exact .expression .any (.unary .isNone stack)
  | cast => exact .expression .any (.unary .cast stack)
  | group shape | newline shape => exact .expression shape stack
  | conditional yes no => exact .expression .any (.conditional yes no stack)
  | matchNat choices => exact .expression .any (.matchNat choices stack)

theorem value_step (shape : tag.holds value) (stack : ExprStack root mode tag m.stack) :
    SafeMachine root (machineStep layouts p {m with control := .value value}) := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases stack with
  | binding restCode tail => exact .statements restCode tail
  | assignment restCode tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact .failed
    · exact .statements restCode tail
  | placeIndex restCode tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact .failed
    · apply prepare_assignment_safe
      · exact restCode
      · exact tail
  | discard restCode tail => cases value <;> first | exact .statements restCode tail | exact .failed
  | returnValue tail => exact .flow (by intro v same; cases same; exact shape) tail
  | assertion restCode tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact .statements restCode tail
    · exact .failed
    · exact .failed
  | branch yesCode noCode restCode tail =>
    simp only [machineStep,Id.run,pure]
    split
    · rename_i b _
      cases b
      · exact .statements (body_append noCode restCode) tail
      · exact .statements (body_append yesCode restCode) tail
    · exact .failed
  | whileInvariant bodyCode restCode fits tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact begin_invariants_safe bodyCode restCode fits tail
    · exact .failed
    · exact .failed
  | whileTest bodyCode restCode tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact .expression .any (.whileRank bodyCode restCode tail)
    · exact .statements restCode tail
    · exact .failed
  | whileRank bodyCode restCode tail =>
    simp only [machineStep,Id.run,pure]
    split
    · split
      · exact .failed
      · exact .statements bodyCode (.whileBody bodyCode restCode tail)
    · exact .failed
  | rangeLo bodyCode restCode tail => exact .expression .any (.rangeHi bodyCode restCode tail)
  | rangeHi bodyCode restCode tail =>
    simp only [machineStep,Id.run,pure]
    split
    · split
      · exact .failed
      · exact begin_range_safe bodyCode restCode tail
    · exact .failed
  | unary operation tail =>
    apply accept_shape tail
    intro out run
    exact unary_shape operation run
  | binaryLeft operation tail =>
    simp only [machineStep,Id.run,pure]
    split
    · split
      · split
        · exact .value (binary_bool_literal operation) tail
        · exact .expression .any (.binaryRight operation tail)
      · exact .failed
    · exact .expression .any (.binaryRight operation tail)
  | binaryRight operation tail =>
    simp only [machineStep,Id.run,pure]
    split
    · apply accept_shape tail
      intro out run
      rename_i short
      cases boolean : value.asBool with
      | error e => simp [boolean,lift,Except.mapError,Bind.bind,Except.bind] at run
      | ok b =>
        have equal : .bool b = out := by simpa [boolean,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure] using run
        subst out
        exact binary_bool_literal operation
    · apply accept_shape tail
      intro out run
      exact binary_shape operation run
  | conditional yes no tail =>
    simp only [machineStep,Id.run,pure]
    split
    · rename_i b _
      cases b
      · exact .expression no tail
      · exact .expression yes tail
    · exact .failed
  | index tail => exact accept_any tail
  | matchNat choices tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact .failed
    · split
      · exact .failed
      · rename_i found
        exact .expression (choices _ (List.mem_of_find?_eq_some found)) tail
  | recordField tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact .value (tag := .any) True.intro tail
    · exact .expression .any (.recordField tail)
  | argument tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact .failed
    · exact begin_arguments_safe tail

end S6.ScanLine.ResultShape
