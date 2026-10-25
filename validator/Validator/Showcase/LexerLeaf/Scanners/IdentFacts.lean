import Validator.Showcase.LexerLeaf.Scanners.IdentLocals
import Validator.Showcase.FragmentV1Rules.CallEval

/-!
[inferred] Identifier cursor facts and the checked increment and annotations.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounds at each frozen check.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {start limit cursor : Nat}

def IdentFrame (a : EntryInput) (start limit : Nat) (c : Config) (cursor : Nat) : Prop :=
  Source a c ∧ c.frame.bindings.map (·.decl) = LaserFragment.fn_945.locals ∧
  CellDistinct c.frame ∧ Live c ∧ Inputs c (identEnv start limit cursor)

theorem IdentFrame.source (h : IdentFrame a start limit c cursor) : Source a c := h.1
theorem IdentFrame.shape (h : IdentFrame a start limit c cursor) : c.frame.bindings.map (·.decl) = LaserFragment.fn_945.locals := h.2.1
theorem IdentFrame.distinct (h : IdentFrame a start limit c cursor) : CellDistinct c.frame := h.2.2.1
theorem IdentFrame.live (h : IdentFrame a start limit c cursor) : Live c := h.2.2.2.1
theorem IdentFrame.inputs (h : IdentFrame a start limit c cursor) : Inputs c (identEnv start limit cursor) := h.2.2.2.2

 theorem ident_input_cursor (h : Inputs c (identEnv start limit cursor)) :
    c.frame.read c.state "i@857" = .ok (u64 cursor) := h ("i@857",u64 cursor) (by simp [identEnv])

 theorem ident_frame_of_alloc (h : IdentFrame a start limit c cursor) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers)
    (effect : AllocReadEffect ["start@811","limit@824"] c.frame c.state t.state)
    (input : t.frame.read t.state "i@857" = .ok (u64 next)) : IdentFrame a start limit t next := by
  refine ⟨source_of_alloc h.source frame effect,by simpa only [frame] using h.shape,
    by simpa only [CellDistinct,frame] using h.distinct,h.live.of_alloc frame callers effect,?_⟩
  intro pair hp
  simp only [identEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl | rfl | rfl
  · rw [frame,effect.params _ (by simp)]
    exact h.inputs _ (by simp [identEnv])
  · rw [frame,effect.params _ (by simp)]
    exact h.inputs _ (by simp [identEnv])
  · exact input

 theorem ident_exec_sound (c : Config) (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_945.locals)
    (distinct : CellDistinct c.frame) (source : Source a c) (live : Live c)
    (agree : Agrees c.frame c.state env)
    (run : identExec a c.state.mem env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      AllocReadEffect ["start@811","limit@824"] c.frame c.state t.state ∧
      Agrees t.frame t.state env' ∧ ExitStack flow c t :=
  at_read_exec_sound c shape distinct source agree live.bounds live.fresh live.rank live.ranks run

private theorem ident_invariants_symbolic (a : EntryInput) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    clauses (identEnv start limit cursor) (sourceLengths a) identAnnCode.invariants = .ok none := by
  have hbound : limit ≤ a.n+64 := by omega
  simp (disch := omega) [identAnnCode,identEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
    List.find?,unsigned_le,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    u64,Width.bits,Nat.mod_eq_of_lt,hc,hbound]

private theorem ident_rankchecks_symbolic (a : EntryInput) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    clauses (identEnv start limit cursor) (sourceLengths a) identAnnCode.rankChecks = .ok none := by
  simp (disch := omega) [identAnnCode,identEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
    List.find?,safe_size_sub,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64,Width.bits]

private theorem ident_rank_symbolic (a : EntryInput) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    Symbolic.eval (identEnv start limit cursor) (sourceLengths a) identAnnCode.rank =
      .ok (u64 (limit-cursor)) := by
  simp (disch := omega) [identAnnCode,identEnv,Symbolic.eval,Symbolic.read,List.find?,unsigned_sub,
    ofNat64_sub,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64]
  exact ofNat64_sub limit cursor (by omega) hc

 theorem ident_invariants (h : IdentFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    checkClauses c.frame c.state identAnnCode.invariants = .ok none :=
  clauses_sound (agrees_of_inputs h.inputs) (source_lengths h.source) _ none
    (ident_invariants_symbolic a start limit cursor h.source.1.1.1 hc hl)

 theorem ident_rankchecks (h : IdentFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    checkClauses c.frame c.state identAnnCode.rankChecks = .ok none :=
  clauses_sound (agrees_of_inputs h.inputs) (source_lengths h.source) _ none
    (ident_rankchecks_symbolic a start limit cursor h.source.1.1.1 hc hl)

 theorem ident_rank_value (h : IdentFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    FragmentV1.eval c.frame c.state identAnnCode.rank = .ok (u64 (limit-cursor)) :=
  eval_sound (agrees_of_inputs h.inputs) (source_lengths h.source) _ _
    (ident_rank_symbolic a start limit cursor h.source.1.1.1 hc hl)

 theorem ident_rank_sign (f : Frame) : rankSign f identAnnCode.rank = .ok .unsigned := rfl

def identBodyEnv (start limit cursor : Nat) : Env :=
  [("i@857",u64 (cursor+1)),("$assignmentRhs64",u64 1),("$compoundPlace63",u64 cursor)] ++ identEnv start limit cursor

 theorem ident_body_exec (a : EntryInput) (m : Mem) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor < limit) (hl : limit ≤ a.n) :
    identExec a m (identEnv start limit cursor) identBodyCode = .ok (identBodyEnv start limit cursor,.normal) := by
  have hadd : BitVec.ofNat 64 cursor + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor+1) := (BitVec.ofNat_add cursor 1).symm
  have hsafe := safe_size_add cursor 1 (by omega)
  change execControl _ _ _ _ _ identBodyCode = _
  repeat' first
  | control_step
  | solve | simp (disch := omega) [*,identBodyEnv,identEnv,Symbolic.eval,Symbolic.read,List.find?,
      sourceLengths,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,Width.bits,u64,unsigned_add] <;>
      (first | rfl | constructor <;> rfl)

 theorem ident_body_cursor (start limit cursor : Nat) :
    Symbolic.read (identBodyEnv start limit cursor) "i@857" = .ok (u64 (cursor+1)) := rfl

end Validator.Showcase.FragmentV1.Lexer.Scanners
