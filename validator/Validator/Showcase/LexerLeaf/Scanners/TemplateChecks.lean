import Validator.Showcase.LexerLeaf.Scanners.TemplatePathFacts

/-!
[inferred] Outer loop annotations have small checked expression certificates.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual template invariants and rank guards.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
theorem template_add_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a)
      (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))) = .ok (u64 (limit+1)) := by
  change (do let x ← Symbolic.read (quoteEnv start limit scratch frames cursor) "limit@1463"
             let y ← pure (Value.bits .w64 1)
             evalBinary .add .unsigned x y) = _
  have hr : Symbolic.read (quoteEnv start limit scratch frames cursor) "limit@1463" = .ok (u64 limit) := rfl
  rw [hr]
  exact size_add_one limit

theorem template_safe_add_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (bound : limit+1 ≤ 9007199254740991) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a)
      (.safe .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)) 0 9007199254740991) = .ok (.bool true) := by
  change (do let x ← Symbolic.read (quoteEnv start limit scratch frames cursor) "limit@1463"
             let y ← pure (Value.bits .w64 1)
             pure (Value.bool (← safeResult .add .unsigned x y 0 9007199254740991))) = _
  have hr : Symbolic.read (quoteEnv start limit scratch frames cursor) "limit@1463" = .ok (u64 limit) := rfl
  rw [hr]
  simpa only [u64,Bind.bind,Except.bind,Pure.pure,Except.pure] using
    eval_bool_of_ok (size_safe_add_one limit bound)

theorem template_le_cursor_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a)
      (.binary .le .unsigned (.local "i@1597") (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)))) = .ok (.bool true) :=
  expr_binary (x := u64 cursor) (y := u64 (limit+1)) rfl
    (template_add_symbolic a start limit scratch frames cursor) (size_le_true cursor (limit+1) (by omega) (by omega) hc)

theorem template_le_length_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a)
      (.binary .le .unsigned (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))) (.len "b")) = .ok (.bool true) :=
  expr_binary (x := u64 (limit+1)) (y := u64 (a.n+64))
    (template_add_symbolic a start limit scratch frames cursor) rfl
    (size_le_true (limit+1) (a.n+64) (by omega) (by omega) (by omega))

theorem template_safe_sub_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a)
      (.safe .sub .unsigned (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))) (.local "i@1597") 0 9007199254740991) = .ok (.bool true) :=
  expr_safe (x := u64 (limit+1)) (y := u64 cursor)
    (template_add_symbolic a start limit scratch frames cursor) rfl (safe_size_sub (limit+1) cursor hc (by omega))

theorem template_limit_sub_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hs : start ≤ limit) (hl : limit ≤ a.n) (hn : a.n ≤ 16777214) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a)
      (.binary .sub .unsigned (.local "limit@1463") (.local "start@1450")) = .ok (u64 (limit-start)) :=
  expr_binary (x := u64 limit) (y := u64 start) rfl rfl (size_sub_eval limit start (by omega) hs)

theorem template_safe_limit_sub_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hs : start ≤ limit) (hl : limit ≤ a.n) (hn : a.n ≤ 16777214) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a)
      (.safe .sub .unsigned (.local "limit@1463") (.local "start@1450") 0 9007199254740991) = .ok (.bool true) :=
  expr_safe (x := u64 limit) (y := u64 start) rfl rfl (safe_size_sub limit start hs (by omega))

theorem template_frames_ge_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hp : 1 ≤ frames) (hf : frames ≤ limit-start) (hl : limit ≤ a.n) (hn : a.n ≤ 16777214) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a)
      (.binary .ge .unsigned (.local "frames@1544") (.lit (.bits .w64 1))) = .ok (.bool true) := by
  apply expr_binary (x := u64 frames) (y := .bits .w64 1) rfl rfl
  simp (disch := omega) [unsigned_ge,u64,Width.bits,Nat.mod_eq_of_lt,hp]

theorem template_frames_le_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hs : start ≤ limit) (hf : frames ≤ limit-start) (hl : limit ≤ a.n) (hn : a.n ≤ 16777214) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a)
      (.binary .le .unsigned (.local "frames@1544") (.binary .sub .unsigned (.local "limit@1463") (.local "start@1450"))) = .ok (.bool true) :=
  expr_binary (x := u64 frames) (y := u64 (limit-start)) rfl
    (template_limit_sub_symbolic a start limit scratch frames cursor hs hl hn)
    (size_le_true frames (limit-start) (by omega) (by omega) hf)

theorem template_invariants_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n)
    (hs : start ≤ limit) (hp : 1 ≤ frames) (hf : frames ≤ limit-start) :
    clauses (quoteEnv start limit scratch frames cursor) (templateLengths a) templateAnnCode.invariants = .ok none := by
  apply clauses_cons_true
  · exact (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (by rfl)) (template_safe_add_symbolic a start limit scratch frames cursor (by omega)))) (expr_or (x := false) (y := true) (expr_not (x := true) (template_le_cursor_symbolic a start limit scratch frames cursor hn hc hl)) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (by rfl)) (template_safe_add_symbolic a start limit scratch frames cursor (by omega))) (by rfl))))
  apply clauses_cons_true
  · exact (expr_and (x := true) (y := true) (template_le_cursor_symbolic a start limit scratch frames cursor hn hc hl) (template_le_length_symbolic a start limit scratch frames cursor hn hc hl))
  apply clauses_cons_true
  · exact (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (by rfl)) (expr_or (x := false) (y := true) (expr_not (x := true) (template_frames_ge_symbolic a start limit scratch frames cursor hp hf hl hn)) (expr_and (x := true) (y := true) (by rfl) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (by rfl)) (template_safe_limit_sub_symbolic a start limit scratch frames cursor hs hl hn)))))
  apply clauses_cons_true
  · exact (expr_and (x := true) (y := true) (template_frames_ge_symbolic a start limit scratch frames cursor hp hf hl hn) (template_frames_le_symbolic a start limit scratch frames cursor hs hf hl hn))
  rfl

theorem template_rankchecks_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n)
    (hs : start ≤ limit) (hp : 1 ≤ frames) (hf : frames ≤ limit-start) :
    clauses (quoteEnv start limit scratch frames cursor) (templateLengths a) templateAnnCode.rankChecks = .ok none := by
  apply clauses_cons_true
  · exact (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (expr_and (x := true) (y := true) (by rfl) (by rfl)) (template_safe_add_symbolic a start limit scratch frames cursor (by omega))) (by rfl)) (template_safe_sub_symbolic a start limit scratch frames cursor hn hc hl))
  rfl

theorem template_rank_symbolic (a : EntryInput) (start limit scratch frames cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    Symbolic.eval (quoteEnv start limit scratch frames cursor) (templateLengths a) templateAnnCode.rank =
      .ok (u64 (limit+1-cursor)) := by
  have ha := template_add_symbolic a start limit scratch frames cursor
  change (do let x ← Symbolic.eval _ _ (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)))
             let y ← Symbolic.read (quoteEnv start limit scratch frames cursor) "i@1597"
             evalBinary .sub .unsigned x y) = _
  rw [ha]
  have hr : Symbolic.read (quoteEnv start limit scratch frames cursor) "i@1597" = .ok (u64 cursor) := rfl
  rw [hr]
  exact size_sub_eval (limit+1) cursor (by omega) hc


variable {a : EntryInput} {c : Config} {start limit scratch frames cursor : Nat}

theorem template_invariants (source : Source a c) (tokens : Tokens a c)
    (input : Inputs c (quoteEnv start limit scratch frames cursor))
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) (hs : start ≤ limit) (hp : 1 ≤ frames) (hf : frames ≤ limit-start) :
    checkClauses c.frame c.state templateAnnCode.invariants = .ok none :=
  clauses_sound (agrees_of_inputs input) (template_lengths source tokens) _ none
    (template_invariants_symbolic a start limit scratch frames cursor source.1.1.1 hc hl hs hp hf)

theorem template_rankchecks (source : Source a c) (tokens : Tokens a c)
    (input : Inputs c (quoteEnv start limit scratch frames cursor))
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) (hs : start ≤ limit) (hp : 1 ≤ frames) (hf : frames ≤ limit-start) :
    checkClauses c.frame c.state templateAnnCode.rankChecks = .ok none :=
  clauses_sound (agrees_of_inputs input) (template_lengths source tokens) _ none
    (template_rankchecks_symbolic a start limit scratch frames cursor source.1.1.1 hc hl hs hp hf)

theorem template_rank_value (source : Source a c) (tokens : Tokens a c)
    (input : Inputs c (quoteEnv start limit scratch frames cursor)) (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    FragmentV1.eval c.frame c.state templateAnnCode.rank = .ok (u64 (limit+1-cursor)) :=
  eval_sound (agrees_of_inputs input) (template_lengths source tokens) _ _
    (template_rank_symbolic a start limit scratch frames cursor source.1.1.1 hc hl)

#print axioms template_invariants
end Validator.Showcase.FragmentV1.Lexer.Scanners
