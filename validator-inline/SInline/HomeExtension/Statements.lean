import SInline.HomeExtension.State
import S4Shape.V2.RootJoint.CallsReadCallers

-- @ref LLP 0002.003#118-s4-the-route — ordinary scalar, memory and structured transitions commute with adding inaccessible private homes.
namespace SInline.HomeExtension
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic
open Lower.FragmentV1.Simulation
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

 theorem mapM_sound {α β : Type} (f g : α → EvalM β) (items : List α)
    (sound : ∀ item, Sound (f item) (g item)) : Sound (items.mapM f) (items.mapM g) := by
  induction items with
  | nil => exact .refl _
  | cons item items ih =>
    simp only [List.mapM_cons]
    exact (sound item).bind (fun _ => ih.bind (fun _ => .refl _))

 theorem statement (h : Homes c.frame target holes) (layouts : q.layouts = p.layouts)
    (plain : ¬ FrameTransfer {c with todo := .stmt stmt :: c.todo})
    (actual : performStmt p c stmt = .ok (.next t)) :
    performStmt q (config target holes saved c) stmt = .ok (.next (config target holes saved t)) := by
  cases stmt with
  | call dst name args site | ret es => exact False.elim (plain trivial)
  | assign name expression =>
    simp only [performStmt] at actual
    obtain ⟨value,evaluated,actual⟩ := bind_ok.mp actual
    obtain ⟨after,written,actual⟩ := bind_ok.mp actual
    cases actual
    simp only [performStmt,config,h.eval c.state saved expression value evaluated,
      h.write (saved := saved) written,Bind.bind,Except.bind,Pure.pure,Except.pure]
  | guard expression site code | fact clause | invariant clause =>
    all_goals simp only [performStmt] at actual
    all_goals
      obtain ⟨flag,tested,actual⟩ := bind_ok.mp actual
      cases flag <;> simp only [Bool.false_eq_true,ite_true,ite_false,Pure.pure,Except.pure] at actual
      all_goals try contradiction
      all_goals cases actual
      all_goals simp only [performStmt,config,
        CodeContext.bool_same (h.reads c.state saved) (h.lengths c.state saved) _ true tested,
        Bind.bind,Except.bind,ite_true,Pure.pure,Except.pure]
  | checkAccess buffer index fields writing check =>
    have addresses := mapM_sound (fun field => accessAddress p c.frame c.state buffer index field writing)
      (fun field => accessAddress q target (state holes saved c.state) buffer index field writing) fields
      (fun field => h.address (saved := saved) layouts writing)
    by_cases empty : fields.isEmpty = true
    · simp [performStmt,empty,Bind.bind,Except.bind] at actual
    · simp only [performStmt,empty,Bool.false_eq_true,ite_false,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
      obtain ⟨values,evaluated,actual⟩ := bind_ok.mp actual
      have transported := addresses values evaluated
      simp only [config,transported,Bind.bind,Except.bind]
      split at actual
      · cases actual; simp_all
      · simp_all
  | load name buffer index field check =>
    simp only [performStmt] at actual
    obtain ⟨⟨b,fld,addr,ok⟩,address,actual⟩ := bind_ok.mp actual
    cases ok <;> simp only [Bool.not_true,Bool.not_false,Bool.false_eq_true,ite_true,ite_false,Pure.pure,Except.pure] at actual
    · simp_all
    · obtain ⟨after,written,actual⟩ := bind_ok.mp actual
      cases actual
      have written' := h.write (saved := saved) written
      simp only [performStmt,config,h.address (saved := saved) layouts false _ address,Bind.bind,Except.bind,
        Bool.not_true,Bool.false_eq_true,ite_false,show (state holes saved c.state).mem = c.state.mem from rfl,written',Pure.pure,Except.pure]
      rfl
  | loadLane name buffer offset check =>
    simp only [performStmt] at actual
    obtain ⟨⟨b,addr,ok⟩,address,actual⟩ := bind_ok.mp actual
    cases ok <;> simp only [Bool.not_true,Bool.not_false,Bool.false_eq_true,ite_true,ite_false,Pure.pure,Except.pure] at actual
    · simp_all
    · obtain ⟨after,written,actual⟩ := bind_ok.mp actual
      cases actual
      have written' := h.write (saved := saved) written
      simp only [performStmt,config,h.laneAddress (saved := saved) layouts false _ address,Bind.bind,Except.bind,
        Bool.not_true,Bool.false_eq_true,ite_false,show (state holes saved c.state).mem = c.state.mem from rfl,written',Pure.pure,Except.pure]
      rfl
  | store buffer index field expression check =>
    simp only [performStmt] at actual
    obtain ⟨⟨b,fld,addr,ok⟩,address,actual⟩ := bind_ok.mp actual
    cases ok <;> simp only [Bool.not_true,Bool.not_false,Bool.false_eq_true,ite_true,ite_false,Pure.pure,Except.pure] at actual
    · simp_all
    · obtain ⟨value,evaluated,actual⟩ := bind_ok.mp actual
      split at actual
      · simp_all
      · cases actual
        simp only [performStmt,config,h.address (saved := saved) layouts true _ address,Bind.bind,Except.bind,
          Bool.not_true,Bool.false_eq_true,ite_false,h.eval c.state saved expression value evaluated]
        simp_all [config,state,recordAccess,State.markInitialized,Pure.pure,Except.pure]
  | storeLane buffer offset expression check =>
    simp only [performStmt] at actual
    obtain ⟨⟨b,addr,ok⟩,address,actual⟩ := bind_ok.mp actual
    cases ok <;> simp only [Bool.not_true,Bool.not_false,Bool.false_eq_true,ite_true,ite_false,Pure.pure,Except.pure] at actual
    · cases actual
    · obtain ⟨value,evaluated,actual⟩ := bind_ok.mp actual
      split at actual
      · contradiction
      · cases actual
        simp only [performStmt,config,h.laneAddress (saved := saved) layouts true _ address,Bind.bind,Except.bind,
          Bool.not_true,Bool.false_eq_true,ite_false,h.eval c.state saved expression value evaluated]
        simp_all [config,state,recordAccess,State.markInitialized,Pure.pure,Except.pure]
  | breakLoop | continueLoop =>
    all_goals simp only [performStmt] at actual
    all_goals obtain ⟨tasks,exited,actual⟩ := bind_ok.mp actual
    all_goals cases actual
    all_goals simp [performStmt,config,exited,Functor.map,Except.map]
  | skip | seq first second | ite prep condition yes no | «while» prep condition ann body =>
    all_goals cases actual
    all_goals rfl

#print axioms statement
end SInline.HomeExtension
