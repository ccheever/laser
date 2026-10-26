import S4Shape.V2.ScanValueFrozen

-- @ref LLP 0002.003#118-s4-the-route — establish scalar replay from the existing paired entry, without comparing irrelevant descriptors.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules.Symbolic (Sound)
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- Only explicit buffer formals and the frozen constant pools are available
to a function's expressions. Extra descriptors in a supplied entry are ignored. -/
def DeclaredBuffer (fn : Function) (name : Name) : Prop :=
  (∃ spec, Param.buffer spec ∈ fn.params ∧ spec.name = name) ∨
  ∃ pool ∈ lexerS3.constants, pool.name = name

theorem entry_buffer_equal (entries : EntryPair fn vn visible c d)
    (declared : DeclaredBuffer fn name) : c.frame.buffer name = d.frame.buffer name := by
  rcases declared with ⟨spec,member,rfl⟩ | ⟨pool,member,rfl⟩
  · exact entries.buffers spec member
  · exact entries.constants pool member

theorem entry_lengths (entries : EntryPair fn vn visible c d) (e : Expr)
    (declared : ∀ name ∈ exprBuffers e, DeclaredBuffer fn name) :
    LengthsOn c.frame c.state d.frame d.state (exprBuffers e) := by
  intro name member
  have buffers := entry_buffer_equal entries (declared name member)
  have equal : eval c.frame c.state (.len name) = eval d.frame d.state (.len name) := by
    simp only [eval,buffers]
  intro value success
  exact equal.symm.trans success

/-- Every successful frozen entry expression replays in the actual V2 frame.
Only the existing entry relation is used; no temporary initialization or buffer
agreement outside the expression's declared support is assumed. -/
theorem entry_expression_replay (entries : EntryPair fn vn visible c d) (e : Expr)
    (declared : ∀ name ∈ exprBuffers e, DeclaredBuffer fn name)
    (computed : eval c.frame c.state e = .ok value) :
    eval d.frame d.state (Rewrite.subst [] e) = .ok value :=
  subst_eval_supported c.frame c.state d.frame d.state [] e
    (fun name _ => entry_subst_reads entries name) (entry_lengths entries e declared) value computed

/-- The same statement for a predicate includes the actual Boolean coercion. -/
theorem entry_test_replay (entries : EntryPair fn vn visible c d) (e : Expr)
    (declared : ∀ name ∈ exprBuffers e, DeclaredBuffer fn name)
    (computed : evalBool c.frame c.state e = .ok value) :
    evalBool d.frame d.state (Rewrite.subst [] e) = .ok value := by
  have sound : Sound (evalBool c.frame c.state e)
      (evalBool d.frame d.state (Rewrite.subst [] e)) := (subst_eval_supported c.frame c.state d.frame d.state [] e
    (fun name _ => entry_subst_reads entries name) (entry_lengths entries e declared)).bind
      (fun _ => Sound.refl _)
  exact sound value computed

#print axioms entry_buffer_equal
#print axioms entry_lengths
#print axioms entry_expression_replay
#print axioms entry_test_replay
end S4Shape.V2.ScanValues
