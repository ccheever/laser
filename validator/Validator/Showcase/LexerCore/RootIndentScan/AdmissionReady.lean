import Validator.Showcase.LexerCore.RootIndentScan.ChangedAdmission
import Validator.Showcase.LexerCore.RootIndentScan.ContextMoves

/-!
[inferred] Extract actual admission inputs from the frozen snapshot boundary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reuse the snapshot resources at both changing-indentation arms.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem changed_admission_inputs (ready : SnapshotReady a c l s savedDepth) (tab : l.tab = false) :
    Inputs c (equalEnv s l.header.count (l.pos-s.base) l.finish l.pos) := by
  intro nv member
  simp only [equalEnv,nestedEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl|rfl) | (rfl|rfl|rfl|rfl) | member
  · simpa only [tab] using ready.1.2.2.2.2.2.2.2.2.2 ("tab@5805",.bool l.tab) (by simp)
  · exact ready.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
  · exact ready.2.1.2.2.2.2.1 _ (by simp)
  · exact ready.1.2.2.2.2.2.2.2.2.2 _ (by simp)
  · exact ready.1.2.2.2.2.2.2.2.2.2 _ (by simp)
  · exact ready.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
  · exact ready.2.1.2.2.2.2.1 nv (List.mem_append_left _ member)

theorem changed_indent_bound (ready : SnapshotReady a c l s savedDepth) : l.pos-s.base < 2^64 := by
  have inputBound : a.n ≤ 16777214 := ready.2.1.1.1.1.1
  have := ready.1.2.2.2.1
  have := ready.1.2.2.2.2.1
  have := ready.1.2.2.2.2.2.1
  omega

theorem changed_read_context (ready : SnapshotReady a c l s savedDepth) (path : Path a c t)
    (effect : ReadEffect admitProtected c.frame c.state t.state) :
    LineContext a t l s l.header.count savedDepth := by
  have ctx := context_of_ready ready
  apply ctx.read_move path effect ctx.current.2.2.2.1
  · have stateInputs := read_inputs effect path.effect.1 ctx.current.2.2.2.2.1.append.1
      (by simp [admitProtected,tabProtected,LexState.values])
    have oldCount : Inputs c [("count@5214",u64 l.header.count)] := by
      intro nv member
      simp only [List.mem_singleton] at member
      subst nv
      exact ctx.current.2.2.2.2.1 _ (by simp)
    exact stateInputs.join (read_inputs effect path.effect.1 oldCount (by simp [admitProtected,tabProtected]))
  · rfl
  · rfl
  · rfl
  · rfl
  · rfl
  · simp [carryNames,admitProtected,tabProtected]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
