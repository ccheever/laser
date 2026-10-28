import S6.ScanLine.ColorPrefixJoint
import S6.ScanLine.ColorTailSource
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorArm

/-!
[inferred] Compose the selected hex-color arm under the supplied callee joints.
The source endpoint, count/word/dash selector and refusal agree with the real
IR path, retaining every State field and bad_col at either exit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete selected hex-color arm.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open Scan ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem color_arm_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame scanLineFn c) (inv : ScanInvariant a c initial current start finish cursor available)
    (input : Inputs c (colorCaptureInput cursor cursor finish))
    (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context current)
    (beginRead : machineRead s.context s.loans "begin" = .ok (Val.nat .size cursor))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context) (inside : cursor < finish) :
    ∃ (accept : Bool) (t : Config) (final : Scope) (next : Nat),
      Checked lexerS3 a colorArm c (if accept then .normal else .returned) (if accept then [] else [u32 7]) t ∧
      Effect scanLineFn c t (fun _ => False) ∧
      Prefix fullLayouts fullProgram color s (colorSourceFlow accept) final ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧ FieldsAgree final.context current ∧
      CursorScope a final next finish ∧ LocalEffect ["i","count","kind"] s final ∧
      LiveFrame scanLineFn t ∧ ScanInvariant a t initial current start finish next available ∧
      cursor < next ∧ next ≤ finish ∧ t.frame.read t.state "i@1393" = .ok (u64 next) ∧
      (accept = true → t.frame.read t.state "kind@1773" = .ok (u32 5) ∧
        machineRead final.context final.loans "kind" = .ok (Val.nat .u32 5)) ∧
      t.frame.read t.state "begin@1610" = c.frame.read c.state "begin@1610" := by
  have bound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have hn : a.n ≤ 16777214 := inv.1.1.1.1
  obtain ⟨u,middle,next,pre,frameU,callersU,readU,sourcePrefix,localPrefix,headerU,sharedU,liveU,srcU,inputsU,lower,upper,todoU⟩ :=
    color_prefix_joint callees a c s cursor finish live inv.1 input header shared inside bound
  have cursorU : u.frame.read u.state "i@1393" = .ok (u64 next) := inputsU ("i@1393",u64 next) (by simp [colorPostInput])
  have invU := invariant_of_read_cursor inv frameU readU
    (by intro name member; exact List.mem_append_left _ member) (by omega) upper cursorU
  have beginU : machineRead middle.context middle.loans "begin" = .ok (Val.nat .size cursor) :=
    (localPrefix.machineRead (by simp)).trans beginRead
  let count := next-cursor-1
  let accept := colorAccepted count (byteAt a u.state.mem next)
  obtain ⟨env,flow,run,result,selector⟩ := color_post_exact a u.state.mem cursor next finish count
    (by dsimp [count]; omega) upper bound hn
  have flowEq : flow = if accept then CoreRules.Symbolic.Flow.normal else .returned [u32 7] := by
    rcases result with ⟨equal,_⟩ | equal
    · subst flow
      have yes : accept = true := selector.symm
      simp only [yes,↓reduceIte]
    · subst flow
      have no : accept = false := selector.symm
      simp only [no,Bool.false_eq_true,↓reduceIte]
  let postBase := {u with todo := c.todo}
  obtain ⟨t,post,frameT,readT,agreeT⟩ := color_at_exec a (helper_summaries a) postBase initial current start finish next available
    (Split.live_todo liveU _) invU inputsU run
  have callersT : t.callers = u.callers := quote_scope (c := postBase) (t := t) post
  have whole : Checked lexerS3 a colorArm c (if accept then .normal else .returned) (if accept then [] else [u32 7]) t := by
    rw [flowEq] at post
    cases accepted : accept <;> simp only [accepted,Bool.false_eq_true,↓reduceIte] at post ⊢
    all_goals rw [color_arm_shape]; exact CoreRules.checked_seq pre post
  have sourceTail := color_tail_source callees a u middle cursor next finish liveU srcU ⟨sharedU.1,sharedU.2.1⟩ headerU lower upper bound beginU
  have same : colorAccepted count (byteAt a middle.context.heap.mem next) = accept := by rw [←sharedU.1]
  let counted := colorCountScope middle count
  let final := colorTailScope counted accept
  have source : Prefix fullLayouts fullProgram color s (colorSourceFlow accept) final := by
    rw [same] at sourceTail
    rw [color_source_shape]
    exact Prefix.append sourcePrefix sourceTail
  have localTail : LocalEffect ["count","kind"] middle final := color_tail_effect middle count accept
  have keeps : LocalEffect ["i","count","kind"] s final :=
    (localPrefix.widen (by intro name member; simp only [List.mem_singleton] at member; subst name; simp)).trans
      (localTail.widen (by intro name member; exact List.mem_cons_of_mem _ member))
  have finalFields : FieldsAgree final.context current := fields_local fields keeps (by simp)
  have afterCount : CursorScope a counted next finish :=
    headerU.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide) (by decide)
  have finalHeader : CursorScope a final next finish := by
    change CursorScope a (if accept then put counted "kind" (Val.nat .u32 5) else counted) next finish
    split
    · exact afterCount.put_aux (by decide) (by decide) (by decide)
    · exact afterCount
  have narrowed : AllocReadEffect scanReadonly u.frame u.state t.state :=
    ⟨readT.grows,readT.memory,readT.initialized,readT.outside,
      (fun name member => readT.params name (List.mem_append_left _ (List.mem_append_left _ member))),readT.fresh,readT.reads⟩
  have sourceShared : SharedStateAgree scanLineFn c.frame t.state final.context := by
    have before : SharedStateAgree scanLineFn u.frame u.state final.context := by
      rw [frameU]
      exact localTail.shared_scan (by simp) (by simp) sharedU
    have after_ := shared_alloc_read_effect before narrowed
    simpa only [frameU] using after_
  have preEffect : Effect scanLineFn c u (fun _ => False) := effect_of_read live frameU callersU
    (read_restrict readU (by intro name member; rw [scan_readonly] at member; exact List.mem_append_left _ member))
  have effect := preEffect.trans (alloc_effect liveU frameT callersT readT)
  have liveT := liveU.after frameT callersT readT.grows (readT.fresh (fun b hb => (liveU.bounds b hb).1) liveU.fresh)
  have invT := invariant_alloc invU frameT readT
  refine ⟨accept,t,final,next,whole,effect,source,sourceShared,finalFields,finalHeader,keeps,liveT,invT,lower,upper,?_,?_,?_⟩
  · have kept : u.frame.read t.state "i@1393" = u.frame.read u.state "i@1393" := readT.params _ (by simp [routeKeep,scanKeep,scanReadonly])
    rw [frameT,kept]
    exact cursorU
  · intro yes
    have normalResult : CoreRules.Symbolic.read env "kind@1773" = .ok (u32 5) := by
      rcases result with ⟨_,kind⟩ | returned
      · exact kind
      · rw [flowEq,yes] at returned
        cases returned
    exact ⟨agreeT _ _ normalResult,by
      have read : machineRead (put counted "kind" (Val.nat .u32 5)).context counted.loans "kind" = .ok (Val.nat .u32 5) :=
        read_put_scalar (Bool.or_eq_false_iff.mp afterCount.caller.kind).2
      simpa only [final,colorTailScope,yes,↓reduceIte,put_loans] using read⟩

  · rw [frameT,readT.params "begin@1610" (by simp [routeKeep]),frameU]
    exact readU.1.2.2.2.2.2 "begin@1610" (by simp [quoteKeep])

#print axioms color_arm_joint
end S6.ScanLine
