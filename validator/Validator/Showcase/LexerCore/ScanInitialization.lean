import Validator.Showcase.LexerCore.ScanSyntax
import Validator.Showcase.LexerCore.ScanResources
import Validator.Showcase.LexerCore.StateFacts

/-!
[inferred] The outer invariant is established by the frozen function's actual
first two assignments, for every contractual frame allocation and live caller.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked initialization before loop composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
set_option maxRecDepth 4096

 theorem initialization_checked (a : EntryInput) (c : Config) (s : LexState)
    (start finish available : Nat) (frameReady : FrameReady LaserFragment.fn_934 c)
    (ready : ScanReady a c s start finish available)
    (inputs : Inputs c (s.values "s@1319" ++ [("start@1300", u64 start),
      ("end@1289", u64 finish), ("bad_col@1360", u32 1)])) :
    ∃ t, Checked lexerS3 a initialization c .normal [] t ∧
      t.frame = c.frame ∧
      LocalEffect c.frame (LaserFragment.fn_934.params.flatMap paramNames) c.state t.state ∧
      ScanInvariant a t s s start finish start available := by
  let env := s.values "s@1319" ++ [("start@1300", u64 start),
    ("end@1289", u64 finish), ("bad_col@1360", u32 1)]
  let env' := ("i@1393", u64 start) :: ("$initializer0", u64 start) :: env
  have executed : Symbolic.exec LaserFragment.fn_934.locals
      (LaserFragment.fn_934.params.flatMap paramNames) Symbolic.noLengths env initialization =
      .ok (env', none) := by
    rw [initialization_shape]
    simp [Symbolic.exec, Symbolic.eval, Symbolic.read, env, env', LexState.values,
      LaserFragment.fn_934, paramNames, u64, Ty.accepts, Width.bits, Option.toExcept,
      Bind.bind, Except.bind, Pure.pure, Except.pure, BEq.beq, instBEqWidth.beq]
  obtain ⟨t, checked, frame, effect, agree⟩ := Symbolic.exec_sound lexerS3 a initialization c
    frameReady.2.2.1 frameReady.2.2.2.1 (agrees_of_inputs inputs)
    (Symbolic.noLengths_sound c.frame c.state) executed
  refine ⟨t, checked, frame, effect, scan_invariant_initial a t s start finish available
    (scanReady_of_local ready frame effect) ?_ ?_⟩
  · apply inputs_of_agrees agree
    simp [env', env, LexState.values, Symbolic.read, Option.toExcept]
  · apply inputs_of_agrees agree
    simp [env', env, LexState.values, Symbolic.read, Option.toExcept]

#print axioms initialization_checked
end Validator.Showcase.FragmentV1.Lexer.Scan
