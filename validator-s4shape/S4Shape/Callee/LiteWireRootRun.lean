import S4Shape.Callee.LiteWireTail
import S4Shape.V2.ScanValues.LockstepEndpoints

-- @ref LLP 0002.003#118-s4-the-route — turn the existing local root row into an actual root run using the same prepared-call interface.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

theorem root_old_in_program (ready : FrameReady LaserFragment.fn_935 c)
    (lookup : p.function "lex_spans" = .ok LaserFragment.fn_935) :
    OldActivation p c.frame c.state.nextCell := by
  obtain ⟨b,binding,decl⟩ := CoreRules.binding_of_decl ready.2.2.1
    (show LaserFragment.fn_935.locals.find? (·.name == "n@4773") =
      some ⟨"n@4773",.int .w64 .unsigned .size,"n@4773"⟩ from rfl)
  refine ⟨LaserFragment.fn_935,?_,b,CoreRules.binding_member binding,?_,
    (ready.2.2.2.2.1 b (CoreRules.binding_member binding)).1⟩
  · rw [ready.1]
    exact lookup
  · simp only [Frames.owns,decl]
    decide +kernel

theorem root_extension_origin (ready : FrameReady LaserFragment.fn_935 c)
    (started : c.todo = [.stmt LaserFragment.fn_935.body])
    (lookup : p.function "lex_spans" = .ok LaserFragment.fn_935) :
    ∀ count middle, Steps p count (extendOuter [.stmt LaserFragment.fn_935.body] c) middle →
      middle.callers = [] → middle.todo ≠ [.stmt LaserFragment.fn_935.body] := by
  let initial := extendOuter [.stmt LaserFragment.fn_935.body] c
  have callers := root_callers ready
  have double : initial = {c with todo := .stmt LaserFragment.fn_935.body :: c.todo} := by
    simp only [initial,extendOuter,callers,started,List.isEmpty_nil,ite_true,extendOuterCallers]
    rfl
  have source : SourceTracked LaserFragment.fn_935 c initial := by
    rw [double]
    refine ⟨fun _ => ⟨[.stmt LaserFragment.fn_935.body],rfl,
      sourceActive_initial Round3.root_continuation.1 Round3.root_continuation.2⟩,?_⟩
    intro caller member _
    rw [callers] at member
    cases member
  intro count middle path scope same
  have initialCallers : initial.callers = [] := by simp [initial,extendOuter,callers,extendOuterCallers]
  have nonvoid : initial.frame.results ≠ [] := by
    change c.frame.results ≠ []
    rw [ready.2.1]
    decide +kernel
  have sameScope : middle.callers = initial.callers := scope.trans initialCallers.symm
  have frame := (V2.ScanMemory.path_in_scope (.refl initial) nonvoid path sameScope).frame sameScope
  obtain ⟨active,shape,supported⟩ :=
    (source.steps Round2.root_syntax (root_old_in_program ready lookup) (Nat.le_refl _) path).current frame
  have empty : active = [] := List.append_cancel_right
    (shape.symm.trans (same.trans started.symm))
  exact endsReturn_nonempty supported.returns empty

theorem strip_root_segment (ready : FrameReady LaserFragment.fn_935 c)
    (started : c.todo = [.stmt LaserFragment.fn_935.body])
    (lookup : p.function "lex_spans" = .ok LaserFragment.fn_935)
    (segment : Segment p LaserFragment.fn_935.body c .returned values t n)
    (safe : AccessSafe p a n {c with todo := .stmt LaserFragment.fn_935.body :: c.todo})
    (immutable : ImmutablePreserved p a c.state.mem t.state.mem) :
    ∃ before, Nonempty (Prefix p a c before) ∧
      before.state = t.state ∧ before.frame = t.frame ∧ before.callers = [] ∧
      ∃ es rest, before.todo = .stmt (.ret es) :: rest ∧
        evalList before.frame before.state es = .ok values := by
  have callers := root_callers ready
  have double : extendOuter [.stmt LaserFragment.fn_935.body] c =
      {c with todo := .stmt LaserFragment.fn_935.body :: c.todo} := by
    simp only [extendOuter,callers,started,List.isEmpty_nil,ite_true,extendOuterCallers]
    rfl
  have path : Steps p n (extendOuter [.stmt LaserFragment.fn_935.body] c) t := double.symm ▸ segment.path
  obtain ⟨before,actual,safety,extended⟩ := strip_root_prefix path
    (root_extension_origin ready started lookup) (double.symm ▸ safe)
  have scopeT : t.callers = [] := by
    cases segment with
    | returned _ _ scope _ => exact scope.trans callers
  have scopeBefore : before.callers = [] := by
    have scopeExtended : (extendOuter [.stmt LaserFragment.fn_935.body] before).callers = [] := by rw [extended]; exact scopeT
    cases scope : before.callers with
    | nil => rfl
    | cons caller older => simp only [extendOuter,scope,extendOuterCallers] at scopeExtended; cases scopeExtended
  have state : before.state = t.state := by simpa only [extendOuter_state] using congrArg Config.state extended
  have frame : before.frame = t.frame := by simpa only [extendOuter_frame] using congrArg Config.frame extended
  refine ⟨before,⟨⟨n,actual,safety,?_⟩⟩,state,frame,scopeBefore,?_⟩
  · rw [state]
    exact immutable
  · have data : ∃ es rest, t.todo = .stmt (.ret es) :: rest ∧ evalList t.frame t.state es = .ok values := by
      cases segment with
      | returned _ pending _ evaluated => exact ⟨_,_,pending,evaluated⟩
    obtain ⟨es,sourceRest,pending,evaluated⟩ := data
    have nonempty : before.todo ≠ [] := by
      intro empty
      have impossible := root_extension_origin ready started lookup n t path scopeT
      apply impossible
      rw [← extended]
      simp only [extendOuter,scopeBefore,empty,List.isEmpty_nil,ite_true,List.nil_append]
    cases todo : before.todo with
    | nil => exact False.elim (nonempty todo)
    | cons task rest =>
      have shape : task :: (rest ++ [.stmt LaserFragment.fn_935.body]) = .stmt (.ret es) :: sourceRest := by
        simpa only [← extended,extendOuter,scopeBefore,todo,List.isEmpty_nil,ite_true,List.cons_append] using pending
      have head := (List.cons.inj shape).1
      subst task
      exact ⟨es,rest,rfl,by rw [frame,state]; exact evaluated⟩

end S4Shape.Callee.LiteWire
