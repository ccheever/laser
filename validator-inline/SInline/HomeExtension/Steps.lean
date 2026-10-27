import SInline.HomeExtension.Statements
import SInline.HomeExtension.NoAllocation

-- @ref LLP 0002.003#118-s4-the-route — lift a checked path once, including its real rank checks and local loop exits.
namespace SInline.HomeExtension
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Lower.FragmentV1.Simulation
open S4Shape.Callee
open S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

 theorem perform (h : Homes c.frame target holes) (layouts : q.layouts = p.layouts)
    (plain : ¬ FrameTransfer c) (actual : Showcase.FragmentV1.perform p c = .ok (.next t)) :
    Showcase.FragmentV1.perform q (config target holes saved c) = .ok (.next (config target holes saved t)) := by
  cases todo : c.todo with
  | nil => exact False.elim (plain (by simp [FrameTransfer,todo]))
  | cons task rest =>
    cases task with
    | stmt stmt =>
      have executed : performStmt p {c with todo := rest} stmt = .ok (.next t) := by
        simpa only [Showcase.FragmentV1.perform,todo] using actual
      have simple : ¬ FrameTransfer {{c with todo := rest} with todo := .stmt stmt :: rest} := by
        simpa only [Split.restore_todo todo] using plain
      have transported := statement (c := {c with todo := rest}) h layouts simple executed (saved := saved)
      simpa only [Showcase.FragmentV1.perform,config,todo] using transported
    | branch expression yes no =>
      simp only [Showcase.FragmentV1.perform,todo] at actual
      obtain ⟨flag,tested,actual⟩ := bind_ok.mp actual
      cases actual
      simp only [Showcase.FragmentV1.perform,config,todo,
        CodeContext.bool_same (h.reads c.state saved) (h.lengths c.state saved) expression flag tested,
        Bind.bind,Except.bind,Pure.pure,Except.pure]
    | loopBreak ann =>
      simp only [Showcase.FragmentV1.perform,todo] at actual
      obtain ⟨result,checked,after⟩ := bind_ok.mp actual
      cases result with
      | some site => cases after
      | none =>
        have same : {c with todo := rest} = t := Transition.next.inj (Except.ok.inj after)
        rw [←same]
        simp only [Showcase.FragmentV1.perform,config,todo,
          CodeContext.clauses_same (h.reads c.state saved) (h.lengths c.state saved) _ _ checked,
          Bind.bind,Except.bind,Pure.pure,Except.pure]
    | loopHead prep condition ann body previous =>
      simp only [Showcase.FragmentV1.perform,todo] at actual
      obtain ⟨result,checked,after⟩ := bind_ok.mp actual
      cases result with
      | some site => cases after
      | none =>
        have same : {c with todo := .stmt prep :: .loopTest prep condition ann body previous :: rest} = t :=
          Transition.next.inj (Except.ok.inj after)
        rw [←same]
        simp only [Showcase.FragmentV1.perform,config,todo,
          CodeContext.clauses_same (h.reads c.state saved) (h.lengths c.state saved) _ _ checked,
          Bind.bind,Except.bind,Pure.pure,Except.pure]
    | loopNext prep condition ann body rank =>
      simp only [Showcase.FragmentV1.perform,todo,Pure.pure,Except.pure,Except.ok.injEq] at actual
      have same := Transition.next.inj actual
      subst t
      simp only [Showcase.FragmentV1.perform,config,todo,Pure.pure,Except.pure]
    | loopTest prep condition ann body previous =>
      simp only [Showcase.FragmentV1.perform,todo] at actual
      obtain ⟨flag,tested,actual⟩ := bind_ok.mp actual
      have tested' := CodeContext.bool_same (h.reads c.state saved) (h.lengths c.state saved) condition flag tested
      cases flag <;> simp only [Bool.not_true,Bool.not_false,Bool.false_eq_true,ite_true,ite_false] at actual
      · cases actual
        simp only [Showcase.FragmentV1.perform,config,todo,tested',Bind.bind,Except.bind,Bool.not_false,ite_true,Pure.pure,Except.pure]
      · obtain ⟨iteration,checked,actual⟩ := bind_ok.mp actual
        have checked' := CodeContext.clauses_same (h.reads c.state saved) (h.lengths c.state saved) _ _ checked
        cases iteration with
        | some site => cases actual
        | none =>
          obtain ⟨rankChecks,rankChecked,actual⟩ := bind_ok.mp actual
          have rankChecked' := CodeContext.clauses_same (h.reads c.state saved) (h.lengths c.state saved) _ _ rankChecked
          cases rankChecks with
          | some site => cases actual
          | none =>
            obtain ⟨ranks,evaluated,actual⟩ := bind_ok.mp actual
            have evaluated' := CodeContext.ranks_same (h.reads c.state saved) (h.lengths c.state saved)
              h.declarations (⟨ann.rank,ann.site⟩::ann.extraRanks) ranks evaluated
            unfold rankValues at evaluated'
            simp only [Showcase.FragmentV1.perform,config,todo,tested',checked',rankChecked',evaluated',
              Bind.bind,Except.bind,Bool.not_true,Bool.false_eq_true,ite_false]
            repeat' (split at actual <;>
              (try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure]) <;>
              (try contradiction))
            all_goals cases actual
            all_goals simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.false_eq_true,ite_false,Bool.not_true]


 theorem step (h : Homes c.frame target holes) (layouts : q.layouts = p.layouts)
    (plain : ¬ FrameTransfer c) (next : Showcase.FragmentV1.step p c = .next t) :
    Showcase.FragmentV1.step q (config target holes saved c) = .next (config target holes saved t) := by
  have transported := perform h layouts plain (perform_of_next next) (saved := saved)
  simp only [Showcase.FragmentV1.step,transported]

 theorem steps (homes : Homes c.frame target holes) (layouts : q.layouts = p.layouts)
    (path : Steps p n c t) (plain : NoTransferThrough p n c) :
    Steps q n (config target holes saved c) (config target holes saved t) := by
  induction path with
  | refl => exact .refl _
  | @cons c middle count final first tail ih =>
    have noTransfer := plain 0 _ (by omega) (.refl _)
    have frame := (Statements.preserves_frame noTransfer first).1
    have nextHomes : Homes middle.frame target holes := by simpa only [frame] using homes
    exact .cons (step homes layouts noTransfer first) (ih nextHomes (no_transfer_tail first plain))

#print axioms steps
end SInline.HomeExtension
