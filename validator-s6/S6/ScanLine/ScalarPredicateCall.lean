import S6.ScanLine.ScalarFixture

/-!
[inferred] Inlined scalar uses consume their assumed normal joints at internal
frames and the existing S3 meaning. The caller scope and permissions remain
arbitrary. No normal/trap theorem for a helper is established.
-- @ref LLP 0002.003.001#8-the-s6-pilot — conditional predicate call adapter.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem scalar_assumed_joint (callees : Callees) (k : ScalarPredicate) :
    Joint.Normal k.ir k.surface (Joint.Entry.scalar k.argument) := by
  cases k
  · exact callees.letter_joint.1
  · exact callees.digit_joint.1
  · exact callees.hex_joint.1
  · exact callees.space_joint.1
  · exact callees.word_joint.1

theorem scalar_existing_summary (a : EntryInput) (k : ScalarPredicate) :
    scalarContract a k.ir k.argument k.meaning := by
  cases k
  · exact (helper_summaries a).letter
  · exact (helper_summaries a).digit
  · exact (helper_summaries a).hex
  · exact (helper_summaries a).space
  · exact (helper_summaries a).word

theorem scalar_shape (k : ScalarPredicate) : ResultShape.BodyShape .boolean k.surface.body := by
  cases k
  · exact letter_result_shape
  · exact digit_result_shape
  · exact hex_result_shape
  · exact space_result_shape
  · exact word_result_shape

theorem scalar_body_from_joint (callees : Callees) (a : EntryInput) (k : ScalarPredicate)
    (entry : Scope) (byte : BitVec 8)
    (read : machineRead entry.context entry.loans "c" = .ok (Val.nat .u8 byte.toNat)) :
    ∃ final, BodyPath fullLayouts fullProgram k.surface.body entry
      (.returned (.bool (k.meaning byte.toNat))) final ∧ final.context.heap = entry.context.heap := by
  let c := scalarFixture k entry.context.heap byte
  have ready := scalar_fixture_ready k entry.context.heap byte
  have inputs := scalar_fixture_inputs k entry.context.heap byte
  have contract : Joint.Entry.scalar k.argument a {c with callers := stoppedCallers c.callers} entry :=
    ⟨byte,inputs,read,rfl,rfl⟩
  let post : List Value → Config → Prop := fun values t =>
    values = [.bool (k.meaning byte.toNat)] ∧ Effect k.ir c t (fun _ => False)
  have specification : ∃ values t,
      Checked lexerS3 a k.ir.body {c with callers := stoppedCallers c.callers} .returned values t ∧ post values t := by
    obtain ⟨mode,values,t,count,segment,post,safe,immutable⟩ :=
      scalar_existing_summary a k c byte k.ir (by cases k <;> rfl) c ⟨ready.1,⟨rfl,ready⟩,inputs⟩
    cases mode <;> simp only [Posts.at,returns] at post
    exact ⟨values,t,⟨count,segment,safe,immutable⟩,post.1,post.2.1⟩
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returns,shared,post⟩ :=
    normal_with_spec (scalar_assumed_joint callees k) ready contract specification
  obtain ⟨rfl,effect⟩ := post
  have sourceBody : BodyPath fullLayouts fullProgram k.surface.body entry (.returned result) final := by
    have signature : k.surface.result = some .bool := by cases k <;> rfl
    simpa only [Joint.bodyFlow,signature] using body
  have resultEq := ResultShape.boolean_value (scalar_shape k) sourceBody returns
  subst result
  have mem : final.context.heap.mem = entry.context.heap.mem := by
    rw [←shared.1]
    exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1)
  have init : final.context.heap.initialized = entry.context.heap.initialized := by
    rw [←shared.2.1]
    exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2)
  exact ⟨final,sourceBody,heap_eq (body_heap_private sourceBody) mem init⟩

theorem scalar_predicate_call (callees : Callees) (a : EntryInput) (k : ScalarPredicate)
    (byte : BitVec 8) (s : Scope)
    (arg : ExprPath fullLayouts fullProgram actual s (Val.nat .u8 byte.toNat) s) :
    ExprPath fullLayouts fullProgram (.call k.surface.name [actual]) s (.bool (k.meaning byte.toNat)) s := by
  let entry := calleeScope k.surface s.context [("c",Val.nat .u8 byte.toNat)]
  have read : machineRead entry.context entry.loans "c" = .ok (Val.nat .u8 byte.toNat) := rfl
  obtain ⟨final,body,heap⟩ := scalar_body_from_joint callees a k entry byte read
  exact ExprPath.callScalar (by cases k <;> rfl) (by cases k <;> rfl) arg body heap

#print axioms scalar_predicate_call
end S6.ScanLine
