import S6.ScanLine.LocalEffect
import S6.ScanLine.Prefix
import S6.ScanLine.CallScope

/-!
[inferred] Generic source record writes preserve every other field lookup.
The representation retains the machine's actual move-to-front order.
-- @ref LLP 0002.003.001#8-the-s6-pilot — extensional State updates in actual scopes.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {context : Surface.Context} {s : Scope} {layouts : List Layout} {p : Surface.Program}

theorem record_of_field (read : (do getField (← context.read root) field) = .ok value) :
    ∃ fields, context.read root = .ok (.record fields) := by
  obtain ⟨record,read,fieldRead⟩ := except_bind_ok read
  cases record <;> try {simp only [getField] at fieldRead; cases fieldRead}
  exact ⟨_,read⟩

def fieldContext (context : Surface.Context) (root field : String) (value : Val) : Surface.Context :=
  match context.read root with
  | .ok (.record fields) => context.set root (.record ((field,value)::fields.filter (·.1 != field)))
  | _ => context

def putField (s : Scope) (root field : String) (value : Val) : Scope :=
  {s with context := fieldContext s.context root field value}

theorem field_write (read : (do getField (← context.read root) field) = .ok old) :
    (Target.field root field).write context value = .ok (fieldContext context root field value) := by
  obtain ⟨fields,read⟩ := record_of_field read
  simp only [Target.write,fieldContext,read,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem field_context_other (read : (do getField (← context.read root) field) = .ok old)
    (different : other ≠ root) :
    (fieldContext context root field value).read other = context.read other := by
  obtain ⟨fields,read⟩ := record_of_field read
  simp only [fieldContext,read]
  exact read_set_other _ _ _ _ different

theorem find_filter_other (fields : List (String × Val)) (different : wanted ≠ removed) :
    (fields.filter (·.1 != removed)).find? (·.1 == wanted) = fields.find? (·.1 == wanted) := by
  induction fields with
  | nil => rfl
  | cons pair rest ih =>
    rcases pair with ⟨key,value⟩
    by_cases drop : key = removed
    · subst key
      have skip : removed ≠ wanted := Ne.symm different
      simp only [List.filter,List.find?,show (removed != removed) = false from by simp,
        show (removed == wanted) = false from by simp [skip],ih]
    · by_cases found : key = wanted
      · subst key
        simp only [List.filter,List.find?,show (wanted != removed) = true from by simp [different],
          show (wanted == wanted) = true from by simp]
      · simp only [List.filter,List.find?,show (key != removed) = true from by simp [drop],
          show (key == wanted) = false from by simp [found],ih]

theorem read_set_record (context : Surface.Context) (root : String) (fields : List (String × Val)) :
    (context.set root (.record fields)).read root = .ok (.record fields) := by
  simp [Surface.Context.set,Surface.Context.read,List.find?,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem field_read_same (read : (do getField (← context.read root) field) = .ok old) :
    (do getField (← (fieldContext context root field value).read root) field) = .ok value := by
  obtain ⟨fields,read⟩ := record_of_field read
  simp only [fieldContext,read,read_set_record,Bind.bind,Except.bind,Pure.pure,Except.pure]
  simp [getField,List.find?,Surface.lift,Except.mapError,Option.toExcept]

theorem field_read_other (read : (do getField (← context.read root) field) = .ok old)
    (different : other ≠ field) :
    (do getField (← (fieldContext context root field value).read root) other) =
      (do getField (← context.read root) other) := by
  obtain ⟨fields,read⟩ := record_of_field read
  simp only [fieldContext,read,read_set_record,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have skip : (field == other) = false := by simp [Ne.symm different]
  simp only [getField,List.find?,skip,find_filter_other fields different]

theorem field_effect (read : (do getField (← s.context.read root) field) = .ok old) :
    LocalEffect [root] s (putField s root field value) := by
  obtain ⟨fields,recordRead⟩ := record_of_field read
  refine ⟨?_,?_,?_,rfl,fun _ _ => rfl,?_⟩
  · simp only [putField,fieldContext,recordRead,Surface.Context.set]
  · simp only [putField,fieldContext,recordRead,Surface.Context.set]
  · simp only [putField,fieldContext,recordRead,Surface.Context.set]
  · intro name absent
    exact field_context_other read (by simpa using absent)

namespace Prefix

theorem setField (allowed : (s.readonly.contains root || s.loans.contains root) = false)
    (target : (do getField (← machineRead s.context s.loans root) field) = .ok old)
    (rhs : ExprPath layouts p expr s value s)
    (read : (do getField (← s.context.read root) field) = .ok old)
    (rest : Prefix layouts p ss (putField s root field value) flow final) :
    Prefix layouts p (.set (.field root field) expr::ss) s flow final := by
  intro suffix out done tail
  exact BodyPath.setField allowed target rhs (field_write read) (rest suffix out done tail)

theorem addField (allowed : (s.readonly.contains root || s.loans.contains root) = false)
    (target : (do getField (← machineRead s.context s.loans root) field) = .ok old)
    (read : (do getField (← s.context.read root) field) = .ok old)
    (rhs : ExprPath layouts p expr s amount s) (sum : checkedBinary .add old amount = .ok value)
    (rest : Prefix layouts p ss (putField s root field value) flow final) :
    Prefix layouts p (.addAssign (.field root field) expr::ss) s flow final := by
  intro suffix out done tail
  exact BodyPath.addField allowed target read rhs sum (field_write read) (rest suffix out done tail)

theorem subField (allowed : (s.readonly.contains root || s.loans.contains root) = false)
    (target : (do getField (← machineRead s.context s.loans root) field) = .ok old)
    (read : (do getField (← s.context.read root) field) = .ok old)
    (rhs : ExprPath layouts p expr s amount s) (difference : checkedBinary .sub old amount = .ok value)
    (rest : Prefix layouts p ss (putField s root field value) flow final) :
    Prefix layouts p (.subAssign (.field root field) expr::ss) s flow final := by
  intro suffix out done tail stack
  have clean : ¬(root ∈ s.readonly ∨ root ∈ s.loans) := by simpa using allowed
  have prepared : machineStep layouts p (s.machine (.statements (.subAssign (.field root field) expr::(ss++suffix))) stack) =
      s.machine (.expression expr) (.assignment (.field root field) (some .sub) old (ss++suffix)::stack) := by
    simp [machineStep,Scope.machine,clean,target,prepareAssignment,Target.read,read,Machine.push]
  exact .next prepared (path_trans (rhs (.assignment (.field root field) (some .sub) old (ss++suffix)::stack))
    (.next (by simp [machineStep,Scope.machine,difference,field_write read,putField,Bind.bind,Except.bind])
      (rest suffix out done tail stack)))

end Prefix
end S6.ScanLine
