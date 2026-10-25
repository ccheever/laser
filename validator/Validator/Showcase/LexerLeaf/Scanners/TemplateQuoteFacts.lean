import Validator.Showcase.LexerLeaf.Scanners.TemplateLocals
import Validator.Showcase.LexerLeaf.Scanners.SourceSnapshot
import Validator.Showcase.FragmentV1Rules.ControlEval
import Validator.Showcase.FragmentV1Rules.ExprCertificates

/-!
[inferred] Quoted strings may escape to limit+1; their source snapshot is immutable.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked inner quote scan.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {start limit scratch frames cursor : Nat} {snapshot : Mem}

def quoteJump (a : EntryInput) (m : Mem) (cursor : Nat) : Nat := if byteAt a m cursor = 92 then 2 else 1

def quoteEnd (a : EntryInput) (m : Mem) (limit cursor : Nat) : Nat :=
  if h : cursor < limit ∧ byteAt a m cursor ≠ 34 then quoteEnd a m limit (cursor+quoteJump a m cursor) else cursor
termination_by limit+1-cursor
decreasing_by unfold quoteJump; split <;> omega

theorem quoteEnd_more (h : cursor < limit ∧ byteAt a snapshot cursor ≠ 34) :
    quoteEnd a snapshot limit cursor = quoteEnd a snapshot limit (cursor+quoteJump a snapshot cursor) := by
  rw [quoteEnd]
  simp [h.1,h.2]

theorem quoteEnd_stop (h : ¬ (cursor < limit ∧ byteAt a snapshot cursor ≠ 34)) :
    quoteEnd a snapshot limit cursor = cursor := by rw [quoteEnd]; simp only [h,↓reduceDIte]

def quoteProtected : List Name := ["start@1450","limit@1463","scratch@1476","frames@1544"]

def quoteEnv (start limit scratch frames cursor : Nat) : Env :=
  [("start@1450",u64 start),("limit@1463",u64 limit),("scratch@1476",u64 scratch),
    ("frames@1544",u64 frames),("i@1597",u64 cursor)]

def QuoteFrame (a : EntryInput) (snapshot : Mem) (start limit scratch frames : Nat) (c : Config) (cursor : Nat) : Prop :=
  Source a c ∧ c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals ∧ CellDistinct c.frame ∧ Live c ∧
  Inputs c (quoteEnv start limit scratch frames cursor) ∧ SourceSame a snapshot c.state.mem

theorem QuoteFrame.source (h : QuoteFrame a snapshot start limit scratch frames c cursor) : Source a c := h.1
theorem QuoteFrame.shape (h : QuoteFrame a snapshot start limit scratch frames c cursor) : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals := h.2.1
theorem QuoteFrame.distinct (h : QuoteFrame a snapshot start limit scratch frames c cursor) : CellDistinct c.frame := h.2.2.1
theorem QuoteFrame.live (h : QuoteFrame a snapshot start limit scratch frames c cursor) : Live c := h.2.2.2.1
theorem QuoteFrame.inputs (h : QuoteFrame a snapshot start limit scratch frames c cursor) : Inputs c (quoteEnv start limit scratch frames cursor) := h.2.2.2.2.1
theorem QuoteFrame.same (h : QuoteFrame a snapshot start limit scratch frames c cursor) : SourceSame a snapshot c.state.mem := h.2.2.2.2.2

def quoteAtom (a : EntryInput) (snapshot : Mem) :=
  controlReadAtom LaserFragment.fn_947.locals quoteProtected (sourceLengths a) (byteFetch "b" a.source (a.n+64) snapshot)

def quoteExec (a : EntryInput) (snapshot : Mem) (env : Env) (stmt : Stmt) :=
  execControl (quoteAtom a snapshot) LaserFragment.fn_947.locals quoteProtected (sourceLengths a) env stmt

theorem quote_exec_sound (facts : QuoteFrame a snapshot start limit scratch frames c cursor)
    (agree : Agrees c.frame c.state env) (run : quoteExec a snapshot env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      ReadEffect quoteProtected c.frame c.state t.state ∧ Agrees t.frame t.state env' ∧ ExitStack flow c t :=
  execControlRead_sound lexerS3 a stmt c facts.shape facts.distinct agree (source_lengths facts.source)
    (source_fetch_snapshot facts.source facts.same) run

theorem quote_frame_of_read (h : QuoteFrame a snapshot start limit scratch frames c cursor)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : ReadEffect quoteProtected c.frame c.state t.state)
    (input : t.frame.read t.state "i@1597" = .ok (u64 next)) : QuoteFrame a snapshot start limit scratch frames t next := by
  have params := (AllocReadEffect.of_read effect).params
  refine ⟨source_of_read h.source frame effect,by simpa only [frame] using h.shape,
    by simpa only [CellDistinct,frame] using h.distinct,h.live.of_alloc frame callers (AllocReadEffect.of_read effect),?_,?_⟩
  · intro pair hp
    simp only [quoteEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with rfl | rfl | rfl | rfl | rfl
    · rw [frame,params "start@1450" (by simp [quoteProtected])]; exact h.inputs ("start@1450",u64 start) (by simp [quoteEnv])
    · rw [frame,params "limit@1463" (by simp [quoteProtected])]; exact h.inputs ("limit@1463",u64 limit) (by simp [quoteEnv])
    · rw [frame,params "scratch@1476" (by simp [quoteProtected])]; exact h.inputs ("scratch@1476",u64 scratch) (by simp [quoteEnv])
    · rw [frame,params "frames@1544" (by simp [quoteProtected])]; exact h.inputs ("frames@1544",u64 frames) (by simp [quoteEnv])
    · exact input
  · have hm : t.state.mem = c.state.mem := effect.1.2.1
    simpa only [hm] using h.same

theorem quote_cursor (h : QuoteFrame a snapshot start limit scratch frames c cursor) :
    c.frame.read c.state "i@1597" = .ok (u64 cursor) := h.inputs ("i@1597",u64 cursor) (by simp [quoteEnv])

private theorem quote_add_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (sourceLengths a)
      (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))) = .ok (u64 (limit+1)) := by
  change (do let x ← Symbolic.read (quoteEnv start limit scratch frames cursor) "limit@1463"
             let y ← pure (Value.bits .w64 1)
             evalBinary .add .unsigned x y) = _
  have hr : Symbolic.read (quoteEnv start limit scratch frames cursor) "limit@1463" = .ok (u64 limit) := rfl
  rw [hr]
  exact size_add_one limit

private theorem quote_safe_add_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (bound : limit+1 ≤ 9007199254740991) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (sourceLengths a)
      (.safe .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)) 0 9007199254740991) = .ok (.bool true) := by
  change (do let x ← Symbolic.read (quoteEnv start limit scratch frames cursor) "limit@1463"
             let y ← pure (Value.bits .w64 1)
             pure (Value.bool (← safeResult .add .unsigned x y 0 9007199254740991))) = _
  have hr : Symbolic.read (quoteEnv start limit scratch frames cursor) "limit@1463" = .ok (u64 limit) := rfl
  rw [hr]
  simpa only [u64,Bind.bind,Except.bind,Pure.pure,Except.pure] using
    eval_bool_of_ok (size_safe_add_one limit bound)

private theorem quote_le_cursor_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (sourceLengths a)
      (.binary .le .unsigned (.local "i@1597") (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)))) = .ok (.bool true) :=
  expr_binary (x := u64 cursor) (y := u64 (limit+1)) rfl
    (quote_add_symbolic a start limit scratch frames cursor) (size_le_true cursor (limit+1) (by omega) (by omega) hc)

private theorem quote_le_length_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (sourceLengths a)
      (.binary .le .unsigned (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))) (.len "b")) = .ok (.bool true) :=
  expr_binary (x := u64 (limit+1)) (y := u64 (a.n+64))
    (quote_add_symbolic a start limit scratch frames cursor) rfl
    (size_le_true (limit+1) (a.n+64) (by omega) (by omega) (by omega))

private theorem quote_safe_sub_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (sourceLengths a)
      (.safe .sub .unsigned (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))) (.local "i@1597") 0 9007199254740991) = .ok (.bool true) :=
  expr_safe (x := u64 (limit+1)) (y := u64 cursor)
    (quote_add_symbolic a start limit scratch frames cursor) rfl (safe_size_sub (limit+1) cursor hc (by omega))

private theorem quote_invariants_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    clauses (quoteEnv start limit scratch frames cursor) (sourceLengths a) templateQuoteAnnCode.invariants = .ok none := by
  change clauses _ _ _ = _
  apply clauses_cons_true
  · exact (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (by rfl)) (quote_safe_add_symbolic a start limit scratch frames cursor (by omega)))) (expr_or (x := false) (y := true) (expr_not (x := true) (quote_le_cursor_symbolic a start limit scratch frames cursor hn hc hl)) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (by rfl)) (quote_safe_add_symbolic a start limit scratch frames cursor (by omega))) (by rfl))))
  apply clauses_cons_true
  · exact (expr_and (x := true) (y := true) (quote_le_cursor_symbolic a start limit scratch frames cursor hn hc hl) (quote_le_length_symbolic a start limit scratch frames cursor hn hc hl))
  rfl

private theorem quote_rankchecks_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    clauses (quoteEnv start limit scratch frames cursor) (sourceLengths a) templateQuoteAnnCode.rankChecks = .ok none := by
  change clauses _ _ _ = _
  apply clauses_cons_true
  · exact (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (by rfl)) (quote_safe_add_symbolic a start limit scratch frames cursor (by omega))) (by rfl)) (quote_safe_sub_symbolic a start limit scratch frames cursor hn hc hl))
  rfl

private theorem quote_rank_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (sourceLengths a) templateQuoteAnnCode.rank =
      .ok (u64 (limit+1-cursor)) := by
  have ha := quote_add_symbolic a start limit scratch frames cursor
  change (do let x ← Symbolic.eval _ _ (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)))
             let y ← Symbolic.read (quoteEnv start limit scratch frames cursor) "i@1597"
             evalBinary .sub .unsigned x y) = _
  rw [ha]
  have hr : Symbolic.read (quoteEnv start limit scratch frames cursor) "i@1597" = .ok (u64 cursor) := rfl
  rw [hr]
  exact size_sub_eval (limit+1) cursor (by omega) hc

theorem quote_invariants (h : QuoteFrame a snapshot start limit scratch frames c cursor) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    checkClauses c.frame c.state templateQuoteAnnCode.invariants = .ok none :=
  clauses_sound (agrees_of_inputs h.inputs) (source_lengths h.source) _ none
    (quote_invariants_symbolic a start limit scratch frames cursor h.source.1.1.1 hc hl)

theorem quote_rankchecks (h : QuoteFrame a snapshot start limit scratch frames c cursor) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    checkClauses c.frame c.state templateQuoteAnnCode.rankChecks = .ok none :=
  clauses_sound (agrees_of_inputs h.inputs) (source_lengths h.source) _ none
    (quote_rankchecks_symbolic a start limit scratch frames cursor h.source.1.1.1 hc hl)

theorem quote_rank_value (h : QuoteFrame a snapshot start limit scratch frames c cursor) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    FragmentV1.eval c.frame c.state templateQuoteAnnCode.rank = .ok (u64 (limit+1-cursor)) :=
  eval_sound (agrees_of_inputs h.inputs) (source_lengths h.source) _ _
    (quote_rank_symbolic a start limit scratch frames cursor h.source.1.1.1 hc hl)

theorem quote_rank_sign (f : Frame) : rankSign f templateQuoteAnnCode.rank = .ok .unsigned := rfl

macro "quote_finish" : tactic => `(tactic| (
  refine ⟨_,(by
    change execControl _ _ _ _ _ templateQuotePrepCode = _
    repeat' first
    | control_step
    | solve | simp (disch := omega) [*,quoteEnv,quoteProtected,quoteAtom,controlReadAtom,Symbolic.eval,Symbolic.read,List.find?,
        sourceLengths,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
        Width.bits,u64,byteFetch,bits_beq,unsigned_eq,unsigned_lt,Nat.mod_eq_of_lt] <;>
        (first | rfl | constructor <;> rfl)),?_,?_⟩
  · simp [*,byteAt,quoteEnv,Symbolic.read,List.find?,Option.toExcept,u64]
  · simp [quoteEnv,Symbolic.read,List.find?,Option.toExcept,u64]))

theorem quote_prep (a : EntryInput) (snapshot : Mem) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    ∃ env, quoteExec a snapshot (quoteEnv start limit scratch frames cursor) templateQuotePrepCode = .ok (env,.normal) ∧
      Symbolic.read env "$shortCircuitResult89" = .ok (.bool (decide (cursor < limit ∧ byteAt a snapshot cursor ≠ 34))) ∧
      Symbolic.read env "i@1597" = .ok (u64 cursor) := by
  have hi : cursor < a.n+64 := by omega
  by_cases hg : cursor < limit
  · by_cases hb : (snapshot (a.source+BitVec.ofNat 64 cursor)).toNat = 34
    · quote_finish
    · quote_finish
  · quote_finish

macro "quote_body_finish" : tactic => `(tactic| (
  refine ⟨_,(by
    change execControl _ _ _ _ _ templateQuoteBodyCode = _
    repeat' first
    | control_step
    | solve | simp (disch := omega) [*,quoteEnv,quoteProtected,quoteAtom,controlReadAtom,Symbolic.eval,Symbolic.read,List.find?,
        sourceLengths,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
        Width.bits,u64,byteFetch,bits_beq,unsigned_eq,unsigned_lt,unsigned_add,Nat.mod_eq_of_lt] <;>
        (first | rfl | constructor <;> rfl)),?_⟩
  simp [*,quoteJump,byteAt,quoteEnv,Symbolic.read,List.find?,Option.toExcept,u64]))

theorem quote_body_exec (a : EntryInput) (snapshot : Mem) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor < limit) (hl : limit ≤ a.n) :
    ∃ env, quoteExec a snapshot (quoteEnv start limit scratch frames cursor) templateQuoteBodyCode = .ok (env,.normal) ∧
      Symbolic.read env "i@1597" = .ok (u64 (cursor+quoteJump a snapshot cursor)) := by
  have hi : cursor < a.n+64 := by omega
  have ha1 : BitVec.ofNat 64 cursor + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor+1) := (BitVec.ofNat_add cursor 1).symm
  have ha2 : BitVec.ofNat 64 cursor + BitVec.ofNat 64 2 = BitVec.ofNat 64 (cursor+2) := (BitVec.ofNat_add cursor 2).symm
  have hf1 := safe_size_add cursor 1 (by omega)
  have hf2 := safe_size_add cursor 2 (by omega)
  by_cases he : (snapshot (a.source+BitVec.ofNat 64 cursor)).toNat = 92
  · quote_body_finish
  · quote_body_finish

#print axioms quote_body_exec
end Validator.Showcase.FragmentV1.Lexer.Scanners
