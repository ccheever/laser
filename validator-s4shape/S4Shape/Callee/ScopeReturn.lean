import S4Shape.Callee.FrozenPrefixes
import Validator.Showcase.LexerCore.RootInit.Entry

-- @ref LLP 0002.003#118-s4-the-route — scope-local returns stop replay; executing one strictly lowers the caller depth.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic (bind_ok)

theorem return_next_lowers_callers
    (pending : c.todo = .stmt (.ret es) :: rest) (next : step p c = .next t) :
    t.callers.length+1 = c.callers.length := by
  have performed : perform p c = .ok (.next t) := by
    cases hp : perform p c with
    | error message => simp only [step,hp] at next; cases next
    | ok transition =>
      have same : transition = .next t := by simpa only [step,hp] using next
      exact congrArg Except.ok same
  simp only [perform,performStmt,pending] at performed
  obtain ⟨values,evaluated,returned⟩ := bind_ok.mp performed
  obtain ⟨caller,older,scope,_,_,_,_,_,callers⟩ :=
    Lower.FragmentV1.Simulation.Frames.returnValues_next _ _ values returned
  change c.callers = caller :: older at scope
  rw [scope,callers,List.length_cons]

theorem pending_return_halted (pending : ∃ es rest, c.todo = .stmt (.ret es) :: rest)
    (callers : c.callers = []) : Halted p c := by
  cases next : step p c with
  | halt outcome final => exact ⟨outcome,final,next⟩
  | next t =>
    obtain ⟨es,rest,pending⟩ := pending
    have sizes := return_next_lowers_callers pending next
    rw [callers,List.length_nil] at sizes
    omega

theorem frozen_prefix_bound_without_callers (run : FrozenRun fn a entry footprint mutable)
    (callers : entry.callers = [])
    (reached : Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} c)
    (next : step lexerS3 c = .next t) : count < run.count := by
  have stopped : Halted lexerS3 run.exit := by
    apply pending_return_halted
    · cases run.segment with
      | returned path pending scope evaluated => exact ⟨_,_,pending⟩
    · exact run.effect.2.1.trans callers
  obtain ⟨outcome,final,halt⟩ := stopped
  have bound := prefix_bound_of_halt run.segment.path halt (reached.trans (.single next))
  omega

def LocalPrefixBound (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) : Prop :=
  ∀ (run : FrozenRun fn i.af i.frozen (writes i.af i.frozen) mutable) count n c t final,
    Steps lexerS3 count {i.frozen with todo := .stmt fn.body :: i.frozen.todo} c →
    c.frame = i.frozen.frame → c.callers = i.frozen.callers →
    ¬ CallHead c → step lexerS3 c = .next t → Steps lexerS3 n t final → LocalStop i final →
    count < run.count

theorem localPrefixBound_without_callers (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) (callers : i.frozen.callers = []) : LocalPrefixBound writes mutable i := by
  intro run count n c t final reached _ _ _ next _ _
  exact frozen_prefix_bound_without_callers run callers reached next

theorem root_localPrefixBound
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre) :
    LocalPrefixBound (fun a _ => rootWrites a) [] i := by
  apply localPrefixBound_without_callers
  obtain ⟨_,m,contract,entry⟩ := i.pre
  rw [RootSplit.Init.entry_config entry]
  rfl

#print axioms return_next_lowers_callers
#print axioms root_localPrefixBound
end S4Shape.Callee
