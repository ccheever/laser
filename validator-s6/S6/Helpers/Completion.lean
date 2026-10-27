import S6.Helpers.History

-- @ref LLP 0002.003.001#8-the-s6-pilot — complete tails retain exact readonly metadata while mutable bindings extend the allowed write set.
namespace S6.Pilot.ScopedReplay
open Validator.Showcase.FragmentV1 Surface
variable {loans writes : List String} {ls : List Layout} {p : Surface.Program}

namespace TemplateCompletion

theorem of_replay (run : TemplateReplay (writes := writes) (loans := loans) ls p ss ctx flow final) :
    TemplateCompletion (writes := writes) (loans := loans) ls p ss ctx flow final := fun readonly safe => run.to_path safe

theorem result (value : PureValue (loans := loans) ls p ctx e v) :
    TemplateCompletion (writes := writes) (loans := loans) ls p [.result e] ctx (.returned v) ctx :=
  fun readonly safe => ⟨readonly,safe,BodyPath.result (value readonly)⟩

theorem branch (test : PureValue (loans := loans) ls p ctx e (.bool b))
    (body : TemplateCompletion (writes := writes) (loans := loans) ls p ((if b then yes else no) ++ ss) ctx flow final) :
    TemplateCompletion (writes := writes) (loans := loans) ls p (.branch e yes no :: ss) ctx flow final := by
  intro readonly safe
  obtain ⟨afterReadonly,afterSafe,path⟩ := body readonly safe
  exact ⟨afterReadonly,afterSafe,BodyPath.branch (test readonly) path⟩

theorem bindingGrow (value : PureValue (loans := loans) ls p ctx e v)
    (body : TemplateCompletion (writes := name :: writes) (loans := loans) ls p ss (ctx.set name v) flow final) :
    TemplateCompletion (writes := writes) (loans := loans) ls p (.binding true name ty e :: ss) ctx flow final := by
  intro readonly safe
  have nextSafe : TemplateWritable (writes := name :: writes) (readonly.filter (· != name)) := by
    intro n member present
    rcases List.mem_cons.mp member with equal | old
    · subst n;simpa using present
    · exact safe n old (List.mem_filter.mp present).1
  obtain ⟨afterReadonly,afterSafe,path⟩ := body _ nextSafe
  exact ⟨afterReadonly,(fun n member => afterSafe n (List.mem_cons_of_mem _ member)),BodyPath.binding (value readonly) path⟩

theorem letMutGrow (value : PureValue (loans := loans) ls p ctx e v)
    (body : TemplateCompletion (writes := name :: writes) (loans := loans) ls p ss (ctx.set name v) flow final) :
    TemplateCompletion (writes := writes) (loans := loans) ls p (.letMut name e :: ss) ctx flow final := by
  intro readonly safe
  have nextSafe : TemplateWritable (writes := name :: writes) (readonly.filter (· != name)) := by
    intro n member present
    rcases List.mem_cons.mp member with equal | old
    · subst n;simpa using present
    · exact safe n old (List.mem_filter.mp present).1
  obtain ⟨afterReadonly,afterSafe,path⟩ := body _ nextSafe
  exact ⟨afterReadonly,(fun n member => afterSafe n (List.mem_cons_of_mem _ member)),BodyPath.letMut (value readonly) path⟩

end TemplateCompletion
#print axioms TemplateCompletion.of_replay
#print axioms TemplateCompletion.result
#print axioms TemplateCompletion.branch
#print axioms TemplateCompletion.bindingGrow
#print axioms TemplateCompletion.letMutGrow
end S6.Pilot.ScopedReplay
