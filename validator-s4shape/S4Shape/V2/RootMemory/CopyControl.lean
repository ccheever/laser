import S4Shape.V2.RootMemory.CopyReplay

-- @ref LLP 0002.003#118-s4-the-route — concrete restoration-loop controls and the frozen prefix invariant survive paired scalar steps.
namespace S4Shape.V2.RootMemory.CopyControl
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def headerEnv (i count : Nat) : Symbolic.Env :=
  [("$rangeCursor274",u64 i),("$rangeStart272",u64 0),("$rangeEnd273",u64 count)]
def prep : Stmt := match CopyCode.loop with | .while p _ _ _ => p | _ => .skip
def test : Expr := match CopyCode.loop with | .while _ e _ _ => e | _ => .lit (.bool false)
def ann : LoopAnn := match CopyCode.loop with | .while _ _ a _ => a | _ => Stages.annotation

theorem loop_shape : CopyCode.loop = .while prep test ann CopyCode.body := rfl
theorem source_loop : copyLoop = .while copyPrep copyTest copyAnn copyBody := rfl
theorem prep_same : prep = copyPrep := rfl
theorem test_same : test = copyTest := rfl
theorem prep_shape : prep = .assign "j@8094" (.local "$rangeCursor274") := rfl
theorem test_shape : test = .binary .lt .unsigned (.local "$rangeCursor274") (.local "$rangeEnd273") := rfl
theorem invariants_shape : ann.invariants =
  [⟨.binary .ge .unsigned (.local "$rangeCursor274") (.lit (u64 0)),⟨"lexer.lsr",291,7,[]⟩⟩] := rfl
theorem rank_shape : ann.rank = .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local "$rangeCursor274") := rfl

private theorem index_decl : shapeRoot.locals.find? (fun d => decide (d.name = "j@8094")) =
  some ⟨"j@8094",.int .w64 .unsigned .size,"j@8094"⟩ := rfl

theorem prep_execV (i count : Nat) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (headerEnv i count) prep =
      .ok (("j@8094",u64 i)::headerEnv i count,none) := by
  rw [prep_shape]
  apply Symbolic.pure_assign (value := u64 i) _ index_decl (by decide +kernel) rfl
  rfl

theorem prep_execF (i count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (headerEnv i count) copyPrep =
      .ok (("j@8094",u64 i)::headerEnv i count,none) := by
  rw [←prep_same,prep_shape]
  apply Symbolic.pure_assign (value := u64 i) _ decl_j_8094 (by decide +kernel) rfl
  rfl

theorem common_after (reads : Inputs c (commonEnv a s count count savedDepth next refusal badCol))
    (kept : Keeps keep c t) : Inputs t (commonEnv a s count count savedDepth next refusal badCol) := by
  intro nv member
  have name : nv.1 ∈ keep := by
    simp only [commonEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) |
      (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) <;> simp [keep]
  rw [kept nv.1 name]
  exact reads nv member

theorem pure_after (inv : CopyInv a c s count savedDepth next refusal badCol i)
    (effect : Effect LaserFragment.fn_935 c t (fun _ => False)) (kept : Keeps keep c t) :
    CopyInv a t s count savedDepth next refusal badCol i := by
  have memory : t.state.mem = c.state.mem := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1
  have initialized : t.state.initialized = c.state.initialized := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2
  have savedEq : levelIndent t (savedBase a) = levelIndent c (savedBase a) := by
    funext j
    simp only [levelIndent,memory]
  refine ⟨⟨⟨context_of_same_bytes inv.ready.buffers.1 effect.1 memory initialized,effect.1 ▸ inv.ready.buffers.2⟩,
    Split.live_after inv.ready.live effect,effect.2.1.trans inv.ready.callers,inv.ready.bounded,
    common_after inv.ready.reads kept,?_,?_,?_⟩,?_,?_⟩
  · exact tokenPrefix_of_same_bytes inv.ready.tokens memory initialized
  · simpa only [RefusalPrefix,Initialized,memory,initialized] using inv.ready.refs
  · simpa only [IndentStack,LevelPrefix,Initialized,savedEq,initialized] using inv.ready.saved
  · simpa only [LevelPrefix,Initialized,initialized] using inv.prefixLevels
  · simpa only [levelIndent,memory] using inv.copied

theorem checks (inputs : Inputs d (headerEnv i count)) : checkClauses d.frame d.state ann.invariants = .ok none := by
  have cursor := inputs ("$rangeCursor274",u64 i) (by simp [headerEnv])
  have start := inputs ("$rangeStart272",u64 0) (by simp [headerEnv])
  rw [invariants_shape]
  simp [checkClauses,evalBool,eval,cursor,start,u64,unsigned_ge,Value.asBool,Width.bits,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem condition (inputs : Inputs d (headerEnv i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    evalBool d.frame d.state test = .ok (decide (i < count)) := by
  have cursor := inputs ("$rangeCursor274",u64 i) (by simp [headerEnv])
  have finish := inputs ("$rangeEnd273",u64 count) (by simp [headerEnv])
  simp (disch := omega) [test_shape,evalBool,eval,cursor,finish,u64,unsigned_lt,Value.asBool,
    Width.bits,Nat.mod_eq_of_lt,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem measure (inputs : Inputs d (headerEnv i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    eval d.frame d.state ann.rank = .ok (u64 (9007199254740991-i)) := by
  have cursor := inputs ("$rangeCursor274",u64 i) (by simp [headerEnv])
  have sub := ofNat64_sub 9007199254740991 i (by omega) (by omega)
  simp [rank_shape,eval,cursor,u64,unsigned_sub,sub,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms pure_after
end S4Shape.V2.RootMemory.CopyControl
