import S4Shape.V2.Prep.RootIndentFinishCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover push/pop structural emissions under their actual indentation continuation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false

theorem root_indent_emit_covered (a : EntryInput) (helpers : HelperSummaries a) (c : Config) (rest : List Task)
    (s : LexState) (pre : RootPre a entry) (source : RootSourceAt entry c) (count kind begin finish col available : Nat)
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
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧ RootCoveredPath a entry c t := by
  dsimp only
  let used := if s.nref = 0 then 1 else 0
  let stmt : Stmt := .call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
    .value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site
  let base := {c with todo := rest}
  have live := current.2.1
  have buffers := current.1
  have startEq : {base with todo := .stmt stmt :: base.todo} = c := Split.restore_todo todo
  obtain ⟨t,checked,effect,afterInputs,afterPrefix,afterCredit,readOther,covered⟩ := root_emit_call_covered pre base s
    (by rw [startEq]; exact source) (RootSplit.Structural.current_todo current _) arguments credit kindBound ordered finishBound colLower colUpper space
  have frame : t.frame = c.frame := effect.1
  have callers : t.callers = c.callers := effect.2.1
  have afterLive := Split.live_after live effect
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
    afterTodo,afterCurrent,afterCredit,effect,readOther,by rwa [startEq] at covered⟩


#print axioms root_indent_emit_covered
end S4Shape.Callee
