import S6.ScanLine.ResultShape.Machine
import S6.ScanLine.Calls

/-!
[observed] These certificates inspect only the existing return-expression
constructors. They prove no helper normal/trap joint and assume no completion.
[inferred] The generic preservation theorem recovers the constructors needed
when the supplied joint's flattened values select a source caller branch.
-- @ref LLP 0002.003.001#8-the-s6-pilot — local return-discriminator adapters.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ResultShape
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

macro "return_shape_cert" : tactic => `(tactic| (
  simp only [BodyShape,StmtShape]
  repeat' first
    | apply And.intro
    | exact True.intro
    | exact ExprShape.boolean
    | exact ExprShape.noneSize
    | exact ExprShape.someSize
    | apply ExprShape.binary; trivial
    | apply ExprShape.group
    | apply ExprShape.newline
    | apply ExprShape.conditional))

theorem letter_result_shape : BodyShape .boolean letter.body := by
  unfold letter
  return_shape_cert
theorem digit_result_shape : BodyShape .boolean digit.body := by
  unfold digit
  return_shape_cert
theorem hex_result_shape : BodyShape .boolean hexFn.body := by
  unfold hexFn
  return_shape_cert
theorem space_result_shape : BodyShape .boolean spaceFn.body := by
  unfold spaceFn
  return_shape_cert
theorem word_result_shape : BodyShape .boolean word.body := by
  unfold word
  return_shape_cert
theorem number_result_shape : BodyShape .boolean numberOverflows.body := by
  unfold numberOverflows
  return_shape_cert
theorem template_result_shape : BodyShape .optionSize templateEnd.body := by
  unfold templateEnd templateBody templateZero templateNonzero templateQuote
  return_shape_cert

theorem joint_call_boolean
    (normal : Joint.Normal fn surface contract) (code : BodyShape .boolean surface.body)
    (ready : FrameReady fn c) (inputs : contract a c entry)
    (returned : surface.result = some .bool)
    (lookup : fullProgram.find? (·.name == surface.name) = some surface)
    (arguments : ArgumentsPath fullLayouts fullProgram surface surface.params args [] []
      s.context.reservations s.loans s entry caller []) :
    ∃ (flag : Bool) (t : Config) (final : Scope),
      Checked lexerS3 a fn.body c .returned [.bool flag] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      ExprPath fullLayouts fullProgram (.call surface.name args) s (.bool flag)
        {s with context := {caller with heap := final.context.heap}} ∧
      SharedStateAgree fn c.frame t.state final.context := by
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returns,shared⟩ := normal a c entry ready inputs
  have body' : BodyPath fullLayouts fullProgram surface.body entry (.returned result) final := by
    simpa only [Joint.bodyFlow,returned] using body
  obtain ⟨flag,rfl⟩ := ResultShape.boolean_constructor code body'
  have valuesEq : values = [.bool flag] := by
    have equation : .ok [.bool flag] = (.ok values : Surface.EvalM (List Value)) := returns
    exact (Except.ok.inj equation).symm
  subst values
  exact ⟨flag,t,final,checked,frame,callers,ExprPath.call lookup arguments body' rfl,shared⟩

def optionValues (answer : Option (BitVec 64)) : List Value :=
  match answer with | none => [.bool false,.bits .w64 0] | some n => [.bool true,.bits .w64 n]

theorem option_return_values (answer : Option (BitVec 64)) :
    Surface.returnValues (.optionSize answer) = .ok (optionValues answer) := by cases answer <;> rfl

theorem joint_call_option
    (normal : Joint.Normal fn surface contract) (code : BodyShape .optionSize surface.body)
    (ready : FrameReady fn c) (inputs : contract a c entry)
    (returned : surface.result = some .optionSize)
    (lookup : fullProgram.find? (·.name == surface.name) = some surface)
    (arguments : ArgumentsPath fullLayouts fullProgram surface surface.params args [] []
      s.context.reservations s.loans s entry caller []) :
    ∃ (answer : Option (BitVec 64)) (t : Config) (final : Scope),
      Checked lexerS3 a fn.body c .returned
        (match answer with | none => [.bool false,.bits .w64 0] | some n => [.bool true,.bits .w64 n]) t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      ExprPath fullLayouts fullProgram (.call surface.name args) s (.optionSize answer)
        {s with context := {caller with heap := final.context.heap}} ∧
      SharedStateAgree fn c.frame t.state final.context := by
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returns,shared⟩ := normal a c entry ready inputs
  have body' : BodyPath fullLayouts fullProgram surface.body entry (.returned result) final := by
    simpa only [Joint.bodyFlow,returned] using body
  obtain ⟨answer,rfl⟩ := ResultShape.option_value code body'
  have valuesEq : values = optionValues answer :=
    (Except.ok.inj ((option_return_values answer).symm.trans returns)).symm
  subst values
  exact ⟨answer,t,final,checked,frame,callers,ExprPath.call lookup arguments body' rfl,shared⟩

#print axioms joint_call_boolean
#print axioms joint_call_option
end S6.ScanLine
