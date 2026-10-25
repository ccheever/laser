import Validator.Lower.FragmentV1.Simulation.Frames.Source

/-!
[inferred] Successful argument preparation exposes the actual reservation
checks and binding/descriptor updates once, for use in frame-shape and alias
proofs. The constructors are source transitions, not execution summaries.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain left-to-right borrow reservations and supplied formals.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

def forwardBindings (bindings : List Binding) (targets sources : List Binding) : List Binding :=
  bindings.map fun binding =>
    match (targets.zip sources).find? (fun pair => pair.1.decl.name == binding.decl.name) with
    | none => binding
    | some (_, source) => {binding with cell := source.cell, root := source.root}

inductive ArgumentTransfer (caller : Frame) (before : Prepared) : Param → CallArg → Prepared → Prop where
  | value (name : Name) (expr : Expr) (value : Value) (state : State)
      (unsupplied : before.supplied.contains name = false)
      (evaluated : Showcase.FragmentV1.eval caller before.state expr = .ok value)
      (written : before.callee.write before.state name value = .ok state) :
      ArgumentTransfer caller before (.value name) (.value expr)
        {before with state, supplied := name :: before.supplied}
  | inout (names actuals : List Name) (targets sources : List Binding) (first : Binding)
      (source : rootBindings caller actuals = .ok sources)
      (target : rootBindings before.callee names = .ok targets)
      (arity : sources.length = targets.length)
      (head : sources.head?.toExcept "empty inout" = .ok first)
      (unreserved : before.reserved.contains (.scalar first.root) = false)
      (unshared : before.shared.contains (.scalar first.root) = false)
      (unsupplied : names.any before.supplied.contains = false)
      (typed : (targets.zip sources).all (fun (d, s) => d.decl.ty == s.decl.ty) = true) :
      ArgumentTransfer caller before (.inout names) (.inout actuals)
        {before with
          callee := {before.callee with bindings := forwardBindings before.callee.bindings targets sources}
          reserved := .scalar first.root :: before.reserved
          supplied := names ++ before.supplied}
  | buffer (spec : BufferParam) (actual : Name) (buffer : Buffer)
      (source : caller.buffer actual = .ok buffer)
      (layout : buffer.layout = spec.layout)
      (writable : spec.writable = true → buffer.writable = true)
      (unreserved : before.reserved.contains (.region buffer.region) = false)
      (unshared : spec.writable = true → before.shared.contains (.region buffer.region) = false)
      (unsupplied : before.callee.buffers.any (·.name == spec.name) = false) :
      ArgumentTransfer caller before (.buffer spec) (.buffer actual)
        {before with
          callee := {before.callee with buffers :=
            before.callee.buffers ++ [{buffer with name := spec.name, writable := spec.writable}]}
          reserved := if spec.writable then .region buffer.region :: before.reserved else before.reserved
          shared := if spec.writable then before.shared else .region buffer.region :: before.shared}

theorem argumentTransfer (caller : Frame) (before after : Prepared) (param : Param) (arg : CallArg)
    (h : prepareArg caller before param arg = .ok after) : ArgumentTransfer caller before param arg after := by
  cases param <;> cases arg <;> simp only [prepareArg] at h
  all_goals try contradiction
  case value.value dst expr =>
    cases read : reads caller expr with
    | error message => simp [read, bind, Except.bind] at h
    | ok roots =>
      simp only [read, bind, Except.bind] at h
      split at h
      · contradiction
      · cases duplicate : before.supplied.contains dst with
        | true =>
          have member : dst ∈ before.supplied := by simpa using duplicate
          simp [member] at h
        | false =>
          simp only [duplicate, Bool.false_eq_true, ite_false] at h
          cases evaluated : Showcase.FragmentV1.eval caller before.state expr with
          | error message => simp [evaluated] at h
          | ok value =>
            simp only [evaluated] at h
            cases written : before.callee.write before.state dst value with
            | error message => simp [written] at h
            | ok state =>
              have same : after = {before with state, supplied := dst :: before.supplied} := by
                simpa [written, pure, Except.pure] using h.symm
              subst after
              exact .value dst expr value state duplicate evaluated written
  case inout.inout dsts names =>
    cases sources : rootBindings caller names with
    | error message => simp [sources, bind, Except.bind] at h
    | ok srcs =>
      simp only [sources, bind, Except.bind] at h
      cases targetEq : rootBindings before.callee dsts with
      | error message => simp [targetEq] at h
      | ok targets =>
        simp only [targetEq] at h
        split at h
        · contradiction
        · rename_i arity
          have arity : srcs.length = targets.length := by simpa using arity
          cases head : srcs.head?.toExcept "empty inout" with
          | error message => simp [head] at h
          | ok first =>
            simp only [head] at h
            split at h
            · contradiction
            · rename_i reserved
              have reserved := Bool.eq_false_iff.mpr reserved
              have noBorrow := Bool.or_eq_false_iff.mp reserved
              split at h
              · contradiction
              · rename_i supplied
                have supplied := Bool.eq_false_iff.mpr supplied
                split at h
                · contradiction
                · rename_i typed
                  have typed : (targets.zip srcs).all (fun (d, s) => d.decl.ty == s.decl.ty) = true := by
                    simpa using typed
                  cases h
                  exact .inout dsts names targets srcs first sources targetEq arity head
                    noBorrow.1 noBorrow.2 supplied typed
  case buffer.buffer spec name =>
    cases source : caller.buffer name with
    | error message => simp [source, bind, Except.bind] at h
    | ok buffer =>
      simp only [source, bind, Except.bind] at h
      split at h
      · contradiction
      · rename_i mode
        have mode := Bool.or_eq_false_iff.mp (Bool.eq_false_iff.mpr mode)
        have layout : buffer.layout = spec.layout := by simpa using mode.1
        have writable : spec.writable = true → buffer.writable = true := by
          intro writable
          simpa [writable] using mode.2
        split at h
        · contradiction
        · rename_i reservation
          have reservation := Bool.or_eq_false_iff.mp (Bool.eq_false_iff.mpr reservation)
          have shared : spec.writable = true → before.shared.contains (.region buffer.region) = false := by
            intro writable
            simpa [writable] using reservation.2
          split at h
          · contradiction
          · rename_i supplied
            have supplied := Bool.eq_false_iff.mpr supplied
            cases h
            exact .buffer spec name buffer source layout writable reservation.1 shared supplied

#print axioms argumentTransfer

end Validator.Lower.FragmentV1.Simulation.Frames
