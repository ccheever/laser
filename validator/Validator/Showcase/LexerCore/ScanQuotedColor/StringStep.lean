import Validator.Showcase.LexerCore.ScanQuotedColor.Choices
import Validator.Showcase.LexerCore.ScanQuotedColor.ReadJoin

/-!
[inferred] The quoted-string selector is proved through commit or its actual pending refusal.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — complete quoted-string body route.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit
open Hoare.CoreRules Scan Quoted
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem quoted_string_step (a : EntryInput) (commit : CommitCorrect a) :
    RoutingCorrect a (fun byte => byte = 34) := by
  intro c initial current start finish cursor available rest ready byteEq
  obtain ⟨r,prefixPath,liveR,invR,heldR,todoR⟩ := Quoted.prefix_route a c initial current
    start finish cursor available 34 rest ready (Or.inl rfl) byteEq
  have byteRead : Inputs r [("c@1484",u8 34)] := by
    intro nv hm
    simp only [List.mem_singleton] at hm
    subst nv
    exact heldR ("c@1484",u8 34) (by simp [Held])
  obtain ⟨q,selected,liveQ,invQ,effectQ,localQ,agreeQ,todoQ⟩ := Quoted.enter_test (conditionCode := testExpr quoteChoice) (flag := true) a r initial current
    start finish cursor available (commitTasks (marker finish cursor rest)) liveR invR byteRead
    (quote_choice_run (byte := 34)) (by rfl) (by rw [←quote_shape]; exact todoR)
  have heldQ : Held q 34 cursor finish initial.base := held_of_local heldR effectQ.1 localQ
  let base := {q with todo := commitTasks (marker finish cursor rest)}
  have arguments : Inputs base [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro nv hm
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hm
    rcases hm with rfl | rfl
    · exact invQ.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
    · exact heldQ ("end@1289",u64 finish) (by simp [Held])
  obtain ⟨t,exit,values,next,arm,frame,reads,liveT,advance,bound,cursorRead,result⟩ := quote_arm_checked a base cursor finish
    invQ.1 (Split.live_todo liveQ _) arguments ready.2.2.2.2.2.1 invQ.2.2.2.2.2.2.1
  have effect : Effect LaserFragment.fn_934 base t (fun _ => False) := effect_of_read
    (Split.live_todo liveQ base.todo) frame (quote_scope arm) (read_restrict reads (by
      intro name hn
      rw [scan_readonly] at hn
      exact List.mem_append_left _ hn))
  have armPath : Path a initial start finish q t := by
    have path := Quoted.checked_path (initial := initial) (start := start) (finish := finish) arm effect (by simp)
    have shape : q.todo = .stmt quoteArm :: commitTasks (marker finish cursor rest) := todoQ
    simpa only [base,Split.restore_todo shape] using path
  have beforePath := prefixPath.trans (selected.trans armPath)
  rcases result with ⟨rfl,rfl,kindRead⟩ | ⟨rfl,returned⟩
  · have candidate := read_candidate invQ ready.2.2.1.1 ready.2.2.2.1 heldQ liveT frame reads
      advance bound (by decide : 3 ≤ 41) cursorRead kindRead
    have todo : t.todo = commitTasks (marker finish cursor rest) := by cases arm.segment <;> assumption
    obtain ⟨u,committed,invU,flagsU,endU,todoU⟩ := commit q t initial current start finish cursor next available 3 current.depth rest candidate todo
    exact ⟨u,beforePath.trans committed,Or.inr ⟨completedToken current 3 current.depth,next,invU,flagsU,endU,todoU,advance⟩⟩
  · have afterInv := invariant_of_read_cursor invQ frame reads (by
      intro name hn; exact List.mem_append_left _ hn) (by omega) bound cursorRead
    have failure : Failure a initial start finish available t := by
      rcases returned with rfl | rfl
      · cases arm.segment with
        | returned hp pending scope value =>
          exact ⟨current,next,4,_,_,afterInv,ready.2.2.1.1,by decide,by decide,pending,value⟩
      · cases arm.segment with
        | returned hp pending scope value =>
          exact ⟨current,next,5,_,_,afterInv,ready.2.2.1.1,by decide,by decide,pending,value⟩
    exact ⟨t,beforePath,Or.inl failure⟩

#print axioms quoted_string_step
end Validator.Showcase.FragmentV1.Lexer.ScanSplit
