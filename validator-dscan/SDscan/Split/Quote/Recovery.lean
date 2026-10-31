import SDscan.Split.Quote.Refusal

/-! [inferred] The root caller restores x11 and x22, replaces flags from the
shared status, and writes x4 before the continuation at 761. This is the
concrete reason the exhaustion cursor and last-byte values may differ.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge continuation liveness on actual instructions.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Lean
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

syntax (name := quoteRecovery) "quote_recovery%" : term
open Meta Elab Term in
@[term_elab quoteRecovery] unsafe def elabQuoteRecovery : TermElab := fun _ _ => do
  return toExpr ((List.range 23).map fun j =>
    (Arm64.decode (WordTransport.wordAt 2 (738+j))).getD (.branch false 0))

def recovery : List Arm64.Instr := quote_recovery%

theorem recovery_pin : (recovery.zipIdx).all (fun pair =>
    decide (Arm64.decode ((before 2).words[738+pair.2]!) = some pair.1)) = true := by decide +kernel

theorem recovery_congr (s t : Arm64.State)
    (memory : s.mem = t.mem) (stack : s.sp = t.sp) (pc : s.pc = t.pc)
    (shared : ∀ r : Fin 31, r.val ∉ [4,8,11,22] → s.x r = t.x r)
    (status : s.mem.readLE (s.x 6+0x47e8) 8 = 5#64) :
    (execList recovery s).mem = (execList recovery t).mem ∧
    (execList recovery s).sp = (execList recovery t).sp ∧
    (execList recovery s).pc = (execList recovery t).pc ∧
    (execList recovery s).flags = (execList recovery t).flags ∧
    (∀ r : Fin 31, r.val ≠ 8 → (execList recovery s).x r = (execList recovery t).x r) := by
  have frame : s.x 6 = t.x 6 := shared 6 (by decide)
  have otherStatus : t.mem.readLE (t.x 6+0x47e8) 8 = 5#64 := by rw [←memory,←frame]; exact status
  simp +instances (maxSteps := 200000) [recovery,execList,
    exec_sub,stackOperand,condition0,Arm64.execMemory,Arm64.execLogical,Arm64.execMoveWide,
    Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,
    memory,frame,stack,pc,otherStatus,BitVec.ofNat_eq_ofNat]
  intro r eight
  have cases : r.val = 0 ∨ r.val = 1 ∨ r.val = 2 ∨ r.val = 3 ∨ r.val = 4 ∨ r.val = 5 ∨ r.val = 6 ∨ r.val = 7 ∨ r.val = 8 ∨ r.val = 9 ∨ r.val = 10 ∨ r.val = 11 ∨ r.val = 12 ∨ r.val = 13 ∨ r.val = 14 ∨ r.val = 15 ∨ r.val = 16 ∨ r.val = 17 ∨ r.val = 18 ∨ r.val = 19 ∨ r.val = 20 ∨ r.val = 21 ∨ r.val = 22 ∨ r.val = 23 ∨ r.val = 24 ∨ r.val = 25 ∨ r.val = 26 ∨ r.val = 27 ∨ r.val = 28 ∨ r.val = 29 ∨ r.val = 30 := by omega
  rcases cases with h | h | h | h | h | h | h | h | h | h | h | h | h | h | h | h |
    h | h | h | h | h | h | h | h | h | h | h | h | h | h | h
  all_goals simp [h] at eight ⊢
  all_goals apply shared r
  all_goals simp [h]

#print axioms recovery_congr
end SDscan.Split.Quote
