import Validator.Showcase.LexerCore.RootIndentScan.EmitEffect
import Validator.Showcase.LexerCore.RootIndentScan.MemoryTransport

/-!
[inferred] Root structural emissions preserve the complete Current predicate
and every local except ntok, including the remaining loop counters.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reusable checked emission segment for push and dedent.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

 theorem root_emit_current (a : EntryInput) (helpers : HelperSummaries a) (c : Config) (rest : List Task)
    (s : LexState) (count kind begin finish col available : Nat)
    (arg0 arg1 arg2 arg3 : Name) (site : Site)
    (current : Current a c s count)
    (arguments : Inputs c [(arg0,u32 kind),(arg1,u64 begin),(arg2,u64 finish),(arg3,u64 col)])
    (credit : Credit a s.ntok available) (kindBound : kind ≤ 41) (ordered : begin ≤ finish)
    (finishBound : finish ≤ a.n) (colLower : 1 ≤ col) (colUpper : col+(finish-begin) ≤ a.n+1)
    (space : s.nref = 0 → 1 ≤ available)
    (todo : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
      .value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site) :: rest) :
    let used := if s.nref = 0 then 1 else 0
    ∃ t, Path a c t ∧ t.todo = rest ∧ Current a t {s with ntok := s.ntok+used} count ∧
      Credit a (s.ntok+used) (available-used) ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok used) ∧
      ∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name := by
  dsimp only
  let used := if s.nref = 0 then 1 else 0
  let stmt : Stmt := .call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
    .value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site
  let base := {c with todo := rest}
  have live := current.2.1
  have buffers := current.1
  obtain ⟨slots,bundle⟩ := root_state_bundle live
  obtain ⟨t,checked,afterLive,frame,callers,afterInputs,afterPrefix,afterCredit,record,stopped,state,calleeEffect⟩ :=
    root_emit_call_checked a helpers base slots s arg0 arg1 arg2 arg3 site kind begin finish col available
      (Split.live_todo live _) bundle current.2.2.2.2.1.append.1 arguments (root_tokens buffers)
      current.2.2.2.1 current.2.2.2.2.2.1 credit kindBound ordered finishBound colLower colUpper space
  have effect := root_emit_effect_restored a base t stopped slots s kind begin finish col used
    (Split.live_todo live _) bundle current.2.2.2.2.1.append.1 afterInputs frame callers state calleeEffect
  have readOther (name : Name) (other : name ≠ "s@5117.ntok") :
      t.frame.read t.state name = c.frame.read c.state name :=
    root_emit_read_preserved a base t stopped slots s kind begin finish col used
      (Split.live_todo live _) bundle current.2.2.2.2.1.append.1 afterInputs frame state calleeEffect name other
  have constants : Inputs t [("count@5214",u64 count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] := by
    intro nv member
    rw [readOther nv.1 (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl <;> simp)]
    exact current.2.2.2.2.1.append.2 nv member
  have newBuffers : RootBuffers a t :=
    ⟨context_of_immutable buffers.1 frame effect.2.2.2.2.2.1 checked.immutable,
      by simpa only [frame] using buffers.2⟩
  have usedBound : used ≤ available := by
    dsimp [used]
    split
    · exact space ‹s.nref = 0›
    · omega
  have limit : s.ntok+used ≤ 2*a.n+1 := by have := credit.1; omega
  have capacity : s.ntok+used ≤ a.tokenCapacity := by have := credit.2; omega
  have bounded : ({s with ntok := s.ntok+used} : LexState).Bounded a := by
    rcases current.2.2.2.1 with ⟨ht,hr,hd,hl,hb,hs,hf,hsecond⟩
    exact ⟨by change s.ntok+used ≤ a.tokenCapacity; exact capacity,hr,hd,hl,hb,hs,hf,hsecond⟩
  have refusals : RefusalPrefix a t s.nref := token_effect_refusals a base t s.ntok used s.nref
    buffers capacity effect current.2.2.2.2.2.2
  have afterCurrent : Current a t {s with ntok := s.ntok+used} count :=
    ⟨newBuffers,afterLive,callers.trans current.2.2.1,bounded,afterInputs.join constants,afterPrefix,refusals⟩
  have afterTodo : t.todo = rest := by cases checked.segment; assumption
  exact ⟨t,checked_path a c t stmt rest todo checked (effect.weaken (token_range_root a s.ntok used limit)),
    afterTodo,afterCurrent,afterCredit,effect,readOther⟩

#print axioms root_emit_current
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
