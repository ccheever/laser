import SInline.RootEofLoop
import SInline.RootEofLast

-- @ref LLP 0002.003#118-s4-the-route — compose the literal EOF line increment, dedents and reserved final token.
namespace SInline.RootEofSuccess
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootPairedBlocks RootEofScalar
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem success (a : EntryInput) (s : LexState) (count consumed : Nat)
    (enabled : s.nref = 0) (line : s.line ≤ a.n) (lower : 1 ≤ count) (slots : count ≤ 5793) :
    Block a Eof.success RootEofCode.success (RootEofPair.Pair a s count consumed count)
      (RootEofPair.Pair a (Eof.emitted (led s) count) count consumed 0) := by
  let lineState := led s
  let dedentState := Eof.emitted lineState (count-1)
  have loop := RootEofLoop.replay a lineState count consumed enabled lower slots
  have kind := consequence (RootEofLast.kind a dedentState count consumed)
    (pre' := LoopPair a dedentState count consumed 1 count) (fun _ _ h => h.1) (fun _ _ h => h)
  have last := RootEofLast.replay a dedentState count consumed enabled
  have tail := seq (seq (cursor a lineState count consumed count)
    (seq loop kind at_stable at_stable) at_stable at_stable) last at_stable at_stable
  have whole := seq (lead a s count consumed count line) tail pair_stable at_stable
  have arithmetic : s.ntok+(count-1)+1 = s.ntok+count := by omega
  simpa only [Eof.success_shape,RootEofCode.success_shape,lineState,dedentState,Eof.emitted,led,arithmetic] using whole

theorem preparation (a : EntryInput) (s : LexState) (count consumed : Nat) :
    Block a Eof.preparation RootEofCode.preparation (RootEofPair.Pair a s count consumed count)
      (At a s count consumed count (Eof.preparedEnv a s count consumed) (Eof.inputs a s count consumed)) := by
  have block : Block a Eof.preparation RootEofCode.preparation
      (At a s count consumed count (Eof.inputs a s count consumed) (Eof.inputs a s count consumed))
      (At a s count consumed count (Eof.preparedEnv a s count consumed) (Eof.inputs a s count consumed)) := by
    apply execute (next := s) (Eof.preparation_exec a s count consumed)
      (show Symbolic.exec S4Shape.V2.shapeRoot.locals Eof.scalarKeep Symbolic.noLengths
        (Eof.inputs a s count consumed) RootEofCode.preparation = .ok (Eof.inputs a s count consumed,none) from rfl)
    all_goals first
      | exact fun _ _ h => ⟨h.bounded,h.credit⟩
      | simp [Eof.preparedEnv,Eof.inputs,LexState.values,Symbolic.read,Option.toExcept]
  exact consequence block (fun _ _ h => ⟨h,h.inputs,RootEofPair.inputs_variant h.paired h.inputs⟩) (fun _ _ h => h)

theorem eof (a : EntryInput) (s : LexState) (count consumed : Nat)
    (enabled : s.nref = 0) (line : s.line ≤ a.n) (lower : 1 ≤ count) (slots : count ≤ 5793) :
    Block a RootSplit.eof RootCode.eof (RootEofPair.Pair a s count consumed count)
      (RootEofPair.Pair a (Eof.emitted (led s) count) count consumed 0) := by
  have branch := consequence (success a s count consumed enabled line lower slots)
    (pre' := At a s count consumed count (Eof.preparedEnv a s count consumed) (Eof.inputs a s count consumed))
    (fun _ _ h => h.1) (fun _ _ h => h)
  have whole := ite_true (noF := Stmt.skip) (noV := Stmt.skip) (condF := Eof.test) (condV := RootEofCode.test)
    (preparation a s count consumed) branch pair_stable at_stable
    (by
      intro c d h
      simpa [enabled] using Eof.conditional_test a c s count consumed (agrees_of_inputs h.2.1) h.1.bounded.2.1)
    (by
      intro c d h
      have nref := h.2.2 ("s@5117.nref",u64 s.nref) (by simp [Eof.inputs,LexState.values])
      simp [RootEofCode.test_shape,evalBool,eval,nref,enabled,u64,unsigned_eq,Value.asBool,
        Bind.bind,Except.bind,Pure.pure,Except.pure])
  simpa only [Eof.eof_shape,RootEofCode.eof_shape] using whole

#print axioms success
#print axioms eof
end SInline.RootEofSuccess
