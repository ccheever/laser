import S6.LexSpans.HeaderExitJoint

/-!
[inferred] Strong induction on n-base composes actual full outer iterations.
Normal/continue edges preserve source annotations at their advanced headers;
refusal twenty checks them at the actual break Scope and retains consumed.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete paired root outer-loop induction.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem outer_loop_source_path (helpers : Joint.HelpersReady) (scan : Joint.Normal scanLineFn scanLine ScanLineEntry) :
    ∀ remaining (head : Head) (scope : Scope), a.n-head.s.base=remaining → Header a head scope → Schema.StateOK scope →
    ∃ t final state count consumed, Path a head.c t ∧ ExitInfo a t state count consumed ∧ OutputView a t final state count consumed ∧
      LoopPrefix fullLayouts fullProgram condition invariants rank loopBody (sourcePrevious head.previous) scope .normal final := by
  intro remaining
  induction remaining using Nat.strongRecOn with
  | ind remaining ih =>
    intro head scope rankEq header schema
    have baseBound : head.s.base≤a.n := header.ir.1.2.1.2.2.2.2.1
    have maxInput : a.n≤16777214 := header.ir.1.1.1.1.1
    have test := header_source_test header
    by_cases inside : head.s.base<a.n
    · obtain ⟨middle,middleScope,mode,bodyPath,progress,bodySource⟩ := header_line_source_joint helpers scan header schema inside
      have measure := header_source_rank header
      have integer := size_asInt (a.n-head.s.base) (by omega : a.n-head.s.base<2^64)
      have valid := source_previous_valid header.ir.2.2.2.2.2.2
      have sourceTrue : ExprPath fullLayouts fullProgram condition scope (.bool true) scope := by simpa only [inside,decide_true] using test
      rcases progress with advanced|broken
      · rcases advanced with ⟨back,next,afterHeader,afterSchema,same,more,previous⟩
        have smaller : a.n-next.s.base<remaining := by
          have nextBound : next.s.base≤a.n := afterHeader.ir.1.2.1.2.2.2.2.1
          omega
        obtain ⟨t,final,state,count,consumed,tailPath,info,view,sourceTail⟩ := ih (a.n-next.s.base) smaller next middleScope rfl afterHeader afterSchema
        have startPath : Path a head.c next.c := by rw [same]; exact bodyPath
        refine ⟨t,final,state,count,consumed,startPath.trans tailPath,info,view,?_⟩
        exact LoopPrefix.next sourceTrue measure integer valid bodySource.to_path back
          (header_source_invariants afterHeader) (by simpa [sourcePrevious,previous] using sourceTail)
      · rcases broken with ⟨rfl,state,count,consumed,info,view⟩
        exact ⟨middle,middleScope,state,count,consumed,bodyPath,info,view,
          LoopPrefix.break_ sourceTrue measure integer valid bodySource.to_path (exit_source_invariants info view)⟩
    · have finished : head.s.base=a.n := by omega
      obtain ⟨t,path,info,view⟩ := header_exit_source_joint header schema finished
      exact ⟨t,scope,head.s,head.count,a.n,path,info,view,LoopPrefix.stop (by simpa only [inside,decide_false] using test)⟩

theorem outer_loop_source_joint (helpers : Joint.HelpersReady) (scan : Joint.Normal scanLineFn scanLine ScanLineEntry)
    (header : Header a head scope) (schema : Schema.StateOK scope) (previous : head.previous=none) :
    ∃ t final state count consumed, Path a head.c t ∧ ExitInfo a t state count consumed ∧ OutputView a t final state count consumed ∧
      ScanLine.Prefix fullLayouts fullProgram [.annotatedLoop condition invariants rank loopBody] scope .normal final := by
  obtain ⟨t,final,state,count,consumed,path,info,view,sourceLoop⟩ := outer_loop_source_path helpers scan (a.n-head.s.base) head scope rfl header schema
  exact ⟨t,final,state,count,consumed,path,info,view,Prefix.annotatedLoop (header_source_invariants header)
    (by simpa [sourcePrevious,previous] using sourceLoop)⟩

#print axioms outer_loop_source_joint
end S6.LexSpans
