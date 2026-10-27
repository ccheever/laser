import S6.Completion
import S6.IdentIR
import S6.SurfaceIdentExact

-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 identifier completion and common heap refinement.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem ident_joint (a : EntryInput) (c : Config) (start limit : Nat)
    (ready : FrameReady LaserFragment.fn_945 c) (source : Source a c)
    (hstart : start ≤ limit) (hlimit : limit ≤ a.n)
    (inputs : Inputs c [("start@811",u64 start),("limit@824",u64 limit)]) :
    ∃ result final, Checked lexerS3 a LaserFragment.fn_945.body c .returned [u64 result] final ∧
      final.frame = c.frame ∧ AllocReadEffect ["start@811","limit@824"] c.frame c.state final.state ∧
      start ≤ result ∧ result ≤ limit ∧ identAdmit a c.state.mem result limit = false ∧
      Surface.Prefix (fun i => identAdmit a c.state.mem i limit) start result := by
  have live : Live c := by
    refine ⟨fun b hb => (ready.2.2.2.2.1 b hb).1,ready.2.2.2.2.2.2.2.2.1,?_,?_⟩
    · rw [ready.1]; decide
    · intro caller hc
      have bound := ready.2.2.2.2.2.2.2.2.2 caller hc
      exact Nat.lt_trans (by decide) bound
  let initBase := {c with todo := .stmt (.seq identLoopCode identAfterCode) :: c.todo}
  obtain ⟨middle,hinit,hframe,heffect,hagree,_⟩ := ident_exec_sound initBase ready.2.2.1 ready.2.2.2.1 source live
    (agrees_of_inputs inputs) (ident_init_exec a c.state.mem start limit)
  have middleFacts : IdentFrame a start limit middle start := by
    refine ⟨source_of_alloc source hframe heffect,by simpa only [hframe] using ready.2.2.1,
      by simpa only [CellDistinct,hframe] using ready.2.2.2.1,
      live.of_alloc hframe (checked_callers (c := initBase) hinit) heffect,?_⟩
    intro pair hp
    simp only [identEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with rfl | rfl | rfl
    · exact hagree _ _ rfl
    · exact hagree _ _ rfl
    · exact hagree _ _ rfl
  let loopBase := {middle with todo := .stmt identAfterCode :: c.todo}
  obtain ⟨last,result,hloop,hframe',heffect',lastFacts,hlo,hhi,stop,history⟩ :=
    IR.pilot_loop loopBase middleFacts hstart hlimit
  let final := {last with todo := .stmt identAfterCode :: c.todo}
  have hreturn : Checked lexerS3 a identAfterCode {last with todo := c.todo} .returned [u64 result] final := by
    change Checked lexerS3 a (.ret [.local "i@857"]) {last with todo := c.todo}
      .returned [u64 result] {last with todo := .stmt (.ret [.local "i@857"]) :: c.todo}
    apply checked_return
    simp only [Validator.Showcase.FragmentV1.evalList,Validator.Showcase.FragmentV1.eval,ident_input_cursor lastFacts.inputs,Bind.bind,Except.bind]
    rfl
  have hbody : Checked lexerS3 a LaserFragment.fn_945.body c .returned [u64 result] final := by
    rw [ident_code]
    exact checked_seq hinit (checked_seq hloop hreturn)
  have hfinalFrame : final.frame = c.frame := hframe'.trans hframe
  have hfinalEffect : AllocReadEffect ["start@811","limit@824"] c.frame c.state final.state :=
    heffect.trans (by simpa only [loopBase,initBase,hframe] using heffect')
  refine ⟨result,final,hbody,hfinalFrame,hfinalEffect,hlo,hhi,?_,?_⟩
  · simpa only [loopBase,heffect.memory] using stop
  · simpa only [loopBase,heffect.memory] using history

/-- Completion transfers to the source. Preconditions are the existing helper
entry contract, not a source run or a source-completion hypothesis. Temporaries
and read traces are private; every byte and initialized bit is compared. -/
theorem ident_end_refines_surface (a : EntryInput) (c : Config) (start limit fuel : Nat)
    (ready : FrameReady LaserFragment.fn_945 c) (source : Source a c)
    (hstart : start ≤ limit) (hlimit : limit ≤ a.n)
    (inputs : Inputs c [("start@811",u64 start),("limit@824",u64 limit)])
    (callers : c.callers = []) (values : List Value)
    (normal : (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_945.body :: c.todo}).outcome = .returned values) :
    ∃ result final,
      Surface.BodyPath layouts predicates identEnd.body (identMachineEntry a c.state start limit)
        (.returned (Surface.Val.nat .size result)) ⟨final,[],["b","start","limit"]⟩ ∧ values = [u64 result] ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_945.body :: c.todo}).config.state.mem = final.heap.mem ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_945.body :: c.todo}).config.state.initialized = final.heap.initialized := by
  obtain ⟨result,t,checked,frame,effect,hlo,hhi,stop,history⟩ :=
    ident_joint a c start limit ready source hstart hlimit inputs
  obtain ⟨madeFuel,madeFinal,madeRun,madeState,_⟩ := checked_return_run lexerS3 a
    LaserFragment.fn_945.body c t [u64 result] checked callers
    (by rw [frame,ready.2.1]; exact ⟨rfl,rfl⟩)
  have equal := completed_unique lexerS3 {c with todo := .stmt LaserFragment.fn_945.body :: c.todo}
    fuel madeFuel (by rw [normal]; intro bad; cases bad) (by rw [madeRun]; intro bad; cases bad)
  have actual : run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_945.body :: c.todo} =
      ⟨.returned [u64 result],madeFinal⟩ := equal.trans madeRun
  refine ⟨result,(identMachineScope a c.state start limit result).context,
    ident_source_path source hlimit hhi history stop,?_,?_,?_⟩
  · rw [actual] at normal
    exact (Outcome.returned.inj normal).symm
  · rw [actual]
    exact (congrArg State.mem madeState).trans effect.memory
  · rw [actual]
    exact (congrArg State.initialized madeState).trans effect.initialized

#print axioms ident_end_refines_surface
end S6.Pilot
