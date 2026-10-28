import S6.LexSpans.Schema.Observe
import S6.LexSpans.SourceInit

/-!
[inferred] The source's freshly constructed State and every typed root field
write satisfy the supplementary schema invariant. This is proved at the actual
literal/write scopes and adds no clause to the frozen joint entry.
-- @ref LLP 0002.003.001#8-the-s6-pilot — inhabit the schema at real root execution points.
-/
namespace S6.LexSpans.Schema
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem field_write_type (named : field ∈ stateNames) : FieldType field (stateWriteValue field n) := by
  simp only [stateNames,List.mem_cons,List.not_mem_nil,or_false] at named
  rcases named with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals simp [FieldType,sizeNames,stateWriteValue,SizeValue,Val.nat,IntTy.width]

theorem state_fields_value : ValueOK (.record (stateFields state)) := by
  intro pair member
  simp only [stateFields,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals refine ⟨by simp [stateNames],?_,?_⟩
  all_goals simp [FieldType,sizeNames,SizeValue,Val.nat,IntTy.width,DeepOK]

theorem initial_state_ok (params : Parameters a entry) : StateOK (initializedScope a entry) := by
  refine ⟨stateFields freshState,?_,state_fields_value⟩
  have initial : machineRead (literalScope entry).context (literalScope entry).loans "s" =
      .ok (.record (stateFields freshState)) := by
    simp only [literalScope,ScanLine.bind,machineRead,params.locals "s" (by decide),
      Bool.false_eq_true,↓reduceIte,Joint.FieldEntry.read_set_record]
  have next : machineRead (countScope entry).context (countScope entry).loans "s" =
      .ok (.record (stateFields freshState)) := (read_bind_other (by decide : "s" ≠ "count")).trans initial
  exact (read_bind_other (by decide : "s" ≠ "consumed")).trans next

theorem state_put_ok (good : StateOK scope) (state : Joint.FieldEntry.state scope current)
    (named : field ∈ stateNames) : StateOK (putField scope "s" field (stateWriteValue field n)) := by
  obtain ⟨actual,actualRead,actualOK⟩ := good
  obtain ⟨other,otherRead,agree⟩ := state
  have records := Except.ok.inj (actualRead.symm.trans otherRead)
  cases records
  have plainRead := fields_read (fields_of_lookup (context_read_of_machine_read actualRead) agree)
    field (stateWriteValue field (stateComponent current field)) (by
      simp only [stateNames,List.mem_cons,List.not_mem_nil,or_false] at named
      rcases named with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [stateFields,stateWriteValue,stateComponent])
  refine ⟨updatedFields actual field (stateWriteValue field n),?_,?_⟩
  · simp only [putField,fieldContext,context_read_of_machine_read actualRead,
      machineRead,read_loans_free actualRead,Bool.false_eq_true,↓reduceIte,read_set_record,updatedFields]
  · intro pair member
    rcases List.mem_cons.mp member with rfl | old
    · exact ⟨named,field_write_type named,by
        simp only [stateWriteValue]
        split <;> simp [DeepOK,Val.nat]⟩
    · exact actualOK pair (List.mem_filter.mp old).1

end S6.LexSpans.Schema
