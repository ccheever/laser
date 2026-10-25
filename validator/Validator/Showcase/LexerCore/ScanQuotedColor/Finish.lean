import Validator.Showcase.LexerCore.ScanQuotedColor.ReadJoin

/-!
[inferred] Final routing resources feed the explicit commit callback or an actual refusal.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — shared completed-token boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
variable {start : Nat}

theorem invariant_candidate (origin : ScanInvariant a c initial current start finish cursor available)
    (after : ScanInvariant a t initial current start finish next available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (held : Held t byte cursor finish initial.base) (live : LiveFrame LaserFragment.fn_934 t)
    (advance : cursor < next) (kindBound : kind ≤ 41)
    (kindRead : t.frame.read t.state "kind@1773" = .ok (u32 kind)) :
    Candidate a c t initial current start finish cursor next available kind current.depth := by
  refine ⟨origin,flags,bounds,live,after.1,after.2.1,after.2.2.1,
    after.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1,advance,after.2.2.2.2.2.1,kindBound,by omega,?_⟩
  intro nv hn
  simp only [List.mem_append,List.mem_cons,List.mem_nil_iff,or_false] at hn
  rcases hn with hs | rfl | rfl | rfl | rfl | rfl
  · exact after.2.2.2.2.2.2.2.2.2.2.2.2.2.1 nv (List.mem_append_left _ hs)
  · exact after.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 next) (by simp)
  · exact held ("begin@1610",u64 cursor) (by simp [Held])
  · exact kindRead
  · exact held ("end@1289",u64 finish) (by simp [Held])
  · exact held ("bad_col@1360",u32 (cursor-initial.base+1)) (by simp [Held])

theorem finish_route (commit : CommitCorrect a)
    (origin : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (path : Path a initial start finish c t) (live : LiveFrame LaserFragment.fn_934 t)
    (after : ScanInvariant a t initial current start finish next available)
    (held : Held t byte cursor finish initial.base)
    (checked : Checked lexerS3 a stmt base exit values t)
    (kindBound : kind ≤ 41)
    (result : (exit = .normal ∧ values = [] ∧ cursor < next ∧
        t.frame.read t.state "kind@1773" = .ok (u32 kind)) ∨
      ∃ code, exit = .returned ∧ values = [u32 code] ∧ 3 ≤ code ∧ code ≤ 7)
    (normalTodo : exit = .normal → t.todo = commitTasks (marker finish cursor rest)) :
    ∃ u, Path a initial start finish c u ∧
      (Failure a initial start finish available u ∨ Advanced a initial start finish cursor available rest u) := by
  rcases result with ⟨rfl,rfl,advance,kindRead⟩ | ⟨code,rfl,rfl,lower,upper⟩
  · have candidate := invariant_candidate origin after flags bounds held live advance kindBound kindRead
    obtain ⟨u,tail,inv,flags',endRead,todo⟩ := commit c t initial current start finish cursor next available kind current.depth rest candidate (normalTodo rfl)
    exact ⟨u,path.trans tail,Or.inr ⟨completedToken current kind current.depth,next,inv,flags',endRead,todo,advance⟩⟩
  · have failure : Failure a initial start finish available t := by
      cases checked.segment with
      | returned hp pending scope value => exact ⟨current,next,code,_,_,after,flags,lower,upper,pending,value⟩
    exact ⟨t,path,Or.inl failure⟩

#print axioms finish_route
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
