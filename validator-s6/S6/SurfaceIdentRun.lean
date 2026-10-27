import S6.SurfaceControl

-- @ref LLP 0002.003#4-sequence-gates-and-cost — transfer a finite IR loop history to source completion.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface
open Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
open Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {ir : Config} {start limit cursor : Nat}

theorem ident_body_exec (source : Source a ir) (hc : cursor ≤ a.n) :
    ErasedExec layouts predicates identBody (identContext a ir.state start limit cursor) .normal
      (identContext a ir.state start limit (cursor+1)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  apply ErasedExec.addAssign (fuel := 1) (dst := .local "i")
    (x := Val.nat .size cursor) (y := Val.nat .size 1) (v := Val.nat .size (cursor+1))
  · rfl
  · rfl
  · rfl
  · rw [size_add_range cursor 1 (by omega) (by decide)]
    simp [IntTy.max,show cursor+1 ≤ 9007199254740991 by omega]
  · rfl
  · exact .nil

def identEntry (a : EntryInput) (s : State) (start limit : Nat) : Surface.Context :=
  ⟨[("start",Val.nat .size start),("limit",Val.nat .size limit)], [sourceBuffer a], heapView s,[]⟩

theorem ident_source_completion (source : Source a ir)
    (hl : limit ≤ a.n) (hc : cursor ≤ limit)
    (history : Prefix (fun i => identAdmit a ir.state.mem i limit) start cursor)
    (stop : identAdmit a ir.state.mem cursor limit = false) :
    ErasedExec layouts predicates identEnd.body (identEntry a ir.state start limit)
      (.returned (Val.nat .size cursor)) (identContext a ir.state start limit cursor) := by
  apply ErasedExec.letMut (fuel := 1) (v := Val.nat .size start) (by rfl)
  change ErasedExec layouts predicates
    [.loop identCondition identInvariant identRank identBody,.result (.var "i")]
    (identContext a ir.state start limit start) _ _
  apply structured_while_prefix (fun i => identAdmit a ir.state.mem i limit)
    (identContext a ir.state start limit) history
  · intro i positive
    have gap : i < limit := by
      have h := positive
      simp only [identAdmit,Bool.and_eq_true,decide_eq_true_eq] at h
      exact h.1
    exact (ident_condition_eval source (by omega) hl 0).trans (by rw [positive])
  · intro i positive
    have gap : i < limit := by
      have h := positive
      simp only [identAdmit,Bool.and_eq_true,decide_eq_true_eq] at h
      exact h.1
    exact ident_body_exec source (by omega)
  · apply ErasedExec.loopFalse (fuel := 40)
    · exact (ident_condition_eval source hc hl 0).trans (by rw [stop])
    · exact ErasedExec.result (fuel := 1) (by rfl)

#print axioms ident_source_completion
end S6.Pilot
