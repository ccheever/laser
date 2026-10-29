import S6.LexSpans.Schema.Expression

/-!
[inferred] Value continuations preserve the same primitive family through
assignments, loops and nested calls. No branch history is constructed.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic source return-kind preservation.
-/
namespace S6.LexSpans.Schema
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot S6.ScanLine
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 12000000
variable {m : Machine} {context after_ : Surface.Context} {target : Target}
variable {value : Val} {op : Option Op} {f : Option String}

theorem bindings_append (old : BindingsOK values) (plain : ValueOK value) : BindingsOK (values++[(name,value)]) := by
  intro pair member
  rcases List.mem_append.mp member with member | member
  · exact old pair member
  · have same := List.mem_singleton.mp member
    cases same
    exact plain

def assignedValue (op : Option Op) (lhs value : Val) : Surface.EvalM Val :=
  match op with | none => .ok value | some operation => checkedBinary operation lhs value

theorem assignment_ok (contextOK : ContextOK context) (valueOK : ValueOK value) (lhsOK : ValueOK lhs)
    (targetOK : TargetOK target op) (lhsType : LhsOK target op lhs)
    (run : (assignedValue op lhs value >>= target.write context) = .ok after_) :
    ContextOK after_ := by
  obtain ⟨out,result,written⟩ := except_bind_ok run
  have outOK : ValueOK out := by
    cases op with
    | none => cases result; exact valueOK
    | some op => exact binary_ok lhsOK valueOK result
  apply target_write contextOK outOK targetOK _ written
  cases target with
  | «local» name | memory buffer field addr => trivial
  | field name field =>
    intro sized
    rcases targetOK.2 sized with add | sub
    · subst op
      exact binary_size (lhsType rfl sized) (Or.inl rfl) result
    · subst op
      exact binary_size (lhsType rfl sized) (Or.inr rfl) result

theorem memory_target {f : String} (run : (do
    let i ← Surface.lift value.asNat
    let tuple ← Surface.address fullLayouts context b i f true
    if op.isSome then do
      discard (Surface.address fullLayouts context b i f false)
      pure (Target.memory tuple.1 tuple.2.1 tuple.2.2)
    else pure (Target.memory tuple.1 tuple.2.1 tuple.2.2)) = .ok target) : TargetOK target op := by
  obtain ⟨i,_,run⟩ := except_bind_ok run
  obtain ⟨tuple,address,run⟩ := except_bind_ok run
  rcases tuple with ⟨buf,fld,addr⟩
  repeat' first
    | (solve | cases run)
    | (solve | cases run; trivial)
    | (split at run <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure,Prod.mk.injEq,Except.ok.injEq])

theorem read_index (run : (do
    let i ← Surface.lift value.asNat
    if whole then readRecord fullLayouts context b i else readField fullLayouts context b i (f.getD "value")) = .ok out)
    (safe : whole = false) : ValueOK out := by
  obtain ⟨i,_,run⟩ := except_bind_ok run
  simp only [safe,Bool.false_eq_true,↓reduceIte] at run
  exact read_field run

theorem arms_member (code : armsOK arms = true) (member : (pattern,e) ∈ arms) : exprOK e = true := by
  induction arms with
  | nil => cases member
  | cons pair rest ih =>
    simp only [armsOK,Bool.and_eq_true] at code
    rcases List.mem_cons.mp member with same | member
    · cases same; exact code.1
    · exact ih code.2 member

theorem value_step (contextOK : ContextOK m.context) (stack : StackOK m.stack) (plain : ValueOK value) :
    MachineOK (machineStep fullLayouts fullProgram {m with control := .value value}) := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases ks with
  | nil => exact ⟨contextOK,plain,stack⟩
  | cons k ks =>
    obtain ⟨head,tail⟩ := stack_parts stack
    cases k with
    | binding name mutable_ rest => exact ⟨context_set contextOK plain,head,tail⟩
    | placeIndex b f op rhs rest =>
      simp only [machineStep,Id.run,pure]
      split
      · exact failed_ok contextOK tail
      · exact prepare_assignment contextOK tail (memory_target (by assumption)) head.1 head.2
    | assignment target op lhs rest =>
      simp only [machineStep,Id.run,pure]
      split
      · exact failed_ok contextOK tail
      · exact ⟨assignment_ok contextOK plain head.2.1 head.1 head.2.2.1 (by assumption),head.2.2.2,tail⟩
    | discard rest =>
      cases value <;> first | exact next_ok contextOK tail head | exact failed_ok contextOK tail
    | returnValue => exact next_ok contextOK tail plain
    | assertion rest =>
      simp only [machineStep,Id.run,pure]
      split <;> first | exact next_ok contextOK tail head | exact failed_ok contextOK tail
    | branch yes no rest =>
      simp only [machineStep,Id.run,pure]
      split
      · split
        · exact next_ok contextOK tail (body_append head.1 head.2.2)
        · exact next_ok contextOK tail (body_append head.2.1 head.2.2)
      · exact failed_ok contextOK tail
    | whileInvariant e inv remaining rank body rest previous flow =>
      simp only [machineStep,Id.run,pure]
      split
      · exact begin_invariants contextOK tail head.1 head.2.1 head.2.2
      · exact failed_ok contextOK tail
      · exact failed_ok contextOK tail
    | whileTest e inv rank body rest previous =>
      simp only [machineStep,Id.run,pure]
      split
      · exact push_ok contextOK tail head head.2.2.1
      · exact next_ok contextOK tail head.2.2.2.2
      · exact failed_ok contextOK tail
    | whileRank e inv rank body rest previous =>
      simp only [machineStep,Id.run,pure]
      split
      · split
        · exact failed_ok contextOK tail
        · exact ⟨contextOK,head.2.2.2.1,stack_cons head tail⟩
      · exact failed_ok contextOK tail
    | rangeLo name hi body rest => exact push_ok contextOK tail ⟨plain,head.2.1,head.2.2⟩ head.1
    | rangeHi name lo body rest =>
      simp only [machineStep,Id.run,pure]
      split
      · split
        · exact failed_ok contextOK tail
        · exact begin_range contextOK tail rfl (context_old contextOK) head.2.1 head.2.2
      · exact failed_ok contextOK tail
    | unary action => exact accept_ok contextOK tail (fun _ run => apply_unary_ok head plain run)
    | binaryLeft op rhs =>
      simp only [machineStep,Id.run,pure]
      split
      · split
        · split
          · exact next_ok contextOK tail True.intro
          · exact push_ok contextOK tail plain head
        · exact failed_ok contextOK tail
      · exact push_ok contextOK tail plain head
    | binaryRight op lhs =>
      simp only [machineStep,Id.run,pure]
      split
      · apply accept_ok (m := ⟨.value value,context,ks,loans,readonly⟩) contextOK tail
        intro out run
        obtain ⟨flag,_,run⟩ := except_bind_ok run
        cases run
        trivial
      · exact accept_ok contextOK tail (fun _ run => binary_ok head plain run)
    | conditional yes no =>
      simp only [machineStep,Id.run,pure]
      split
      · split
        · exact next_ok contextOK tail head.1
        · exact next_ok contextOK tail head.2
      · exact failed_ok contextOK tail
    | index b field whole => exact accept_ok contextOK tail (fun _ run => read_index run head)
    | matchNat arms =>
      simp only [machineStep,Id.run,pure]
      split
      · exact failed_ok contextOK tail
      · split
        · exact failed_ok contextOK tail
        · exact next_ok contextOK tail (arms_member head (List.mem_of_find?_eq_some (by assumption)))
    | recordField name done_ fields => contradiction
    | argument fn param actual params args bindings copies reservations oldLoans =>
      simp only [machineStep,Id.run,pure]
      split
      · exact ⟨contextOK,True.intro,tail⟩
      · exact begin_arguments contextOK tail head.1 head.2.1 (bindings_append head.2.2 (prepared_value plain (by assumption)))
    | whileBody _ _ _ _ _ _ => exact failed_ok contextOK tail
    | rangeBody _ _ _ _ _ _ _ => exact failed_ok contextOK tail
    | callReturn _ _ _ _ => exact failed_ok contextOK tail

end S6.LexSpans.Schema
