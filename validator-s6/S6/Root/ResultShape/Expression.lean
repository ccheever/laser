import S6.Root.ResultShape.Control

/-!
[inferred] Expression continuations preserve a syntactically known result
constructor; nested calls remain unrestricted at an `any` continuation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic expression shape transport.
-/
namespace S6.Root.ResultShape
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
      · exact .expression .any (.unary stack)
      · cases value <;> first | exact accept_any stack | exact .expression .any (.unary stack)
    | cast value kind | isNone value | someSize value | tryU32 value | unwrap value | select value field =>
      exact .expression .any (.unary stack)
    | group value | newline value => exact .expression .any stack
    | binary op lhs rhs => exact .expression .any (.binaryLeft stack)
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
  | record =>
    rename_i name fields
    cases fields with
    | nil => exact .value (tag := .record []) rfl stack
    | cons field rest =>
      rcases field with ⟨name,expression,pun⟩
      exact .expression .any (.namedRecordField rfl stack)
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
  | unary tail => exact accept_any tail
  | binaryLeft tail =>
    simp only [machineStep,Id.run,pure]
    split
    · split
      · split
        · exact .value (tag := .any) True.intro tail
        · exact .expression .any (.binaryRight tail)
      · exact .failed
    · exact .expression .any (.binaryRight tail)
  | binaryRight tail =>
    simp only [machineStep,Id.run,pure]
    split <;> exact accept_any tail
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
  | namedRecordField namesMatch tail =>
    simp only [machineStep,Id.run,pure]
    split
    · apply Safe.value (tag := .record _)
      · simpa only [Tag.holds,List.map_append,List.map_cons,List.map_nil,List.append_nil] using namesMatch
      · exact tail
    · apply Safe.expression ExprShape.any
      apply ExprStack.namedRecordField _ tail
      simpa only [List.map_append,List.map_cons,List.map_nil,List.append_assoc,List.cons_append,List.nil_append] using namesMatch
  | argument tail =>
    simp only [machineStep,Id.run,pure]
    split
    · exact .failed
    · exact begin_arguments_safe tail

end S6.Root.ResultShape
