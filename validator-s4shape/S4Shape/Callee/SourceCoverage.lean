import S4Shape.Callee.SourceAtoms
import S4Shape.Callee.SourceReach
import S4Shape.Callee.BoundedSource

-- @ref LLP 0002.003#118-s4-the-route — close bounded ordinary source coverage from syntax, descriptor authority and the actual frozen trace.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 2000000

variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}

def UsedAuthority (i : Invocation q fn fn P) : Prop :=
  ∀ name ∈ syntaxBuffers fn.body, ∀ b, i.frozen.frame.buffer name = .ok b →
    BufferAuthority lexerS3 i.af b

theorem usedAuthority_of_context (context : Context i.af i.frozen) : UsedAuthority i :=
  fun _ _ _ lookup => context_buffer_authority context lookup

theorem localStop_no_reentry (i : Invocation q fn fn P)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (counter : i.frozen.state.nextCell ≤ c.state.nextCell)
    (stopped : LocalStop i c) (next : step lexerS3 c = .next t)
    (suffix_ : Steps lexerS3 n t final) (end_ : LocalStop i final) : False := by
  have absent := frameAbsent_steps old (Nat.le_trans counter (step_nextCell_mono next))
    (localStop_next_absent i stopped next) suffix_
  exact absent.1 end_.1

theorem boundedOrdinarySource_of_syntax (i : Invocation q fn fn P)
    (cert : ordinarySyntaxSupported fn mutable = true)
    (scope : stmtScoped false fn.body = true) (returns : tailReturn fn.body = true)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (descriptors : UsedDescriptors i) (authority : UsedAuthority i) :
    BoundedOrdinarySource fn i.af i.frozen footprint mutable := by
  intro run count n c t final active reached bound frame callers nonempty todo support noCall next suffix_ stopped
  have source := invocation_sourceActive i cert scope returns old reached frame todo
  cases active with
  | nil => exact False.elim (nonempty rfl)
  | cons task rest =>
    have headTodo : c.todo = task :: (rest ++ i.frozen.todo) := todo
    have nonReturn : ∀ es, task ≠ .stmt (.ret es) := by
      intro es same
      subst task
      exact localStop_no_reentry i old (by simpa only using steps_nextCell_mono reached)
        ⟨frame,callers,es,_,headTodo⟩ next suffix_ stopped
    have kinds : IsAtom task ∨ IsControl task := by
      cases task with
      | stmt stmt =>
        cases stmt <;> simp_all [IsAtom,IsControl,CallHead,headTodo]
      | _ => exact Or.inr trivial
    rcases kinds with atom | control
    · obtain ⟨sf,ready⟩ := ordinaryStep_of_atom atom
        (atomSupported_of_origin cert (tasksOrigin_cons source.origin).1 atom)
        (fun name used b lookup => authority name used b (by simpa only [frame] using lookup))
        (fun name used b lookup => descriptors name used b (by simpa only [frame] using lookup))
        (fun event logged write => frozen_logged_write_covered run reached bound next logged write)
        headTodo next
      have ordinary : taskReturns task = false := by
        cases task with
        | stmt stmt => cases stmt <;> simp_all [IsAtom,taskReturns,tailReturn]
        | _ => cases atom
      exact ⟨sf,rest,ready,endsReturn_nonempty (source.pop ordinary).returns⟩
    · obtain ⟨after_,ready⟩ := control_of_next control
        (controlSyntax_of_origin cert (tasksOrigin_cons source.origin).1)
        (sourceActive_exits source) headTodo next
      exact ⟨c.state,after_,.control ready,endsReturn_nonempty (ready.sourceActive source).returns⟩

#print axioms boundedOrdinarySource_of_syntax
end S4Shape.Callee
