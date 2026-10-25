import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.Metadata

/-!
[inferred] Track the caller/path keys added to the symbolic call manifest.
This connects a saved structural path to one emitted return label.
-- @ref LLP 0002.003#34-producers — establish call-manifest provenance from actual builder effects.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate Metadata
set_option backward.isDefEq.respectTransparency false

def callKey (site : SymbolicCall) : Name × List Nat := (site.caller, site.path)

def CallTrace (action : Build α) (added : List (Name × List Nat)) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) →
    output.calls.map callKey = added ++ input.calls.map callKey

theorem trace_noCalls {action : Build α} (h : Metadata.NoCalls action) : CallTrace action [] := by
  intro input value output run
  rw [h input value output run]
  rfl

theorem trace_bind {action : Build α} {next : α → Build β} {first last : List (Name × List Nat)}
    (ha : CallTrace action first) (hb : ∀ value, CallTrace (next value) last) :
    CallTrace (action >>= next) (last ++ first) := by
  intro input result output run
  obtain ⟨value, middle, initial, final⟩ := run_bind_ok run
  rw [hb value middle result output final, ha input value middle initial, List.append_assoc]

theorem trace_skip_left {action : Build α} {next : α → Build β} {added : List (Name × List Nat)}
    (ha : Metadata.NoCalls action) (hb : ∀ value, CallTrace (next value) added) : CallTrace (action >>= next) added := by
  simpa only [List.append_nil] using trace_bind (trace_noCalls ha) hb

theorem trace_skip_right {action : Build α} {next : α → Build β} {added : List (Name × List Nat)}
    (ha : CallTrace action added) (hb : ∀ value, Metadata.NoCalls (next value)) : CallTrace (action >>= next) added := by
  simpa only [List.nil_append] using trace_bind ha (fun value => trace_noCalls (hb value))

theorem trace_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (added : List (Name × List Nat)) (hy : CallTrace yes added) (hn : CallTrace no added) :
    CallTrace (if condition then yes else no) added := by
  split <;> assumption

theorem call_metadata (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg)
    (input output : BuildState)
    (run : (Certificate.call ctx path continuation destinations name args).run input = .ok ((), output)) :
    ∃ label, output.calls = ⟨ctx.fn.name, name, path, label, continuation⟩ :: input.calls := by
  unfold Certificate.call at run
  obtain ⟨fn, _, h1⟩ := run_lift_ok _ _ _ _ run
  obtain ⟨callee, _, h2⟩ := run_lift_ok _ _ _ _ h1
  cases arity : (fn.params.length != args.length || destinations.length != callee.results.length) with
  | true => simp only [arity, ite_true] at h2; cases h2
  | false =>
    simp only [arity, Bool.false_eq_true, ite_false] at h2
    obtain ⟨_, s3, spilled, h3⟩ := run_bind_ok h2
    obtain ⟨_, s4, arguments, h4⟩ := run_bind_ok h3
    obtain ⟨_, s5, branch, h5⟩ := run_bind_ok h4
    obtain ⟨label, s6, fresh, h6⟩ := run_bind_ok h5
    obtain ⟨_, s7, marked, h7⟩ := run_bind_ok h6
    obtain ⟨_, s8, recorded, h8⟩ := run_bind_ok h7
    obtain ⟨_, s9, reloaded, copies⟩ := run_bind_ok h8
    have argsPreserved : Metadata.NoCalls (forIn (fn.params.zip args) PUnit.unit fun (pair : Param × CallArg) _ => do
        prepareArgument ctx callee pair.1 pair.2
        pure (ForInStep.yield PUnit.unit)) := by
      apply calls_forIn
      intro pair _
      exact calls_bind _ _ (calls_prepareArgument _ _ _ _) (fun _ => calls_pure _)
    have copiesPreserved : Metadata.NoCalls (do
        for (dst, offset) in destinations.zip callee.results do
          slot true 0 callee offset
          writeHome ctx.frame (← contextHome ctx dst) 0) := by
      refine calls_bind _ _ ?_ (fun _ => calls_pure _)
      apply calls_forIn
      intro pair _
      refine calls_bind _ _ (calls_slot _ _ _ _) (fun _ => ?_)
      refine calls_bind _ _ (calls_lift _) (fun _ => ?_)
      exact calls_bind _ _ (calls_writeHome _ _ _) (fun _ => calls_pure _)
    have calls3 := calls_spill ctx.frame false input _ s3 spilled
    have calls4 := argsPreserved s3 _ s4 arguments
    have calls5 := calls_emit (.branch true (functionLabel name)) s4 _ s5 branch
    have calls6 := calls_freshLabel s5 label s6 fresh
    have calls7 := calls_emit (.label label) s6 _ s7 marked
    have calls8 : s8.calls = ⟨ctx.fn.name, name, path, label, continuation⟩ :: s7.calls :=
      (congrArg (fun pair : Unit × BuildState => pair.2.calls) (Except.ok.inj recorded)).symm
    have calls9 := calls_spill ctx.frame true s8 _ s9 reloaded
    have callsOut := copiesPreserved s9 () output copies
    exact ⟨label, callsOut.trans (calls9.trans (calls8.trans
      (congrArg (List.cons _) (calls7.trans (calls6.trans (calls5.trans (calls4.trans calls3)))))))⟩

theorem trace_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg) :
    CallTrace (Certificate.call ctx path continuation destinations name args) [(ctx.fn.name, path)] := by
  intro input value output run
  cases value
  obtain ⟨label, same⟩ := call_metadata ctx path continuation destinations name args input output run
  simp only [same, List.map_cons, callKey, List.singleton_append]

end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
