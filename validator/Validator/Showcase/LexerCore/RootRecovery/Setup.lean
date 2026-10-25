import Validator.Showcase.LexerCore.RootRecovery.Admin

/-!
[inferred] The saved count is installed before the range copy. These scalar
certificates preserve all bytes and retain every current resource explicitly.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize the recovery range from SavedSnapshot.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

private theorem lead_shape : restoreLead = .seq
  (.assign "$assignmentRhs271" (.local "saved_count@6571"))
  (.seq (.assign "count@5214" (.local "$assignmentRhs271"))
    (.assign "$rangeStart272" (.lit (u64 0)))) := rfl
private theorem range_shape : restoreRange = .seq
  (.assign "$rangeEnd273" (.local "count@5214"))
  (.assign "j@8094" (.local "$rangeStart272")) := rfl
private theorem cursor_shape : restoreCursor = .assign "$rangeCursor274" (.local "$rangeStart272") := rfl

def leadEnv (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) : CoreRules.Symbolic.Env :=
  [("$rangeStart272",u64 0),("count@5214",u64 count),("$assignmentRhs271",u64 count)] ++
    commonEnv a s old count depth next refusal badCol

def rangeEnv (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) : CoreRules.Symbolic.Env :=
  [("j@8094",u64 0),("$rangeEnd273",u64 count)] ++ leadEnv a s old count depth next refusal badCol

def cursorEnv (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) : CoreRules.Symbolic.Env :=
  ("$rangeCursor274",u64 0)::rangeEnv a s old count depth next refusal badCol

theorem lead_exec (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths
      (commonEnv a s old count depth next refusal badCol) restoreLead =
      .ok (leadEnv a s old count depth next refusal badCol,none) := by
  rw [lead_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,commonEnv,LexState.values,
    leadEnv,protected_names,decl_assignmentRhs271,decl_count_5214,decl_rangeStart272,
    List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,u64,
    BEq.beq,instBEqWidth.beq]

theorem range_exec (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths
      (leadEnv a s old count depth next refusal badCol) restoreRange =
      .ok (rangeEnv a s old count depth next refusal badCol,none) := by
  rw [range_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,leadEnv,rangeEnv,
    protected_names,decl_rangeEnd273,decl_j_8094,List.find?,Option.toExcept,Bind.bind,
    Except.bind,Pure.pure,Except.pure,Ty.accepts,u64,BEq.beq,instBEqWidth.beq]

theorem cursor_exec (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths
      (rangeEnv a s old count depth next refusal badCol) restoreCursor =
      .ok (cursorEnv a s old count depth next refusal badCol,none) := by
  rw [cursor_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,leadEnv,rangeEnv,cursorEnv,
    protected_names,decl_rangeCursor274,List.find?,Option.toExcept,Bind.bind,
    Except.bind,Pure.pure,Except.pure,Ty.accepts,u64,BEq.beq,instBEqWidth.beq]

theorem scanned_reads (scanned : ScannedReady a c l s old depth refusal badCol) :
    Inputs c (commonEnv a s old l.header.count depth l.next refusal badCol) := by
  rcases scanned with ⟨line,current,_,_,_,_,snapshot,_,_,_,_,_,_,_,_,_,_,last,_⟩
  have lineInputs := line.2.2.2.2.2.2.2.2.2
  have stateInputs := current.2.2.2.2.1
  intro nv member
  rcases List.mem_append.mp member with member | member
  · exact stateInputs nv (List.mem_append_left _ member)
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    · exact stateInputs _ (by simp)
    · exact stateInputs _ (by simp)
    · exact stateInputs _ (by simp)
    · exact lineInputs _ (by simp)
    · exact snapshot.2.2 _ (by simp)
    · exact snapshot.2.2 _ (by simp)
    · exact lineInputs _ (by simp)
    · exact last _ (by simp)
    · exact last _ (by simp)

theorem initial_ready (scanned : ScannedReady a c l s old depth refusal badCol)
    {t : Config} (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : CoreRules.LocalEffect c.frame readonly c.state t.state)
    (reads : Inputs t (commonEnv a s l.header.count l.header.count depth l.next refusal badCol)) :
    Ready a t s l.header.count depth l.next refusal badCol := by
  rcases scanned with ⟨_,current,_,_,_,_,snapshot,_⟩
  have same : levelIndent t (savedBase a) = levelIndent c (savedBase a) := by
    funext j; simp only [levelIndent,effect.2.1]
  refine ⟨⟨context_of_same_bytes current.1.1 frame effect.2.1 effect.2.2.1,frame ▸ current.1.2⟩,
    current.2.1.local frame callers effect,callers.trans current.2.2.1,current.2.2.2.1,reads,
    tokenPrefix_of_same_bytes current.2.2.2.2.2.1 effect.2.1 effect.2.2.1,?_,?_⟩
  · simpa only [RefusalPrefix,Initialized,effect.2.1,effect.2.2.1] using current.2.2.2.2.2.2
  · simpa only [IndentStack,LevelPrefix,Initialized,same,effect.2.2.1] using snapshot.1

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
