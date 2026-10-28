import S6.ScanLine.Callees

/-!
[inferred] Apply a frozen joint at the actual source callee scope and IR frame.
Arguments and copy-out remain the caller's obligations. No helper is reproved.
-- @ref LLP 0002.003.001#8-the-s6-pilot — scope-local joints compose through the generic call rules.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot

theorem joint_call_value
    (normal : Joint.Normal fn surface contract) (ready : FrameReady fn c)
    (inputs : contract a c entry)
    (returned : surface.result = some ty)
    (lookup : fullProgram.find? (·.name == surface.name) = some surface)
    (arguments : ArgumentsPath fullLayouts fullProgram surface surface.params args [] []
      s.context.reservations s.loans s entry caller copies)
    (copyReady : ∀ (t : Config) (result : List Value) (final : Scope),
      Checked lexerS3 a fn.body c .returned result t →
      SharedStateAgree fn c.frame t.state final.context →
      ∃ after_, copyOut caller final.context copies = .ok after_) :
    ∃ (values : List Value) (t : Config) (result : Val) (final : Scope) (after_ : Surface.Context),
      Checked lexerS3 a fn.body c .returned values t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      ExprPath fullLayouts fullProgram (.call surface.name args) s result {s with context := after_} ∧
      Surface.returnValues result = .ok values ∧
      SharedStateAgree fn c.frame t.state final.context ∧
      copyOut caller final.context copies = .ok after_ := by
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returns,shared⟩ := normal a c entry ready inputs
  have body' : BodyPath fullLayouts fullProgram surface.body entry (.returned result) final := by
    simpa only [Joint.bodyFlow,returned] using body
  obtain ⟨after_,copy⟩ := copyReady t values final checked shared
  exact ⟨values,t,result,final,after_,checked,frame,callers,
    ExprPath.call lookup arguments body' copy,returns,shared,copy⟩

/-- Helpers without scalar/record inouts always have a copy-out. Private source
locals, reservations and scalar loans are restored by the generic call rule. -/
theorem joint_call_no_copy
    (normal : Joint.Normal fn surface contract) (ready : FrameReady fn c)
    (inputs : contract a c entry)
    (returned : surface.result = some ty)
    (lookup : fullProgram.find? (·.name == surface.name) = some surface)
    (arguments : ArgumentsPath fullLayouts fullProgram surface surface.params args [] []
      s.context.reservations s.loans s entry caller []) :
    ∃ (values : List Value) (t : Config) (result : Val) (final : Scope),
      Checked lexerS3 a fn.body c .returned values t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      ExprPath fullLayouts fullProgram (.call surface.name args) s result
        {s with context := {caller with heap := final.context.heap}} ∧
      Surface.returnValues result = .ok values ∧
      SharedStateAgree fn c.frame t.state final.context := by
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returns,shared⟩ := normal a c entry ready inputs
  have body' : BodyPath fullLayouts fullProgram surface.body entry (.returned result) final := by
    simpa only [Joint.bodyFlow,returned] using body
  exact ⟨values,t,result,final,checked,frame,callers,
    ExprPath.call lookup arguments body' rfl,returns,shared⟩

theorem joint_call_unit
    (normal : Joint.Normal fn surface contract) (ready : FrameReady fn c)
    (inputs : contract a c entry) (unit : surface.result = none)
    (lookup : fullProgram.find? (·.name == surface.name) = some surface)
    (arguments : ArgumentsPath fullLayouts fullProgram surface surface.params args [] []
      s.context.reservations s.loans s entry caller copies)
    (copyReady : ∀ (t : Config) (result : List Value) (final : Scope),
      Checked lexerS3 a fn.body c .returned result t →
      SharedStateAgree fn c.frame t.state final.context →
      ∃ after_, copyOut caller final.context copies = .ok after_) :
    ∃ (t : Config) (final : Scope) (after_ : Surface.Context),
      Checked lexerS3 a fn.body c .returned [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      ExprPath fullLayouts fullProgram (.call surface.name args) s .unit {s with context := after_} ∧
      SharedStateAgree fn c.frame t.state final.context ∧
      copyOut caller final.context copies = .ok after_ := by
  obtain ⟨values,t,result,final,checked,frame,callers,body,resultUnit,returns,shared⟩ := normal a c entry ready inputs
  have resultEq := resultUnit unit
  subst result
  have valuesEq : values = [] := (Except.ok.inj returns).symm
  subst values
  have body' : BodyPath fullLayouts fullProgram surface.body entry .normal final := by
    simpa only [Joint.bodyFlow,unit] using body
  obtain ⟨after_,copy⟩ := copyReady t [] final checked shared
  exact ⟨t,final,after_,checked,frame,callers,
    ExprPath.callNormal lookup arguments body' copy,shared,copy⟩

#print axioms joint_call_value
#print axioms joint_call_no_copy
#print axioms joint_call_unit
end S6.ScanLine
