import S4Shape.Callee.SyncSteps

-- @ref LLP 0002.003#118-s4-the-route — expose the confinement obligation omitted by return-buffer support alone.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem sync_cannot_consume_entry (writes : EntryInput → Config → Addr → Prop)
    (mutable : List Name) (i : Invocation q fn fn P) :
    ¬ Sync writes mutable i i.frozen d := by
  intro paired
  obtain ⟨active,nonempty,todoF,_,_⟩ := paired.control
  have lengths := congrArg List.length todoF
  rw [List.length_append] at lengths
  have zero : active.length = 0 := by omega
  have empty : active = [] := by
    cases active with
    | nil => rfl
    | cons task rest => simp only [List.length_cons] at zero; omega
  exact nonempty empty

/-- The original `BodySupported` accepts skip. If its entry continuation is a
pending return, the actual frozen suffix has length zero and satisfies the
current LocalStop; replay would have to consume the enclosing boundary.
Thus return-buffer support alone cannot imply the requested general theorem.
-/
theorem skip_internal_obstruction (writes : EntryInput → Config → Addr → Prop)
    (mutable : List Name) (i : Invocation q fn fn P)
    (body : fn.body = .skip)
    (pending : ∃ es rest, i.frozen.todo = .stmt (.ret es) :: rest) :
    BodySupported fn ∧ ¬ InternalReplay lexerS3 q i.av (Sync writes mutable i) (LocalStop i) := by
  have support : BodySupported fn := by
    intro name member
    simp only [body,returnBuffers,List.not_mem_nil] at member
  refine ⟨support,?_⟩
  intro internal
  let c := {i.frozen with todo := .stmt fn.body :: i.frozen.todo}
  let d := {i.variant with todo := .stmt fn.body :: i.variant.todo}
  have paired : Sync writes mutable i c d := sync_initial support writes mutable i
  have noCall : ¬ CallHead c := by
    rintro ⟨destinations,name,args,site,rest,todo⟩
    simp only [c,body,List.cons.injEq] at todo
    cases todo.1
  have first : step lexerS3 c = .next i.frozen := by
    simp only [c,body,step_skip]
  obtain ⟨u,_,related⟩ := internal 0 c d i.frozen i.frozen paired noCall first (.refl _)
    ⟨rfl,rfl,pending⟩
  exact sync_cannot_consume_entry writes mutable i related

#print axioms skip_internal_obstruction
end S4Shape.Callee
