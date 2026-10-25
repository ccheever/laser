import Validator.Showcase.LexerCore.RootIndentScan.DedentRanges
import Validator.Showcase.LexerCore.RootIndentScan.EmitCurrent
import Validator.Showcase.LexerCore.RootIndentScan.FocusRead
import Validator.Showcase.LexerCore.RootIndentScan.ContextMoves
import Validator.Showcase.LexerCore.Rules.PureCertificates

/-!
[inferred] One actual dedent-emission iteration, with a checked cursor update.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — suppressed emission preserves the remaining range credit.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
set_option linter.unusedSimpArgs false

def indentHeld (indent : Nat) : List (Name × Value) :=
  [("indent@6095",u64 indent),("refusal@6753",u32 0),("bad_col@6782",u32 1)]
def dedentProtected : List Name := tabProtected ++ LexState.names "s@5117" ++
  ["indent@6095","refusal@6753","bad_col@6782","$rangeStart241","$rangeEnd242"]
def dedentArgsProtected : List Name := dedentProtected ++ ["$rangeCursor243"]
def dedentCallRoute : Focus := .right (.right (.left .here))
def dedentCall : Stmt := left (right (right (loopBody dedentLoop)))
def dedentIncrement : Stmt := right (right (right (loopBody dedentLoop)))
def dedentArgsEnv (base : Nat) : Env :=
  [("$callArgument247",u64 1),("$callArgument246",u64 base),("$callArgument245",u64 base),
   ("$callArgument244",u32 8),("s@5117.base",u64 base)]

theorem dedent_call_shape : dedentCall = .call [] "emit"
    [.buffer "toks",.value (.local "$callArgument244"),.value (.local "$callArgument245"),
      .value (.local "$callArgument246"),.value (.local "$callArgument247"),.inout (LexState.names "s@5117")]
        ⟨"lexer.lsr",272,13,[]⟩ := rfl

theorem dedent_arguments_exec (base : Nat) (rest : List Task) :
    focusRun (focusReadRun dedentArgsProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      dedentCallRoute (loopBody dedentLoop) rest ([("s@5117.base",u64 base)],()) =
      .ok ((dedentArgsEnv base,()),.stmt dedentCall :: .stmt dedentIncrement :: rest) := by
  simp (maxSteps := 1000000) [focusRun,focusReadRun,dedentCallRoute,dedentLoop,findIndentLoop,dedentBranch,
    afterPop,popRest,popBranch,popConditional,pushConditional,tabConditional,flatConditional,admission,
    indentationAndSeen,afterSnapshot,lineTail,body,outer,left,right,trueArm,falseArm,loopBody,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,execWith,readAtom,Symbolic.eval,Symbolic.read,
    dedentArgsProtected,dedentProtected,tabProtected,LexState.names,dedentArgsEnv,dedentCall,dedentIncrement,u64,u32,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem dedent_increment_exec (i : Nat) (bound : i ≤ 5793) :
    Symbolic.exec LaserFragment.fn_935.locals dedentProtected Symbolic.noLengths [("$rangeCursor243",u64 i)]
      dedentIncrement = .ok ([("$rangeCursor243",u64 (i+1)),("$rangeCursor243",u64 i)],none) := by
  have safe := safe_size_add i 1 (by omega)
  have add : BitVec.ofNat 64 i + 1#64 = BitVec.ofNat 64 (i+1) := (BitVec.ofNat_add _ _).symm
  change Symbolic.exec _ _ _ _ (.seq
    (.guard (.safe .add .unsigned (.local "$rangeCursor243") (.lit (u64 1)) 0 9007199254740991)
      ⟨"lexer.lsr",271,11,[]⟩ "E_OVERFLOW")
    (.assign "$rangeCursor243" (.binary .add .unsigned (.local "$rangeCursor243") (.lit (u64 1))))) = _
  apply Symbolic.pure_seq
  · apply pure_guard
    simp [Symbolic.eval,Symbolic.read,Option.toExcept,u64,safe,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · apply pure_assign (value := u64 (i+1)) (decl := ⟨"$rangeCursor243",.int .w64 .unsigned .size,"$rangeCursor243"⟩)
    · simp [Symbolic.eval,Symbolic.read,Option.toExcept,u64,unsigned_add,add,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · rfl
    · decide
    · rfl

theorem dedent_body_path (a : EntryInput) (helpers : HelperSummaries a) (c : Config) (l : Line)
    (s : LexState) (count savedDepth indent i available : Nat) (rest : List Task)
    (ctx : LineContext a c l s count savedDepth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld indent)) (rangeInputs : Inputs c (dedentRangeCode.inputs i available))
    (credit : Credit a s.ntok (available-i)) (more : i < available) (limit : available ≤ 5793)
    (todo : c.todo = .stmt (loopBody dedentLoop) :: rest) :
    ∃ t, Path a c t ∧ t.todo = rest ∧
      LineContext a t l {s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)} count savedDepth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent) ∧
      Inputs t (dedentRangeCode.inputs (i+1) available) ∧
      Credit a (s.ntok+(if s.nref = 0 then 1 else 0)) (available-(i+1)) := by
  have params : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ dedentProtected := by
    simp [LaserFragment.fn_935,paramNames,dedentProtected,tabProtected]
  have envInputs : Inputs c [("s@5117.base",u64 s.base)] := by
    intro nv member; simp only [List.mem_singleton] at member; subst nv
    exact ctx.current.2.2.2.2.1 _ (by simp [LexState.values])
  obtain ⟨arguments,p1,todo1,frame1,callers1,effect1,agree1⟩ := focus_read_path a c dedentCallRoute
    (loopBody dedentLoop) rest ctx.current.2.1 todo (agrees_of_inputs envInputs) (by intro n member; exact List.mem_append_left _ (params n member))
    (level_lengths_sound ctx.current.1) (by intro state name idx field j value check mem initialized evaluated fetched; contradiction)
    (dedent_arguments_exec s.base rest)
  have ctx1 := ctx.read_same p1 effect1 (by simp [dedentArgsProtected,dedentProtected,tabProtected,LexState.values,LexState.names])
    (by simp [carryNames,dedentArgsProtected,dedentProtected,tabProtected])
  have stack1 := read_stack_move effect1 stack
  have held1 := read_inputs effect1 frame1 held (by simp [indentHeld,dedentArgsProtected,dedentProtected,tabProtected])
  have range1 := read_inputs effect1 frame1 rangeInputs (by simp [dedentRangeCode,RangeCode.inputs,dedentArgsProtected,dedentProtected,tabProtected])
  have args : Inputs arguments [("$callArgument244",u32 8),("$callArgument245",u64 s.base),
      ("$callArgument246",u64 s.base),("$callArgument247",u64 1)] := by
    apply inputs_of_agrees agree1
    simp [dedentArgsEnv,Symbolic.read,Option.toExcept]
  obtain ⟨emitted,p2,todo2,cur2,credit2,effect2,reads2⟩ := root_emit_current a helpers arguments
    (.stmt dedentIncrement :: rest) s count 8 s.base s.base 1 (available-i)
    "$callArgument244" "$callArgument245" "$callArgument246" "$callArgument247" ⟨"lexer.lsr",272,13,[]⟩
    ctx1.current args credit (by omega) (Nat.le_refl _) ctx.current.2.2.2.1.2.2.2.2.1
    (by omega) (by simp) (by intro _; omega) (by simpa only [dedent_call_shape] using todo1)
  have ctx2 := ctx1.token_move p2 cur2 effect2 cur2.2.2.2.1.1
    (fun name member => reads2 name (by simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp))
  have stack2 := token_effect_stack a arguments emitted s.ntok (if s.nref = 0 then 1 else 0)
    ctx1.current.1 cur2.2.2.2.1.1 effect2 (levelsRegion a) (levels_region_member a) (by intro eq; cases eq) rfl count l.pos stack1
  have held2 : Inputs emitted (indentHeld indent) := by
    intro nv member
    rw [reads2 nv.1 (by simp only [indentHeld,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl <;> simp)]
    exact held1 nv member
  have range2 : Inputs emitted (dedentRangeCode.inputs i available) := by
    intro nv member
    rw [reads2 nv.1 (by simp only [dedentRangeCode,RangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl <;> simp)]
    exact range1 nv member
  have cursor : Inputs emitted [("$rangeCursor243",u64 i)] := by
    intro nv member; simp only [List.mem_singleton] at member; subst nv
    exact range2 _ (by simp [dedentRangeCode,RangeCode.inputs])
  obtain ⟨t,p3,todo3,frame3,callers3,effect3,agree3⟩ := scalar_path a emitted dedentIncrement rest
    ctx2.current.2.1 todo2 (agrees_of_inputs cursor) params (dedent_increment_exec i (by omega))
  have ctx3 := ctx2.read_same p3 (ReadEffect.localUpdate effect3)
    (by simp [dedentArgsProtected,dedentProtected,tabProtected,LexState.values,LexState.names]) (by simp [carryNames,dedentArgsProtected,dedentProtected,tabProtected])
  have finalRange : Inputs t (dedentRangeCode.inputs (i+1) available) := by
    intro nv member
    simp only [dedentRangeCode,RangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact agree3 _ _ (by simp [Symbolic.read,Option.toExcept])
    · exact local_inputs effect3 frame3 (show Inputs emitted [("$rangeStart241",u64 0)] from by
        intro nv member; simp only [List.mem_singleton] at member; subst nv
        exact range2 _ (by simp [dedentRangeCode,RangeCode.inputs])) (by simp [dedentProtected]) _ (by simp)
    · exact local_inputs effect3 frame3 (show Inputs emitted [("$rangeEnd242",u64 available)] from by
        intro nv member; simp only [List.mem_singleton] at member; subst nv
        exact range2 _ (by simp [dedentRangeCode,RangeCode.inputs])) (by simp [dedentProtected]) _ (by simp)
  exact ⟨t,p1.trans (p2.trans p3),todo3,ctx3,read_stack_move (ReadEffect.localUpdate effect3) stack2,
    local_inputs effect3 frame3 held2 (by simp [indentHeld,dedentProtected]),finalRange,
    ⟨by have := credit2.1; split <;> omega,credit2.2⟩⟩

#print axioms dedent_body_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
