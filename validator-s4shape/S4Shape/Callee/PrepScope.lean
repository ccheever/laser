import S4Shape.Callee.Sync
import Validator.Lower.FragmentV1.Simulation.Frames.Owners
import Validator.Lower.FragmentV1.Simulation.Statements.Source

/-!
[inferred] A returned activation cannot be recreated: at least one directly
owned old cell lies below the allocation counter, whereas a new activation's
direct owners are fresh. This structural fact supplies a scope-local call cut.
-- @ref LLP 0002.003#118-s4-the-route — stop callee substitution before the enclosing frozen return, without ordinary-step replay premises.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

theorem CallSetup.step (setup : CallSetup p fn caller base) :
    step p caller = .next {base with todo := [.stmt fn.body]} := by
  have first := step_call p {caller with todo := setup.rest} _
    setup.destinations setup.name setup.arguments setup.site setup.prepared
  have restored : {caller with todo := (.stmt
      (.call setup.destinations setup.name setup.arguments setup.site) :: setup.rest)} = caller := by
    have todo := setup.todo
    cases caller
    simp_all
  exact restored ▸ first

theorem step_nextCell_mono (next : step p c = .next d) : c.state.nextCell ≤ d.state.nextCell := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c d transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,fn,_,counter,_⟩ := Frames.prepareCall_preserves p _ d dst name args prepared
      simp only at counter
      omega
    | returned es values rest todo evaluated returned =>
      have same := (Frames.returnValues_preserves _ d values returned).2.2.2
      exact Nat.le_of_eq same.symm
    | implicit todo void returned =>
      exact Nat.le_of_eq (Frames.returnValues_preserves c d [] returned).2.2.2.symm
  · exact Nat.le_of_eq (Statements.preserves_frame transfer next).2.2.symm

theorem steps_nextCell_mono (path : Steps p n c d) : c.state.nextCell ≤ d.state.nextCell := by
  induction path with
  | refl => exact Nat.le_refl _
  | cons first _ ih => exact Nat.le_trans (step_nextCell_mono first) ih

def FrameAbsent (old : Frame) (c : Config) : Prop :=
  c.frame ≠ old ∧ ∀ caller ∈ c.callers, caller.frame ≠ old

/-- One directly owned cell suffices; no whole-frame allocation normalization
or numerical equality of private cell indices is required. -/
def OldActivation (p : Program) (old : Frame) (limit : Nat) : Prop :=
  ∃ fn, p.function old.function = .ok fn ∧
    ∃ b ∈ old.bindings, Frames.owns fn b = true ∧ b.cell < limit

theorem OldActivation.not_prepared (old : OldActivation p frame limit)
    (bound : limit ≤ c.state.nextCell)
    (prepared : prepareCall p c dst name args = .ok d) : d.frame ≠ frame := by
  intro same
  obtain ⟨known,knownLookup,b,member,owned,small⟩ := old
  obtain ⟨fn,allocated,state,result,lookup,allocation,arguments,final⟩ :=
    Frames.prepareCall_effect p c d dst name args prepared
  have function : d.frame.function = fn.name := by
    rw [final]
    exact (Frames.prepareArgs_preserves c.frame _ result fn.params args arguments).2.2.2.2.1.trans
      (Frames.allocateFrame_effect fn c.state allocated state allocation).1
  have named := (Frames.function_lookup p name fn lookup).2
  have request : name = frame.function := by
    exact named.symm.trans (function.symm.trans (congrArg Frame.function same))
  have fnEq : fn = known := Except.ok.inj ((request ▸ lookup).symm.trans knownLookup)
  subst fn
  have memberPrepared : b ∈ result.callee.bindings.filter (Frames.owns known) := by
    have bindings := congrArg Frame.bindings same
    rw [final] at bindings
    have membership : b ∈ result.callee.bindings := by
      change result.callee.bindings = frame.bindings at bindings
      rw [bindings]
      exact member
    exact List.mem_filter.mpr ⟨membership,owned⟩
  rw [Frames.prepareArgs_owners known c.frame _ result known.params args (fun _ h => h) arguments]
    at memberPrepared
  have allocatedMember := (List.mem_filter.mp memberPrepared).1
  have lower := (Frames.allocateFrame_cell_bounds known c.state state allocated allocation b allocatedMember).1
  omega

theorem frameAbsent_next (old : OldActivation p frame limit)
    (bound : limit ≤ c.state.nextCell) (absent : FrameAbsent frame c)
    (next : step p c = .next d) : FrameAbsent frame d := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c d transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,fn,_,counter,function,results,todoD,callers⟩ :=
        Frames.prepareCall_preserves p _ d dst name args prepared
      refine ⟨old.not_prepared (c := {c with todo := rest}) bound prepared,?_⟩
      intro caller member
      rw [callers] at member
      rcases List.mem_cons.mp member with rfl | member
      · exact absent.1
      · exact absent.2 caller member
    | returned es values rest todo evaluated returned =>
      obtain ⟨caller,older,scope,_,_,_,frameEq,_,callers⟩ := Frames.returnValues_next _ d values returned
      refine ⟨?_,?_⟩
      · rw [frameEq]
        exact absent.2 caller (by rw [scope]; simp)
      · intro olderCaller member
        apply absent.2 olderCaller
        rw [scope]
        rw [callers] at member
        exact List.mem_cons_of_mem _ member
    | implicit todo void returned =>
      obtain ⟨caller,older,scope,_,_,_,frameEq,_,callers⟩ := Frames.returnValues_next c d [] returned
      refine ⟨?_,?_⟩
      · rw [frameEq]
        exact absent.2 caller (by rw [scope]; simp)
      · intro olderCaller member
        apply absent.2 olderCaller
        rw [scope]
        rw [callers] at member
        exact List.mem_cons_of_mem _ member
  · obtain ⟨sameFrame,sameCallers,_⟩ := Statements.preserves_frame transfer next
    simpa only [FrameAbsent,sameFrame,sameCallers] using absent

theorem frameAbsent_steps (old : OldActivation p frame limit)
    (bound : limit ≤ c.state.nextCell) (absent : FrameAbsent frame c)
    (path : Steps p n c d) : FrameAbsent frame d := by
  induction path with
  | refl => exact absent
  | cons first rest ih =>
    exact ih (Nat.le_trans bound (step_nextCell_mono first)) (frameAbsent_next old bound absent first)

#print axioms OldActivation.not_prepared
#print axioms frameAbsent_steps
end S4Shape.Callee
