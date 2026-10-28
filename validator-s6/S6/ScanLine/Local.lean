import S6.ScanLine.State
import S6.ScanLine.Prefix
import Validator.Showcase.LexerCore.ScanContinue

/-!
[inferred] Shared local updates retain all inout observations. This one adapter
serves every cursor, kind, exponent and quoted-loop update.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared effects, without branch relations.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
variable {c t : Config} {frame : Frame} {ir : State} {context : Surface.Context}
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem scalarized_set_other (different : n ≠ ((name.splitOn "@").head?).getD name) :
    scalarizedValue (context.set n v) name = scalarizedValue context name := by
  dsimp only [scalarizedValue]
  rw [read_set_other context n _ v (Ne.symm different)]

theorem scan_inout_roots (member : param ∈ scanLineFn.params) (isInout : param = .inout names)
    (nameMember : name ∈ names) :
    ((name.splitOn "@").head?).getD name = "s" ∨
      ((name.splitOn "@").head?).getD name = "bad_col" := by
  have params : scanLineFn.params = [
      .buffer ⟨"b","u8",false⟩,.value "end@1289",.value "start@1300",
      .inout (LexState.names "s@1319"),.buffer ⟨"toks","Token",true⟩,
      .inout ["bad_col@1360"]] := rfl
  rw [params] at member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> cases isInout
  · simp only [LexState.names,List.mem_cons,List.not_mem_nil,or_false] at nameMember
    rcases nameMember with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> left <;> cbv
  · have same := List.mem_singleton.mp nameMember
    subst name
    right
    cbv

theorem shared_set_local (shared : SharedStateAgree scanLineFn frame ir context)
    (notState : n ≠ "s") (notColumn : n ≠ "bad_col") :
    SharedStateAgree scanLineFn frame ir (context.set n value) := by
  refine ⟨shared.1,shared.2.1,?_⟩
  intro param member names isInout name nameMember
  obtain ⟨value,source,read⟩ := shared.2.2 param member names isInout name nameMember
  refine ⟨value,?_,read⟩
  rw [scalarized_set_other]
  · exact source
  · rcases scan_inout_roots member isInout nameMember with root | root
    · simpa only [root] using notState
    · simpa only [root] using notColumn

theorem shared_read_effect {before after_ : State} (shared : SharedStateAgree scanLineFn frame before context)
    (effect : ReadEffect Scan.scanReadonly frame before after_) :
    SharedStateAgree scanLineFn frame after_ context := by
  refine ⟨effect.1.2.1.trans shared.1,effect.1.2.2.1.trans shared.2.1,?_⟩
  intro param member names isInout name nameMember
  obtain ⟨value,source,read⟩ := shared.2.2 param member names isInout name nameMember
  refine ⟨value,source,?_⟩
  have kept : name ∈ Scan.scanReadonly := by
    rw [← Scan.scan_readonly]
    apply List.mem_flatMap.mpr
    exact ⟨param,member,by simpa only [isInout,paramNames] using nameMember⟩
  have same : frame.read after_ name = frame.read before name := effect.1.2.2.2.2.2 name kept
  exact same.trans read

theorem restrict_read (effect : ReadEffect keep frame before after_)
    (subset : ∀ name ∈ fewer, name ∈ keep) : ReadEffect fewer frame before after_ := by
  refine ⟨⟨effect.1.1,effect.1.2.1,effect.1.2.2.1,effect.1.2.2.2.1,effect.1.2.2.2.2.1,?_⟩,effect.2⟩
  exact fun name member => effect.1.2.2.2.2.2 name (subset name member)

/-- The selected whitespace arm needs only the generic increment and continue
rules. The source scope keeps its actual inherited permissions. -/
theorem whitespace_source
    (read : machineRead s.context s.loans "i" = .ok (Val.nat .size cursor))
    (allowed : (s.readonly.contains "i" || s.loans.contains "i") = false)
    (bound : cursor+1 ≤ IntTy.size.max) :
    Prefix fullLayouts fullProgram
      [.addAssign (.local "i") (.num .size 1),.continueLoop]
      s .continueLoop {s with context := s.context.set "i" (Val.nat .size (cursor+1))} := by
  apply Prefix.addLocal (v := Val.nat .size (cursor+1)) allowed (context_read_of_machine_read read) (ExprPath.num (by decide))
  · have small : cursor < 2^64 := by change cursor+1 ≤ 9007199254740991 at bound; omega
    exact (size_add_range cursor 1 small (by decide)).trans (by simp [bound])
  · exact Prefix.continueLoop

end S6.ScanLine
