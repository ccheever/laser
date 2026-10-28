import S6.LexSpans.Schema.Primitive

/-!
[inferred] Source local/context operations preserve the State record schema.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic callee-scope kind bookkeeping.
-/
namespace S6.LexSpans.Schema
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {context after_ : Surface.Context} {s : Scope} {target : Target}

theorem context_set (old : ContextOK context) (value : ValueOK v) : ContextOK (context.set name v) := by
  intro pair member
  simp only [Surface.Context.set,List.mem_cons] at member
  rcases member with rfl | other
  · exact value
  · exact old pair (List.mem_filter.mp other).1

theorem context_read (plain : ContextOK context) (read : context.read name = .ok value) : ValueOK value := by
  cases found : context.locals.find? (·.1 == name) with
  | none =>
    cases buffer : context.buffers.find? (·.name == name) with
    | none => simp [Surface.Context.read,found,buffer,Option.toExcept,lift,Except.mapError,Bind.bind,Except.bind] at read
    | some descriptor =>
      simp only [Surface.Context.read,found,buffer,Option.toExcept,lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure] at read
      split at read <;> cases read
      simp only [ValueOK,Val.nat]
  | some pair =>
    have known := plain pair (List.mem_of_find?_eq_some found)
    rcases pair with ⟨key,v⟩
    cases v <;> simp only [Surface.Context.read,found,Bind.bind,Except.bind,Pure.pure,Except.pure] at read
    all_goals first
      | (cases read; exact known)
      | (split at read <;> cases read; simp only [ValueOK,Val.nat])

theorem machine_read (plain : ContextOK context) (read : machineRead context loans name = .ok value) : ValueOK value :=
  context_read plain (context_read_of_machine_read read)


theorem context_restore (plain : ContextOK context) (oldOK : OptionOK old) : ContextOK (restoreLocal context name old) := by
  cases old with
  | none =>
    intro pair member
    exact plain pair (List.mem_filter.mp member).1
  | some value => exact context_set plain oldOK

theorem context_old (plain : ContextOK context) : OptionOK ((context.locals.find? (·.1 == name)).map Prod.snd) := by
  cases found : context.locals.find? (·.1 == name) with
  | none => trivial
  | some pair => exact plain pair (List.mem_of_find?_eq_some found)

theorem context_call (bindings : BindingsOK values) : ContextOK (callEntry caller values) := bindings

theorem copy_fold {copies : List (String × String)} (calleeOK : ContextOK callee) (old : ContextOK caller)
    (run : copies.foldlM (fun c (param,root) => do pure (c.set root (← callee.read param))) caller = .ok after_) :
    ContextOK after_ := by
  induction copies generalizing caller with
  | nil => cases run; exact old
  | cons pair rest ih =>
    rcases pair with ⟨param,root⟩
    cases read : callee.read param with
    | error error => simp [List.foldlM,read,Bind.bind,Except.bind] at run
    | ok value =>
      have plain := context_read calleeOK read
      simp only [List.foldlM,read,Bind.bind,Except.bind,Pure.pure,Except.pure] at run
      exact ih (context_set old plain) run

theorem copy_out (callerOK : ContextOK caller) (calleeOK : ContextOK callee)
    (run : copyOut caller callee copies = .ok after_) : ContextOK after_ :=
  copy_fold (caller := callExit caller callee) calleeOK callerOK run

theorem target_write (contextOK : ContextOK context) (plain : ValueOK value) (targetOK : TargetOK target op) (writeOK : WriteOK target value)
    (written : target.write context value = .ok after_) : ContextOK after_ := by
  cases target with
  | «local» name => cases written; exact context_set contextOK plain
  | field name field =>
    simp only [Target.write] at written
    cases read : context.read name with
    | error error => simp [read,Bind.bind,Except.bind] at written
    | ok record =>
      have known := context_read contextOK read
      cases record with
      | record fields =>
        simp only [read,Bind.bind,Except.bind,Pure.pure,Except.pure] at written
        cases written
        apply context_set contextOK
        intro pair member
        rcases List.mem_cons.mp member with rfl | old
        · exact ⟨targetOK.1,writeOK,deep_iff_value.mpr plain⟩
        · exact known pair (List.mem_filter.mp old).1
      | _ => simp only [read,Bind.bind,Except.bind,Pure.pure,Except.pure] at written; cases written

  | memory buffer field address =>
    cases value <;> simp only [Target.write] at written <;> try cases written
    all_goals split at written <;> cases written
    all_goals exact contextOK

theorem prepared_value (plain : ValueOK value)
    (prepared : prepareArgument context loans readonly param arg value = .ok (pv,root,borrowed,localLoans)) : ValueOK pv := by
  cases value <;> simp only [prepareArgument] at prepared
  all_goals repeat' first
    | (solve | cases prepared)
    | (solve | cases prepared; exact plain)
    | (solve | cases prepared; simp only [ValueOK,Val.nat])
    | (split at prepared <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])

end S6.LexSpans.Schema
