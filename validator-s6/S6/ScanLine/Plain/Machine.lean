import S6.ScanLine.Plain.ValueStep

/-!
[inferred] The unsigned primitive family is preserved by every finite actual
source path in the statically closed endpoint syntax. This is a kind theorem,
not a helper normal/trap theorem or a source-completion premise.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic local numeric return adapter.
-/
namespace S6.ScanLine.Plain
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 12000000
variable {m : Machine}

theorem flow_step (contextOK : ContextOK m.context) (stack : StackOK m.stack) (plain : FlowOK flow) :
    MachineOK (machineStep fullLayouts fullProgram {m with control := .flow flow}) := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases ks with
  | nil => exact ⟨contextOK,plain,stack⟩
  | cons k ks =>
    obtain ⟨head,tail⟩ := stack_parts stack
    cases k <;> try exact failed_ok contextOK tail
    case whileBody e inv rank body rest previous =>
      cases flow with
      | normal | continueLoop | breakLoop => exact begin_invariants contextOK tail head head.2.1 plain
      | returned value => exact next_ok contextOK tail plain
    case rangeBody name kind cursor limit old body rest =>
      cases flow with
      | normal | continueLoop => exact begin_range contextOK tail head.1 head.2.1 head.2.2.1 head.2.2.2
      | breakLoop => exact ⟨context_restore contextOK head.2.1,head.2.2.2,tail⟩
      | returned value => exact ⟨context_restore contextOK head.2.1,plain,tail⟩
    case callReturn caller copies oldLoans oldReadonly =>
      simp only [machineStep,Id.run,pure]
      split
      · exact failed_ok contextOK tail
      · have nextContext := copy_out head contextOK (by assumption)
        cases flow with
        | normal => exact ⟨nextContext,True.intro,tail⟩
        | returned value => exact ⟨nextContext,plain,tail⟩
        | _ => exact ⟨nextContext,True.intro,tail⟩

theorem failed_step (contextOK : ContextOK m.context) (stack : StackOK m.stack) :
    MachineOK (machineStep fullLayouts fullProgram {m with control := .failed error}) := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases ks with
  | nil => exact ⟨contextOK,True.intro,stack⟩
  | cons k ks =>
    obtain ⟨head,tail⟩ := stack_parts stack
    cases k <;> try exact ⟨contextOK,True.intro,tail⟩
    case rangeBody name kind cursor limit old body rest =>
      exact ⟨context_restore contextOK head.2.1,True.intro,tail⟩
    case callReturn caller copies oldLoans oldReadonly =>
      simp only [machineStep,Id.run,pure]
      split
      · exact ⟨copy_out head contextOK (by assumption),True.intro,tail⟩
      · exact failed_ok contextOK tail

theorem machine_step (safe : MachineOK m) : MachineOK (machineStep fullLayouts fullProgram m) := by
  obtain ⟨contextOK,controlOK,stack⟩ := safe
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases control with
  | statements ss => exact statement_step contextOK stack controlOK
  | expression e => exact expression_step contextOK stack controlOK
  | value v => exact value_step contextOK stack controlOK
  | flow flow => exact flow_step contextOK stack controlOK
  | failed error => exact failed_step contextOK stack

theorem machine_path (path : MachineSteps fullLayouts fullProgram initial final) (safe : MachineOK initial) : MachineOK final := by
  induction path with
  | refl => exact safe
  | next step rest ih => exact ih (step ▸ machine_step safe)

theorem body_path (context : ContextOK s.context) (code : bodyOK ss = true)
    (path : BodyPath fullLayouts fullProgram ss s (.returned result) t) : ValueOK result :=
  (machine_path (path []) ⟨context,code,stack_nil⟩).2.1

theorem numeric_value (context : ContextOK s.context) (code : bodyOK ss = true)
    (path : BodyPath fullLayouts fullProgram ss s (.returned result) t)
    (kindOK : unsignedKind kind = true)
    (values : Surface.returnValues result = .ok [.bits kind.width (BitVec.ofNat kind.width.bits n)]) :
    result = Val.nat kind n := by
  have shape := body_path context code path
  cases result with
  | scalar actual raw =>
    cases raw with
    | bits width bits =>
      obtain ⟨actualOK,widthEq⟩ := shape
      subst width
      cases actual <;> cases kind <;> simp only [unsignedKind] at actualOK kindOK
      all_goals try contradiction
      all_goals simp only [Surface.returnValues,scalarValue,Bind.bind,Except.bind,Pure.pure,Except.pure,
        Except.ok.injEq,List.cons.injEq,and_true] at values
      all_goals cases values <;> rfl
    | _ => contradiction
  | optionSize answer =>
    cases answer <;> simp only [Surface.returnValues,Except.ok.injEq,List.cons.injEq] at values
    all_goals cases values.1
  | bool _ | unit | option32 _ | buffer _ =>
    simp only [Surface.returnValues,scalarValue,Bind.bind,Except.bind,Pure.pure,Except.pure] at values
    all_goals cases values
  | record _ => contradiction

#print axioms machine_path
#print axioms numeric_value
end S6.ScanLine.Plain
