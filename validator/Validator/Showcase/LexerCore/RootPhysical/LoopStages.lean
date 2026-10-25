import Validator.Showcase.LexerCore.RootPhysical.Scalar
import Validator.Showcase.LexerCore.RootPhysical.SpaceSearch
import Validator.Showcase.LexerCore.RootPhysical.TrimReturn

/-!
[inferred] Lift the proved searches and helper return to the root's complete
resource predicates. Cursor values are supplied by actual initialized reads.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose the physical-line stages with arbitrary caller storage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open RootSplit (Current)
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem SegmentRun.of_alloc (checked : Checked lexerS3 a stmt c .normal [] t)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : AllocRead names c.frame c.state t.state)
    (includes : ∀ n ∈ rootParams, n ∈ names) : SegmentRun a stmt c .normal t := by
  refine ⟨checked,frame,callers,alloc_restrict effect includes,?_⟩
  intro mode
  cases checked.segment with | normal _ rest _ => rw [rest]

theorem physical_stage (a : EntryInput) (s : LexState) (count : Nat) (inside : s.base < a.n) :
    Normal a (Ready a s count [("physical_end@5453",u64 s.base)]) physicalLoop
      (fun t => ∃ finish, s.base ≤ finish ∧ finish ≤ a.n ∧ s.base < nextValue a finish ∧
        Ready a s count [("physical_end@5453",u64 finish)] t) := by
  intro c ready
  have live := ready.1.2.1
  have inputs : Inputs c [("physical_end@5453",u64 s.base),("n@4773",u64 a.n)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact ready.2 _ (by simp)
    · exact ready.1.2.2.2.2.1 _ (by simp)
  obtain ⟨t,finish,checked,frame,effect,lower,upper,stopped,advance,reads⟩ :=
    physical_search_checked a c s.base (root_source ready.1.1) live inside inputs
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have run : SegmentRun a physicalLoop c .normal t :=
    .of_read checked frame effect (by simp [keep,LexState.names])
  have cur := current_read ready.1 frame callers effect
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := inputs_read
    (by intro nv h; rcases List.mem_singleton.mp h with rfl; exact ready.2 _ (by simp))
    frame effect (by simp [keep])
  refine ⟨t,run,finish,lower,upper,advance,cur,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  · exact consumed _ (by simp)
  · exact reads _ (by simp)

theorem trim_stage (a : EntryInput) (helpers : HelperSummaries a) (s : LexState)
    (count physical : Nat) (ordered : s.base ≤ physical) (bound : physical ≤ a.n) :
    Normal a (Ready a s count [("next@5638",u64 (nextValue a physical)),("$callArgument67",u64 s.base),
      ("$callArgument68",u64 physical)]) trimCall
      (fun t => ∃ finish, s.base ≤ finish ∧ finish ≤ physical ∧
        Ready a s count [("next@5638",u64 (nextValue a physical)),("$callResult69",u64 finish)] t) := by
  intro c ready
  have live := ready.1.2.1
  obtain ⟨target,binding,decl⟩ := binding_of_decl live.shape decl24
  have type : target.decl.ty = .int .w64 .unsigned .size := by rw [decl]
  have bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell := fun b hb => (live.bounds b hb).1
  obtain ⟨t,finish,checked,frame,callers,value,guarantee,mem,init,grows,fresh,cells,delta,trace,reads⟩ :=
    trimmed_call_checked .trim a helpers c "$callResult69" "$callArgument67" "$callArgument68"
      ⟨"lexer.lsr",215,15,[]⟩ s.base physical binding type (bounds _ (binding_member binding))
      (ready.2 ("$callArgument67",u64 s.base) (by simp))
      (ready.2 ("$callArgument68",u64 physical) (by simp)) (root_source ready.1.1) ordered bound bounds live.fresh
      (by rw [live.function]; decide) (by simp [ready.1.2.2.1])
  have effect : AllocRead keep c.frame c.state t.state := by
    refine ⟨by omega,mem,init,?_,?_,fun _ _ => fresh,delta,trace,?_⟩
    · intro cell old outside
      exact cells cell old (fun eq => outside target (binding_member binding) eq.symm)
    · intro n member
      have other : n ≠ "$callResult69" := by
        intro eq; subst n
        simp [keep,LexState.names] at member
      have h := read_preserved_except live.distinct bounds binding frame cells other
      simpa only [frame] using h
    · intro e he hw
      by_cases zero : e.bytes = 0
      · exact zero
      · have positive : 0 < e.bytes := by omega
        exact False.elim (reads e he hw 0 positive)
  have run : SegmentRun a trimCall c .normal t := .of_alloc checked frame callers effect (by simp [keep,LexState.names])
  have cur := alloc_current ready.1 frame callers effect
  have saved : Inputs t [("consumed@5293",u64 a.n),("next@5638",u64 (nextValue a physical))] :=
    alloc_inputs (by
      intro nv member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> exact ready.2 _ (by simp)) frame effect (by simp [keep])
  refine ⟨t,run,finish,guarantee.1,guarantee.2,cur,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl
  · exact saved _ (by simp)
  · exact saved _ (by simp)
  · exact value

theorem space_stage (a : EntryInput) (s : LexState) (count next finish : Nat)
    (ordered : s.base ≤ finish) (bound : finish ≤ a.n) :
    Normal a (Ready a s count [("next@5638",u64 next),("end@5725",u64 finish),
      ("pos@5780",u64 s.base),("tab@5805",.bool false)]) spaceLoop
      (fun t => ∃ pos tab, s.base ≤ pos ∧ pos ≤ finish ∧
        (pos = finish ∨ spaceByte (byteAt a t.state.mem pos) = false) ∧
        Ready a s count [("next@5638",u64 next),("end@5725",u64 finish),
          ("pos@5780",u64 pos),("tab@5805",.bool tab)] t) := by
  intro c ready
  have live := ready.1.2.1
  have inputs : Inputs c [("pos@5780",u64 s.base),("end@5725",u64 finish),("tab@5805",.bool false)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact ready.2 _ (by simp)
  obtain ⟨t,pos,tab,checked,frame,effect,lower,upper,stopped,reads⟩ :=
    Space.search_checked a c s.base finish false (root_source ready.1.1) live ordered bound inputs
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have run : SegmentRun a spaceLoop c .normal t := .of_read checked frame effect (by simp [keep,LexState.names])
  have cur := current_read ready.1 frame callers effect
  have saved : Inputs t [("consumed@5293",u64 a.n),("next@5638",u64 next)] := inputs_read
    (by
      intro nv member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> exact ready.2 _ (by simp)) frame effect (by simp [keep])
  refine ⟨t,run,pos,tab,lower,upper,stopped,cur,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl
  · exact saved _ (by simp)
  · exact saved _ (by simp)
  · exact reads _ (by simp)
  · exact reads _ (by simp)
  · exact reads _ (by simp)

end Validator.Showcase.FragmentV1.Lexer.RootPhysical
