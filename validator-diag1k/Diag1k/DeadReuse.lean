import SDscan.Split.Quote.SourceChecks
import SDscan.Split.InlineIdent.Replay.WordLookup

-- @ref LLP 0010.002#2-choices — reuse the already-checked source decoding instead of deciding it twice.
namespace Diag1k.DeadReuse
open Validator SDscan SDscan.Split
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem before_two : before (2 : Fin 4) = imageAt (2 : Fin 5) := by
  unfold before
  apply congrArg imageAt
  decide

theorem source_word (i : Nat) (bound : i < 6105) :
    (before 2).words[i]! = WordTransport.wordAt 2 i := by
  rw [before_two]
  exact InlineIdent.replay_image_word 2 i bound

theorem decoded (i : Nat) (bound : i < 4359) :
    Arm64.decode (WordTransport.wordAt 2 i) = some (Quote.Dead.code i) := by
  have h := (Quote.source_decode_reserved i bound).1
  rw [source_word i (by omega)] at h
  exact h

def remaining (i : Nat) : Bool :=
  let e := Quote.Dead.effects (Quote.Dead.code i)
  decide (e.1 &&& (127-Quote.Dead.live i) = 0) &&
  (Quote.Dead.next i).all (fun j => decide (j < 4359 ∧
    Quote.Dead.live j &&& (127-e.2) &&& (127-Quote.Dead.live i) = 0))

theorem check_eq (i : Nat) (bound : i < 4359) : Quote.Dead.check i = remaining i := by
  simp only [Quote.Dead.check,remaining,decoded i bound,decide_true,Bool.true_and]

def chunk (j : Nat) : Bool :=
  (List.range (min 64 (4359-64*j))).all (fun k => remaining (64*j+k))

theorem chunk_of (j : Nat) (h : chunk j = true) : Quote.Dead.chunk j = true := by
  unfold Quote.Dead.chunk
  apply List.all_eq_true.mpr
  intro k member
  have small := List.mem_range.mp member
  rw [check_eq (64*j+k) (by omega)]
  exact List.all_eq_true.mp h k member

def last : Prop := ∀ j : Fin 34, chunk (35+j.val) = true
def last_dec : Decidable last := by unfold last; infer_instance

def first : Prop := ∀ j : Fin 35, chunk j.val = true
def first_dec : Decidable first := by unfold first; infer_instance

#print axioms decoded
#print axioms chunk_of
end Diag1k.DeadReuse
